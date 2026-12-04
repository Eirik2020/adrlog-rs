//! The format of a record file, and how to read and change one.
//!
//! A record is a Markdown file that starts with YAML front matter between two
//! `---` lines. [`FrontMatter`] lists the keys, and [`Adr`] is a record as
//! read from disk: the front matter, the Markdown body and the path.
//!
//! Records are written by people as well as by this tool, so a change to a
//! record never rewrites the whole front matter. [`set_field`] replaces or
//! adds the lines of one key and leaves every other line as written: the
//! order of the keys, the comments on other keys, the line endings, and keys
//! that this tool does not know. Only a comment inside the value that is
//! replaced is lost with it.
//!
//! The module also has the helpers that format a value for the front matter
//! ([`yaml_scalar`], [`ids_value`], [`links_value`]), the rule for what a tag
//! may look like ([`parse_tag`]), and [`escape_markdown`] for the modules
//! that show front matter text in Markdown.
//!
//! The text of a new record is in [`crate::template`]. Everything that
//! involves the directory or more than one record is in [`crate::store`].

use std::fmt;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::ValueEnum;
use jiff::civil::Date;
use serde::{Deserialize, Deserializer};

/// The decider of a decision that an agent made in the session of the owner.
pub const AGENT: &str = "Agent";

/// Where a decision stands. Written in lowercase in the front matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Written down, but not agreed yet
    Proposed,
    /// Agreed and in effect
    Accepted,
    /// Considered and turned down
    Rejected,
    /// No longer applies, and nothing replaced it
    Deprecated,
    /// Replaced by a later record
    Superseded,
}

impl Status {
    /// The status as it is written in the front matter.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Proposed => "proposed",
            Status::Accepted => "accepted",
            Status::Rejected => "rejected",
            Status::Deprecated => "deprecated",
            Status::Superseded => "superseded",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// The metadata of a record: the YAML between the `---` lines at the top of
/// the file. Keys that are not listed here are ignored and left in place.
#[derive(Debug, Clone, Deserialize)]
pub struct FrontMatter {
    /// Number of the record. Counts up from 1 and is never reused.
    pub id: u32,
    /// The decision in a few words. The file name is made from it.
    pub title: String,
    /// Where the decision stands.
    pub status: Status,
    /// The day the record was created.
    pub date: Date,
    /// The person in whose session the record was made: their git user name.
    pub owner: String,
    /// Who made the decision: the owner, or [`AGENT`].
    pub decider: String,
    /// Topics of the record. Each one is in the tags file of the directory.
    #[serde(default, deserialize_with = "one_or_many")]
    pub tags: Vec<String>,
    /// Ids of the records that this one replaces.
    #[serde(default, deserialize_with = "one_or_many")]
    pub supersedes: Vec<u32>,
    /// Ids of the records that replace this one.
    #[serde(default, deserialize_with = "one_or_many")]
    pub superseded_by: Vec<u32>,
    /// Other relations to records, such as `Amends: 10`.
    #[serde(default, deserialize_with = "links")]
    pub links: Links,
}

/// Named relations to other records, such as `Amends: 10`, in the order written.
pub type Links = Vec<(String, Vec<u32>)>;

/// Reads the `links` map of relation names to record ids, keeping its order.
fn links<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Links, D::Error> {
    use serde::de::Error;
    let map = Option::<serde_yaml_ng::Mapping>::deserialize(deserializer)?;
    map.unwrap_or_default()
        .into_iter()
        .map(|(name, ids)| {
            let name = name
                .as_str()
                .ok_or_else(|| D::Error::custom("the keys of `links` must be text"))?
                .to_string();
            let ids = one_or_many(ids).map_err(D::Error::custom)?;
            Ok((name, ids))
        })
        .collect()
}

/// Accepts `key: a`, `key: [a, b]` and an empty `key:`.
fn one_or_many<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    /// The two shapes the value can have.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany<T> {
        /// A list of values.
        Many(Vec<T>),
        /// A single value.
        One(T),
    }
    Ok(match Option::<OneOrMany<T>>::deserialize(deserializer)? {
        None => Vec::new(),
        Some(OneOrMany::One(value)) => vec![value],
        Some(OneOrMany::Many(values)) => values,
    })
}

