//! References to records in the code and the documentation of the project,
//! such as `// See ADR <id>.`, and the ones that point to a record that was
//! superseded or that does not exist.
//!
//! A reference is `ADR`, a space or a dash, and an id, which may have
//! leading zeros: `ADR 1`, `ADR-1` and `ADR-0001` all name record 1. `ADR`
//! must not be the end of a longer word, and the id must not run on into a
//! letter or a digit. (The examples here name record 1 because `adrlog check`
//! reads these comments too, and record 1 of `adrlog` is not superseded.)
//!
//! What is read:
//!
//! - The files below `src/` and `docs/` at the top of the git repository
//!   that holds the ADR directory, as `git ls-files` lists them: the files
//!   git tracks, and new files that it does not ignore. So a built book in
//!   an ignored directory is left out. Outside a git repository, nothing is
//!   read.
//! - Not the records in `superseded/`. They are history, and name the
//!   records of their time.
//! - In a `.rs` file, only the comments, doc comments included. Strings in
//!   code, such as the test data of `adrlog` itself, name the records of
//!   made-up projects.
//!
//! A record may name the records it supersedes: that is how it says what it
//! replaces, as in `This replaces ADR <id>.`

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::adr::{Adr, Status};

/// The directories, at the top of the repository, whose files are read.
const SCANNED: &[&str] = &["src", "docs"];

/// One reference to a record in a text.
#[derive(Debug, PartialEq, Eq)]
struct Reference {
    /// The line it is on, counted from 1.
    line: usize,
    /// The reference as it is written, such as `ADR-0001`.
    text: String,
    /// The id it names, or `None` if the number is too large to be one.
    id: Option<u32>,
}

