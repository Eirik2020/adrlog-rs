//! New records: what `adrlog new` and `adrlog init` start a record with.
//!
//! A new record has two parts, and they come from different places:
//!
//! - The body is a Markdown file in `src/template/`, compiled into the
//!   binary. `record.md` holds the three sections of Michael Nygard's format
//!   with the placeholder text of the adr-tools template. `init.md` is the
//!   first record of a project, which records the decision to keep records.
//! - The front matter is written by [`Draft::render`]. It is data, not text:
//!   every value has to be quoted correctly as YAML, and some keys are only
//!   there when they apply.
//!
//! This module only produces text. Giving the record an id and writing the
//! file is the job of [`crate::store`], and reading or changing a record that
//! already exists is in [`crate::adr`].

use jiff::civil::Date;

use crate::adr::{Status, ids_value, yaml_scalar};

/// Body of a new record: the Context, Decision and Consequences sections,
/// each with a sentence that says what belongs there.
pub const RECORD_BODY: &str = include_str!("template/record.md");

/// Body of the record that `adrlog init` creates, with `{dir}` where the ADR
/// directory goes.
const INIT_BODY: &str = include_str!("template/init.md");

/// Body of the first record of a project, which says that its decisions are
/// recorded in `dir`.
pub fn init_body(dir: &str) -> String {
    INIT_BODY.replace("{dir}", dir)
}

/// A record that has not been written yet.
pub struct Draft<'a> {
    /// The number for the record.
    pub id: u32,
    /// The decision in a few words.
    pub title: &'a str,
    /// The status to start with.
    pub status: Status,
    /// The day the record is created.
    pub date: Date,
    /// The owner of the session in which the record is made.
    pub owner: &'a str,
    /// Who made the decision: the owner, or [`crate::adr::AGENT`].
    pub decider: &'a str,
    /// Topics of the record, already checked against the tags file.
    pub tags: &'a [String],
    /// Ids of the records that this one replaces.
    pub supersedes: &'a [u32],
    /// The Markdown below the front matter.
    pub body: &'a str,
}

impl Draft<'_> {
    /// The file name for the record: the id in four digits, then the title
    /// as a slug.
    pub fn file_name(&self) -> String {
        format!("{:04}-{}.md", self.id, slug(self.title))
    }

    /// The full text of the record file: front matter, then the body.
    pub fn render(&self) -> String {
        let mut out = format!(
            "---\nid: {}\ntitle: {}\nstatus: {}\ndate: {}\nowner: {}\ndecider: {}\n",
            self.id,
            yaml_scalar(self.title),
            self.status,
            self.date,
            yaml_scalar(self.owner),
            yaml_scalar(self.decider),
        );
        if !self.tags.is_empty() {
            // A tag has no character that is special inside `[...]`.
            let tags: Vec<String> = self.tags.iter().map(|tag| yaml_scalar(tag)).collect();
            out.push_str(&format!("tags: [{}]\n", tags.join(", ")));
        }
        if !self.supersedes.is_empty() {
            out.push_str(&format!("supersedes: {}\n", ids_value(self.supersedes)));
        }
        out.push_str("---\n\n");
        out.push_str(self.body);
        out
    }
}

/// Turns a title into the file name part: `Use EtherCAT!` -> `use-ethercat`.
fn slug(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adr::{AGENT, Adr};
    use std::path::PathBuf;

    #[test]
    fn rendered_draft_parses_back() {
        let draft = Draft {
            id: 7,
            title: "Use X: \"the\" reason #1",
            status: Status::Proposed,
            date: "2026-12-04".parse().unwrap(),
            owner: "Ada: \"the\" owner",
            decider: AGENT,
            tags: &["cli".to_string(), "2026".to_string()],
            supersedes: &[2, 5],
            body: RECORD_BODY,
        };
        assert_eq!(draft.file_name(), "0007-use-x-the-reason-1.md");
        let adr = Adr::parse(&draft.render(), PathBuf::new()).unwrap();
        assert_eq!(adr.meta.id, 7);
        assert_eq!(adr.meta.title, draft.title);
        assert_eq!(adr.meta.owner, draft.owner);
        assert_eq!(adr.meta.decider, AGENT);
        assert_eq!(adr.meta.tags, ["cli", "2026"]);
        assert_eq!(adr.meta.supersedes, [2, 5]);
        assert_eq!(adr.body, format!("\n{RECORD_BODY}"));
    }

    #[test]
    fn titles_that_yaml_could_misread_are_quoted() {
        for title in [
            "Fix issue #12",
            "true",
            "2026",
            "- a list item",
            "key: value",
        ] {
            let draft = Draft {
                id: 1,
                title,
                status: Status::Accepted,
                date: "2026-12-04".parse().unwrap(),
                owner: "Ada",
                decider: "Ada",
                tags: &[],
                supersedes: &[],
                body: RECORD_BODY,
            };
            let adr = Adr::parse(&draft.render(), PathBuf::new()).unwrap();
            assert_eq!(adr.meta.title, title);
        }
    }

    #[test]
    fn bodies_have_the_three_sections() {
        for body in [RECORD_BODY.to_string(), init_body("doc/decisions")] {
            let headings: Vec<&str> = body.lines().filter(|line| line.starts_with('#')).collect();
            assert_eq!(headings, ["## Context", "## Decision", "## Consequences"]);
        }
        let init = init_body("doc/decisions");
        assert!(init.contains("kept in `doc/decisions`"));
        assert!(init.contains("`doc/decisions/superseded`"));
        assert!(!init.contains("{dir}"));
    }

    #[test]
    fn slugs() {
        assert_eq!(
            slug("Replace CAN with EtherCAT"),
            "replace-can-with-ethercat"
        );
        assert_eq!(slug("  Use  X/Y -- now!  "), "use-x-y-now");
        assert_eq!(slug("???"), "untitled");
    }
}