/// A record as read from a file.
#[derive(Debug, Clone)]
pub struct Adr {
    /// The parsed front matter.
    pub meta: FrontMatter,
    /// The Markdown after the front matter.
    pub body: String,
    /// The file the record was read from.
    pub path: PathBuf,
}

impl Adr {
    /// Parses the text of a record file. `path` is stored, not read.
    pub fn parse(text: &str, path: PathBuf) -> Result<Adr> {
        let (front, body) = front_matter(text)
            .context("missing front matter: the file must start with a `---` block")?;
        let meta = serde_yaml_ng::from_str(&text[front]).context("invalid front matter")?;
        Ok(Adr {
            meta,
            body: text[body..].to_string(),
            path,
        })
    }

    /// Reads and parses a record file.
    pub fn read(path: &Path) -> Result<Adr> {
        let text = fs::read_to_string(path)?;
        Adr::parse(&text, path.to_path_buf())
    }

    /// The file name of the record, such as `0003-use-ethercat.md`.
    pub fn file_name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}

/// Finds the front matter of a file: the range of the YAML between the two
/// `---` lines, and the place where the Markdown after them starts.
fn front_matter(text: &str) -> Option<(Range<usize>, usize)> {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next()?;
    if first.trim_end() != "---" || !first.ends_with('\n') {
        return None;
    }
    let start = first.len();
    let mut offset = start;
    for line in lines {
        if line.trim_end() == "---" {
            return Some((start..offset, offset + line.len()));
        }
        offset += line.len();
    }
    None
}

/// Sets one top-level front matter key, leaving every other line as written.
///
/// `value` must already be valid YAML. A value in block style starts with a
/// line break and has its lines indented.
///
/// The old value is found by its layout, not by parsing it, so the caller has
/// to parse the result before it is written: see `Changes` in
/// [`crate::store`].
pub fn set_field(text: &str, key: &str, value: &str) -> Result<String> {
    let (front, _) = front_matter(text).context("missing front matter")?;
    // Follow the line endings of the file.
    let eol = if text[..front.start].ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let prefix = format!("{key}:");
    let space = if value.starts_with('\n') { "" } else { " " };
    let new_line = format!("{key}:{space}{value}\n").replace('\n', eol);

    let lines: Vec<&str> = text[front.clone()].split_inclusive('\n').collect();
    // The lines that the new value replaces: none, at the end, for a new key.
    let old = match lines.iter().position(|line| line.starts_with(&prefix)) {
        Some(at) => at..at + 1 + value_lines(&lines[at + 1..]),
        None => lines.len()..lines.len(),
    };

    let mut out = String::with_capacity(text.len() + new_line.len());
    out.push_str(&text[..front.start]);
    out.extend(lines[..old.start].iter().copied());
    out.push_str(&new_line);
    out.extend(lines[old.end..].iter().copied());
    out.push_str(&text[front.end..]);
    Ok(out)
}

/// How many of the lines after the line of a key still belong to its value:
/// the indented lines and list items of a value in block style, and the line
/// that closes a `[` or `{`. Blank lines and comments belong to the value
/// only when more of the value follows them.
fn value_lines(rest: &[&str]) -> usize {
    let mut count = 0;
    for (index, line) in rest.iter().enumerate() {
        let blank = line.trim().is_empty();
        if !blank && line.starts_with([' ', '\t', '-', ']', '}']) {
            count = index + 1;
        } else if !blank && !line.starts_with('#') {
            break;
        }
    }
    count
}

/// Formats links as the YAML value of the `links` key, one line per relation.
pub fn links_value(links: &Links) -> String {
    links
        .iter()
        .map(|(name, ids)| format!("\n  {}: {}", yaml_scalar(name), ids_value(ids)))
        .collect()
}