/// Lists every reference in the code and the documentation that names a
/// superseded record or one that does not exist, one line each. `adrs` are
/// the records of the ADR directory `dir`, superseded ones included.
pub fn check(dir: &Path, adrs: &[Adr]) -> Result<Vec<String>> {
    let Some((root, files)) = repository_files(dir)? else {
        return Ok(Vec::new());
    };
    let by_id: BTreeMap<u32, &Adr> = adrs.iter().map(|adr| (adr.meta.id, adr)).collect();
    // The records by their real path, to know which files are records.
    let records: BTreeMap<PathBuf, &Adr> = (adrs.iter())
        .filter_map(|adr| Some((adr.path.canonicalize().ok()?, adr)))
        .collect();
    let superseded_dir = dir.join(crate::store::SUPERSEDED_DIR).canonicalize().ok();

    let mut problems = Vec::new();
    for file in files {
        let path = root.join(&file);
        let Ok(real) = path.canonicalize() else {
            // Listed by git, but deleted from the working tree.
            continue;
        };
        if superseded_dir
            .as_ref()
            .is_some_and(|old| real.starts_with(old))
        {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        // A file that is not text, such as an image, holds no references.
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        let text = if file.ends_with(".rs") {
            comments(&text)
        } else {
            text
        };
        let record = records.get(&real);
        for reference in references(&text) {
            let named = reference.id.and_then(|id| by_id.get(&id));
            let what = match named {
                None => "which does not exist".to_string(),
                Some(adr) if adr.meta.status == Status::Superseded => {
                    let replaces = record.is_some_and(|r| r.meta.supersedes.contains(&adr.meta.id));
                    if replaces {
                        continue;
                    }
                    let by: Vec<String> = (adr.meta.superseded_by.iter())
                        .map(|id| format!("ADR {id}"))
                        .collect();
                    format!("which is superseded by {}", by.join(" and "))
                }
                Some(_) => continue,
            };
            problems.push(format!(
                "{file}:{}: names {}, {what}",
                reference.line, reference.text
            ));
        }
    }
    Ok(problems)
}

/// The top of the git repository that holds `dir`, and the files below
/// [`SCANNED`] in it, as paths relative to the top. `None` if `dir` is not
/// in a git repository, or git cannot be run.
fn repository_files(dir: &Path) -> Result<Option<(PathBuf, Vec<String>)>> {
    let Ok(output) = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(dir)
        .output()
    else {
        return Ok(None);
    };
    if !output.status.success() {
        return Ok(None);
    }
    let root = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim_end_matches('\n'));

    let output = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
        ])
        .args(SCANNED)
        .current_dir(&root)
        .output()
        .context("cannot run git to list the files of the repository")?;
    if !output.status.success() {
        bail!(
            "`git ls-files` failed in {}: {}",
            root.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let mut files: Vec<String> = (output.stdout.split(|&byte| byte == 0))
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect();
    // A file with a merge conflict is listed once for each side.
    files.sort();
    files.dedup();
    Ok(Some((root, files)))
}

/// The references to records in `text`, in order.
fn references(text: &str) -> Vec<Reference> {
    let bytes = text.as_bytes();
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("ADR").map(|at| from + at) {
        from = at + 3;
        if at > 0 && is_word(bytes[at - 1]) {
            continue;
        }
        if !matches!(bytes.get(at + 3), Some(b' ' | b'-')) {
            continue;
        }
        let digits = bytes[at + 4..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let end = at + 4 + digits;
        if digits == 0 || bytes.get(end).is_some_and(|&byte| is_word(byte)) {
            continue;
        }
        found.push(Reference {
            line: text[..at].matches('\n').count() + 1,
            text: text[at..end].to_string(),
            id: text[at + 4..end].parse().ok(),
        });
        from = end;
    }
    found
}

/// The comments of Rust code, in place: every other character becomes a
/// space, and line breaks stay, so that a reference keeps its line.
fn comments(code: &str) -> String {
    /// Where the lexer is.
    #[derive(Clone, Copy)]
    enum State {
        /// In code.
        Code,
        /// In a `//` comment.
        Line,
        /// In a `/* */` comment, nested this deep.
        Block(usize),
        /// In a string; `true` right after a backslash.
        Str(bool),
        /// In a raw string with this many `#`.
        Raw(usize),
    }

    let chars: Vec<char> = code.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut out = String::with_capacity(code.len());
    let mut state = State::Code;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = at(i + 1);
        // How many characters this step takes, and whether they are comment.
        let (take, comment) = match state {
            State::Code => {
                if c == '/' && next == Some('/') {
                    state = State::Line;
                    (2, true)
                } else if c == '/' && next == Some('*') {
                    state = State::Block(1);
                    (2, true)
                } else if c == '"' {
                    state = State::Str(false);
                    (1, false)
                } else if c == 'r' && raw_start(&chars, i) {
                    let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
                    state = State::Raw(hashes);
                    (hashes + 2, false)
                } else if c == '\'' {
                    // A character literal, such as `'"'` or `b'"'`, or else
                    // a lifetime, which is code.
                    match (next, at(i + 2)) {
                        (Some('\\'), _) => {
                            let close = (i + 3..chars.len()).find(|&j| chars[j] == '\'');
                            (close.map_or(1, |close| close - i + 1), false)
                        }
                        (Some(_), Some('\'')) => (3, false),
                        _ => (1, false),
                    }
                } else {
                    (1, false)
                }
            }
            State::Line => {
                if c == '\n' {
                    state = State::Code;
                    (1, false)
                } else {
                    (1, true)
                }
            }
            State::Block(depth) => {
                if c == '/' && next == Some('*') {
                    state = State::Block(depth + 1);
                    (2, true)
                } else if c == '*' && next == Some('/') {
                    state = if depth == 1 {
                        State::Code
                    } else {
                        State::Block(depth - 1)
                    };
                    (2, true)
                } else {
                    (1, true)
                }
            }
            State::Str(escaped) => {
                state = match (escaped, c) {
                    (true, _) => State::Str(false),
                    (false, '\\') => State::Str(true),
                    (false, '"') => State::Code,
                    (false, _) => State::Str(false),
                };
                (1, false)
            }
            State::Raw(hashes) => {
                let closes = c == '"' && (1..=hashes).all(|k| at(i + k) == Some('#'));
                if closes {
                    state = State::Code;
                    (hashes + 1, false)
                } else {
                    (1, false)
                }
            }
        };
        for &c in &chars[i..(i + take).min(chars.len())] {
            out.push(if comment || c == '\n' { c } else { ' ' });
        }
        i += take;
    }
    out
}

/// Whether a raw string, such as `r"…"`, `r#"…"#`, `br"…"` or `cr"…"`,
/// starts with the `r` at `i`.
fn raw_start(chars: &[char], i: usize) -> bool {
    let is_ident = |j: usize| chars[j].is_alphanumeric() || chars[j] == '_';
    let prefix_ok = match i.checked_sub(1) {
        None => true,
        Some(j) if matches!(chars[j], 'b' | 'c') => j == 0 || !is_ident(j - 1),
        Some(j) => !is_ident(j),
    };
    let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
    prefix_ok && chars.get(i + 1 + hashes) == Some(&'"')
}

#[cfg(test)]
mod tests {
    use super::{Reference, comments, references};

    /// The ids and lines of the references in `text`.
    fn found(text: &str) -> Vec<(usize, Option<u32>)> {
        references(text).iter().map(|r| (r.line, r.id)).collect()
    }

    #[test]
    fn every_form_names_the_same_record() {
        assert_eq!(
            found("ADR 3, ADR-3,\nADR-0003 and ADR-00003."),
            [(1, Some(3)), (1, Some(3)), (2, Some(3)), (2, Some(3))]
        );
        assert_eq!(
            references("see ADR-0012")[0],
            Reference {
                line: 1,
                text: "ADR-0012".to_string(),
                id: Some(12),
            }
        );
    }

    #[test]
    fn a_reference_is_a_word_of_its_own() {
        assert!(found("MADR 3, ADRs 3, ADR3, ADR 3a, ADR-x, ADR\n3, ADR_3").is_empty());
        assert_eq!(found("(ADR 3)."), [(1, Some(3))]);
        assert_eq!(found("ADR 99999999999"), [(1, None)]);
    }

    #[test]
    fn only_comments_of_rust_code_are_read() {
        let code = "// See ADR 1.\n\
            let s = \"ADR 2\";\n\
            let r = r#\"ADR 3 \"quoted\" \"#; /* ADR 4 /* nested */ ADR 5 */\n\
            let c = '\"'; let l: &'a str = \"ADR 6\"; /// ADR 7\n\
            let e = \"\\\"ADR 8\"; //! ADR 9\n\
            let b = b'\"'; // ADR 10\n";
        assert_eq!(
            found(&comments(code)),
            [
                (1, Some(1)),
                (3, Some(4)),
                (3, Some(5)),
                (4, Some(7)),
                (5, Some(9)),
                (6, Some(10)),
            ]
        );
    }

    #[test]
    fn comments_keep_their_place() {
        let code = "let a = 1; // ADR 2\nlet é = 'é'; // ADR-3\n";
        let kept = comments(code);
        assert_eq!(kept.lines().count(), 2);
        assert_eq!(found(&kept), [(1, Some(2)), (2, Some(3))]);
    }
}
