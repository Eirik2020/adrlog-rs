//! Runs the examples in the book.
//!
//! Every `console` code block in a chapter of `docs/src` is an example: a
//! line that starts with `$` is a command, and the lines below it are what
//! the command prints. This test runs those commands with the built binary
//! and compares the output, so that the book cannot drift from the tool.
//!
//! [trycmd](https://docs.rs/trycmd) does the running and the comparing. It
//! runs the commands of one chapter in order in one temporary directory,
//! which starts out as the directory named after the chapter with `.in` at
//! the end. This test builds those directories first: some chapters begin in
//! an empty directory, and the others in the example project that
//! [`MOTOR_BUS`] sets up. It hands trycmd a copy of each chapter, so that
//! nothing has to be added to `docs/src` for the sake of the test.
//!
//! When an example fails, the chapter and the tool disagree: fix whichever
//! of them is wrong.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The date of the records in the examples.
const DATE: &str = "2026-12-04";
/// The git user name, and so the owner of the records, in the examples.
const OWNER: &str = "Kaldstrand";

/// The commands behind the example project of the book: a decision about a
/// motor bus that a later decision replaced.
const MOTOR_BUS: &[&[&str]] = &[
    &["init"],
    &["tag", "new", "hardware", "Boards, buses and wiring"],
    &["new", "--tags", "hardware", "Use CAN for the motor bus"],
    &[
        "new",
        "--tags",
        "hardware",
        "--supersedes",
        "2",
        "Use EtherCAT for the motor bus",
    ],
];

/// The chapters with examples, and the commands that set up the directory
/// in which the examples of each chapter run.
const CHAPTERS: &[(&str, &[&[&str]])] = &[
    ("getting-started", &[]),
    ("records", MOTOR_BUS),
    ("tags", MOTOR_BUS),
    ("publishing", MOTOR_BUS),
];

/// The environment that makes the output the same on every day and machine.
fn environment() -> [(&'static str, &'static str); 4] {
    [
        ("ADR_DATE", DATE),
        ("GIT_CONFIG_COUNT", "1"),
        ("GIT_CONFIG_KEY_0", "user.name"),
        ("GIT_CONFIG_VALUE_0", OWNER),
    ]
}

/// The chapter with its `console` blocks as trycmd reads them: starting at
/// the left margin, also when the block is part of a list in the book, and
/// with an empty line at the end, which stands for the line break after the
/// last line of output.
fn examples(chapter: &str) -> String {
    let mut out = String::new();
    // The indentation of the `console` block that the line is in.
    let mut block: Option<&str> = None;
    for line in chapter.lines() {
        let text = line.trim_start();
        match block {
            None if text == "```console" => {
                block = Some(&line[..line.len() - text.len()]);
                out.push_str(text);
            }
            None => out.push_str(line),
            Some(_) if text == "```" => {
                block = None;
                out.push('\n');
                out.push_str(text);
            }
            Some(indent) => out.push_str(line.strip_prefix(indent).unwrap_or(text)),
        }
        out.push('\n');
    }
    out
}

#[test]
fn the_examples_in_the_book_work() {
    let adrlog = Path::new(env!("CARGO_BIN_EXE_adrlog"));
    let chapters = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/src");
    let work = tempfile::tempdir().unwrap();

    for (chapter, setup) in CHAPTERS {
        let text = fs::read_to_string(chapters.join(format!("{chapter}.md"))).unwrap();
        assert!(
            text.contains("```console\n$ adrlog "),
            "{chapter}.md has no examples to run"
        );
        fs::write(work.path().join(format!("{chapter}.md")), examples(&text)).unwrap();

        // The directory the examples start in.
        let start = work.path().join(format!("{chapter}.in"));
        fs::create_dir(&start).unwrap();
        for args in *setup {
            let output = Command::new(adrlog)
                .args(*args)
                .current_dir(&start)
                .env_remove("ADR_DIR")
                .envs(environment())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "adrlog {args:?} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        // Its presence makes trycmd run the examples in a copy of the
        // directory above. It lists no files to compare afterwards.
        fs::create_dir(work.path().join(format!("{chapter}.out"))).unwrap();
    }

    let cases = trycmd::TestCases::new();
    cases.register_bin("adrlog", adrlog);
    for (name, value) in environment() {
        cases.env(name, value);
    }
    cases.case(work.path().join("*.md"));
    cases.run();
}