/// Escapes the characters of front matter text that Markdown would act on
/// inside a heading, a link text or a table cell.
pub fn escape_markdown(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '|' | '[' | ']' | '<' | '>' | '*' | '_' | '`') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// Formats record ids as a YAML value: `2` for one, `[2, 5]` for several.
pub fn ids_value(ids: &[u32]) -> String {
    match ids {
        [id] => id.to_string(),
        _ => {
            let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
            format!("[{}]", ids.join(", "))
        }
    }
}

/// Formats a string as a single-line YAML scalar, quoted only when needed.
pub fn yaml_scalar(text: &str) -> String {
    match serde_yaml_ng::to_string(text) {
        Ok(yaml) if !yaml.trim_end().contains('\n') => yaml.trim_end().to_string(),
        // A double-quoted JSON string is also a YAML scalar, on one line.
        _ => serde_json::to_string(text).expect("a string always serializes"),
    }
}

/// Checks a tag: a single word, so that a list of tags stays easy to read
/// and to type.
pub fn parse_tag(text: &str) -> Result<String, String> {
    let tag = text.trim();
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.');
    if tag.is_empty() || !tag.chars().all(allowed) {
        return Err("a tag can only hold letters, digits, `-`, `_` and `.`".to_string());
    }
    Ok(tag.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
---
id: 3
title: Replace CAN with EtherCAT for the motor bus
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Agent
supersedes: 2
---

## Context

ADR 2 chose classic CAN.
";

    fn parse(text: &str) -> Adr {
        Adr::parse(text, PathBuf::from("0003-x.md")).unwrap()
    }

    #[test]
    fn parses_the_example_format() {
        let adr = parse(EXAMPLE);
        assert_eq!(adr.meta.id, 3);
        assert_eq!(
            adr.meta.title,
            "Replace CAN with EtherCAT for the motor bus"
        );
        assert_eq!(adr.meta.status, Status::Accepted);
        assert_eq!(adr.meta.date.to_string(), "2026-12-04");
        assert_eq!(adr.meta.owner, "Kaldstrand");
        assert_eq!(adr.meta.decider, AGENT);
        assert_eq!(adr.meta.supersedes, [2]);
        assert!(adr.meta.superseded_by.is_empty());
        assert_eq!(adr.body, "\n## Context\n\nADR 2 chose classic CAN.\n");
    }

    #[test]
    fn accepts_lists_and_empty_values() {
        let adr = parse(&EXAMPLE.replace("supersedes: 2", "supersedes: [1, 2]"));
        assert_eq!(adr.meta.supersedes, [1, 2]);
        let adr = parse(&EXAMPLE.replace("supersedes: 2", "supersedes:"));
        assert!(adr.meta.supersedes.is_empty());
    }

    #[test]
    fn rejects_a_file_without_front_matter() {
        assert!(Adr::parse("# Title\n", PathBuf::new()).is_err());
        assert!(Adr::parse("---\nid: 1\n", PathBuf::new()).is_err());
        // The owner and the decider are required.
        assert!(Adr::parse(&EXAMPLE.replace("owner: Kaldstrand\n", ""), PathBuf::new()).is_err());
        assert!(Adr::parse(&EXAMPLE.replace("decider: Agent\n", ""), PathBuf::new()).is_err());
    }

    #[test]
    fn set_field_replaces_one_line_and_keeps_the_rest() {
        let text = set_field(EXAMPLE, "status", "superseded").unwrap();
        assert_eq!(
            text,
            EXAMPLE.replace("status: accepted", "status: superseded")
        );
    }

    #[test]
    fn set_field_appends_a_missing_key() {
        let text = set_field(EXAMPLE, "superseded_by", "4").unwrap();
        assert!(text.contains("supersedes: 2\nsuperseded_by: 4\n---\n"));
        assert_eq!(parse(&text).meta.superseded_by, [4]);
    }

    #[test]
    fn set_field_replaces_a_block_style_value() {
        let text = EXAMPLE.replace("supersedes: 2", "supersedes:\n  - 1\n  - 2");
        let text = set_field(&text, "supersedes", "[1, 2, 5]").unwrap();
        assert!(text.contains("supersedes: [1, 2, 5]\n---\n"));
        assert_eq!(parse(&text).meta.supersedes, [1, 2, 5]);
    }

    #[test]
    fn set_field_replaces_a_value_with_gaps_and_a_closing_bracket() {
        // A blank line and a comment inside the value go with it, the ones
        // after it stay.
        let text = EXAMPLE.replace(
            "supersedes: 2\n",
            "links:\n  Amends: 10\n\n# more\n  Relates to: 4\n\n# about the next key\nsupersedes: 2\n",
        );
        let text = set_field(&text, "links", "\n  Amends: 11").unwrap();
        assert!(text.contains(
            "decider: Agent\nlinks:\n  Amends: 11\n\n# about the next key\nsupersedes: 2\n---\n"
        ));
        assert_eq!(parse(&text).meta.links, [("Amends".to_string(), vec![11])]);

        let text = EXAMPLE.replace("supersedes: 2", "supersedes: [\n  1,\n  2\n]");
        let text = set_field(&text, "supersedes", "[1, 2, 5]").unwrap();
        assert!(text.contains("decider: Agent\nsupersedes: [1, 2, 5]\n---\n"));
    }

    #[test]
    fn set_field_keeps_line_endings_and_the_delimiter_lines() {
        let text = EXAMPLE
            .replace('\n', "\r\n")
            .replacen("---\r\n", "--- \r\n", 1);
        let changed = set_field(&text, "status", "superseded").unwrap();
        assert_eq!(
            changed,
            text.replace("status: accepted", "status: superseded")
        );
        let changed = set_field(&text, "links", "\n  Amends: 10").unwrap();
        assert!(changed.contains("supersedes: 2\r\nlinks:\r\n  Amends: 10\r\n---\r\n"));
        assert_eq!(
            parse(&changed).meta.links,
            [("Amends".to_string(), vec![10])]
        );
    }

    #[test]
    fn links_keep_their_order_and_survive_a_rewrite() {
        let text = EXAMPLE.replace(
            "supersedes: 2\n",
            "links:\n  Relates to: [4, 7]\n  Amends: 10\nsupersedes: 2\n",
        );
        let mut links = parse(&text).meta.links;
        assert_eq!(
            links,
            [
                ("Relates to".to_string(), vec![4, 7]),
                ("Amends".to_string(), vec![10])
            ]
        );

        links.push(("Refines: part 2".to_string(), vec![1]));
        let text = set_field(&text, "links", &links_value(&links)).unwrap();
        assert!(text.contains(
            "links:\n  Relates to: [4, 7]\n  Amends: 10\n  'Refines: part 2': 1\nsupersedes: 2\n"
        ));
        assert_eq!(parse(&text).meta.links, links);
        assert!(parse(EXAMPLE).meta.links.is_empty());
    }

    #[test]
    fn scalars_are_quoted_only_when_needed() {
        assert_eq!(
            yaml_scalar("Use EtherCAT for the motor bus"),
            "Use EtherCAT for the motor bus"
        );
        assert_eq!(yaml_scalar("Kaldstrand"), "Kaldstrand");
        assert_eq!(yaml_scalar("true"), "'true'");
        assert_eq!(yaml_scalar("two\nlines"), "\"two\\nlines\"");
    }

    #[test]
    fn tags_are_single_words() {
        assert_eq!(parse_tag(" file-format "), Ok("file-format".to_string()));
        assert!(parse_tag("file format").is_err());
        assert!(parse_tag("a,b").is_err());
        assert!(parse_tag("").is_err());
        assert!(parse(EXAMPLE).meta.tags.is_empty());
    }
}
