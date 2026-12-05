//! End-to-end tests of the `adrlog` binary.
//!
//! Each test runs the built binary in a temporary project directory, then
//! checks what it printed and what is in the files. The helper [`adrlog`] fixes
//! the date and the git user name, so that the tests do not depend on the
//! day or on the machine.
//!
//! Tests of single functions are next to the code, in `src/`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// Runs `adrlog` in `project` with a fixed date and git user name, so that the
/// result does not depend on the day or the machine.
fn adrlog(project: &Path, args: &[&str]) -> Output {
    adrlog_with(project, args, &[])
}

/// Like [`adrlog`], with environment variables set on top of the fixed ones.
fn adrlog_with(project: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_adrlog"))
        .args(args)
        .current_dir(project)
        .env_remove("ADR_DIR")
        .env("ADR_DATE", "2026-01-02")
        // The owner of new records: the git user name of this test run.
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "user.name")
        .env("GIT_CONFIG_VALUE_0", "Test Owner")
        .envs(env.iter().copied())
        .output()
        .unwrap()
}

/// Runs a command that must succeed and returns what it printed.
fn ok(project: &Path, args: &[&str]) -> String {
    let output = adrlog(project, args);
    assert!(
        output.status.success(),
        "adrlog {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// Runs a command that must fail and returns its error output.
fn fails(project: &Path, args: &[&str]) -> String {
    let output = adrlog(project, args);
    assert!(
        !output.status.success(),
        "adrlog {args:?} should have failed"
    );
    String::from_utf8(output.stderr).unwrap()
}

/// A temporary project in which `adrlog init` has run.
fn project() -> TempDir {
    let project = tempfile::tempdir().unwrap();
    ok(project.path(), &["init"]);
    project
}

/// Reads a file of the project.
fn read(project: &Path, file: &str) -> String {
    fs::read_to_string(project.join(file)).unwrap()
}

#[test]
fn init_creates_the_first_record() {
    let project = tempfile::tempdir().unwrap();
    let printed = ok(project.path(), &["init"]);
    assert_eq!(printed, "docs/adr/0001-record-architecture-decisions.md\n");

    let text = read(
        project.path(),
        "docs/adr/0001-record-architecture-decisions.md",
    );
    assert!(
        text.starts_with(
            "---\nid: 1\ntitle: Record architecture decisions\nstatus: accepted\ndate: "
        )
    );
    assert!(text.contains("\n## Context\n"));
    assert!(text.contains("\n## Decision\n"));
    assert!(text.contains("\n## Consequences\n"));

    assert!(fails(project.path(), &["init"]).contains("already contains records"));
}

#[test]
fn new_numbers_records_in_sequence() {
    let project = project();
    let printed = ok(project.path(), &["new", "Use CAN for the motor bus"]);
    assert_eq!(printed, "docs/adr/0002-use-can-for-the-motor-bus.md\n");

    let text = read(project.path(), "docs/adr/0002-use-can-for-the-motor-bus.md");
    assert!(
        text.contains(
            "id: 2\ntitle: Use CAN for the motor bus\nstatus: accepted\ndate: 2026-01-02\n"
        )
    );
    assert!(text.contains("date: 2026-01-02\nowner: Test Owner\ndecider: Test Owner\n---\n"));
}

#[test]
fn new_records_who_owns_and_who_decided() {
    let project = project();
    ok(project.path(), &["new", "--agent", "Use CAN"]);
    let text = read(project.path(), "docs/adr/0002-use-can.md");
    assert!(text.contains("owner: Test Owner\ndecider: Agent\n---\n"));
    assert_eq!(ok(project.path(), &["check"]), "");

    // The decider is the owner or an agent, never a third party.
    let path = project.path().join("docs/adr/0002-use-can.md");
    fs::write(
        &path,
        text.replace("decider: Agent", "decider: Someone Else"),
    )
    .unwrap();
    assert!(fails(project.path(), &["check"]).contains(
        "the decider is `Someone Else`, but it must be the owner (`Test Owner`) or `Agent`"
    ));
}

#[test]
fn tags_come_from_a_list_that_tag_new_adds_to() {
    let project = project();
    assert_eq!(
        ok(project.path(), &["tag", "list"]),
        "TAG  RECORDS  DESCRIPTION\n"
    );

    // A record can only use a tag that is in the list.
    let error = fails(project.path(), &["new", "--tags", "bus", "Use CAN"]);
    assert!(error.contains("there is no tag `bus`"));
    assert!(error.contains("adrlog tag new bus"));
    assert!(!project.path().join("docs/adr/0002-use-can.md").exists());

    ok(project.path(), &["tag", "new", "bus", "The", "motor bus"]);
    ok(project.path(), &["tag", "new", "hardware"]);
    assert_eq!(
        read(project.path(), "docs/adr/tags.yaml"),
        "bus: The motor bus\nhardware:\n"
    );
    assert!(fails(project.path(), &["tag", "new", "bus"]).contains("the tag `bus` already exists"));
    assert!(fails(project.path(), &["tag", "new", "Bus"]).contains("the tag `bus` already exists"));
    assert!(fails(project.path(), &["tag", "new", "two words"]).contains("a tag can only hold"));

    ok(
        project.path(),
        &["new", "--tags", "bus,hardware", "Use CAN"],
    );
    ok(project.path(), &["new", "-t", "bus", "Use CAN FD frames"]);
    let text = read(project.path(), "docs/adr/0002-use-can.md");
    assert!(text.contains("decider: Test Owner\ntags: [bus, hardware]\n---\n"));
    assert_eq!(
        ok(project.path(), &["tag", "list"]),
        "TAG       RECORDS  DESCRIPTION\nbus             2  The motor bus\nhardware        1\n"
    );

    let list = ok(project.path(), &["list", "--tag", "hardware"]);
    let lines: Vec<&str> = list.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[1].ends_with("  Use CAN  [bus, hardware]"));
    assert_eq!(
        ok(project.path(), &["list", "--tag", "bus"])
            .lines()
            .count(),
        3
    );

    // A tag written into a record by hand has to be in the list too.
    let path = project.path().join("docs/adr/0002-use-can.md");
    fs::write(&path, text.replace("[bus, hardware]", "[bus, wiring]")).unwrap();
    assert!(
        fails(project.path(), &["check"])
            .contains("uses the tag `wiring`, which is not in tags.yaml")
    );
}

#[test]
fn new_needs_a_git_user_name() {
    let project = project();
    let output = Command::new(env!("CARGO_BIN_EXE_adrlog"))
        .args(["new", "Use CAN"])
        .current_dir(project.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env_remove("GIT_CONFIG_COUNT")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("`git config user.name` is not set"));
    assert!(!project.path().join("docs/adr/0002-use-can.md").exists());
}

#[test]
fn commands_work_from_a_subdirectory() {
    let project = project();
    let nested = project.path().join("src/deep");
    fs::create_dir_all(&nested).unwrap();
    ok(&nested, &["new", "Use CAN"]);
    assert!(project.path().join("docs/adr/0002-use-can.md").is_file());
}

#[test]
fn init_with_a_directory_records_it_in_adr_dir() {
    let project = tempfile::tempdir().unwrap();
    let printed = ok(project.path(), &["init", "doc/decisions"]);
    assert_eq!(
        printed,
        "doc/decisions/0001-record-architecture-decisions.md\n"
    );
    assert_eq!(read(project.path(), ".adr-dir"), "doc/decisions\n");
    // The first record names the directory that was chosen.
    let first = read(
        project.path(),
        "doc/decisions/0001-record-architecture-decisions.md",
    );
    assert!(first.contains("kept in `doc/decisions`"));

    // An empty .adr-dir file is a mistake, not a request to use the project root.
    fs::write(project.path().join(".adr-dir"), "\n").unwrap();
    assert!(fails(project.path(), &["list"]).contains(".adr-dir has to hold the path"));
    fs::write(project.path().join(".adr-dir"), "doc/decisions\ndocs\n").unwrap();
    assert!(fails(project.path(), &["list"]).contains(".adr-dir has to hold the path"));
    fs::write(project.path().join(".adr-dir"), "doc/decisions\n").unwrap();

    let nested = project.path().join("src");
    fs::create_dir_all(&nested).unwrap();
    ok(&nested, &["new", "Use CAN", "--status", "proposed"]);
    let text = read(project.path(), "doc/decisions/0002-use-can.md");
    assert!(text.contains("status: proposed\n"));
    assert!(!project.path().join("docs").exists());
}

#[test]
fn new_with_supersedes_retires_the_old_record() {
    let project = project();
    ok(project.path(), &["new", "Use CAN", "--status", "accepted"]);
    ok(
        project.path(),
        &["new", "Use EtherCAT", "--supersedes", "2"],
    );

    assert!(!project.path().join("docs/adr/0002-use-can.md").exists());
    let old = read(project.path(), "docs/adr/superseded/0002-use-can.md");
    assert!(old.contains("status: superseded\n"));
    assert!(old.contains("superseded_by: 3\n"));
    let new = read(project.path(), "docs/adr/0003-use-ethercat.md");
    assert!(new.contains("supersedes: 2\n"));

    assert_eq!(ok(project.path(), &["check"]), "");
    // The id of a superseded record is not given out again.
    let printed = ok(project.path(), &["new", "Use TSN"]);
    assert_eq!(printed, "docs/adr/0004-use-tsn.md\n");
    // A superseded record is history: it cannot be superseded or changed again.
    assert!(
        fails(project.path(), &["new", "Use FlexRay", "-s", "2"]).contains("already superseded")
    );
    assert!(fails(project.path(), &["status", "2", "accepted"]).contains("already superseded"));
    assert!(!project.path().join("docs/adr/0005-use-flexray.md").exists());
}

#[test]
fn supersede_links_two_existing_records() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(project.path(), &["new", "Use EtherCAT"]);
    ok(project.path(), &["supersede", "2", "--by", "3"]);

    let old = read(project.path(), "docs/adr/superseded/0002-use-can.md");
    assert!(old.contains("status: superseded\n"));
    assert!(old.contains("superseded_by: 3\n"));
    assert!(read(project.path(), "docs/adr/0003-use-ethercat.md").contains("supersedes: 2\n"));
    assert_eq!(ok(project.path(), &["check"]), "");

    assert!(fails(project.path(), &["supersede", "3", "--by", "3"]).contains("itself"));
    // Record 2 was replaced by record 3, so it cannot replace record 3 in turn.
    assert!(
        fails(project.path(), &["supersede", "3", "--by", "2"])
            .contains("ADR 2 was itself replaced by ADR 3")
    );
    assert!(
        fails(project.path(), &["supersede", "3", "--by", "9"]).contains("ADR 9 does not exist")
    );
}

#[test]
fn link_records_the_relation_in_both_records() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(project.path(), &["new", "Use CAN FD frames"]);
    ok(project.path(), &["link", "3", "Amends", "2", "Amended by"]);
    // Linking again changes nothing, and a second target joins the first.
    ok(project.path(), &["link", "3", "Amends", "2", "Amended by"]);
    ok(project.path(), &["link", "3", "Amends", "1", "Amended by"]);

    let source = read(project.path(), "docs/adr/0003-use-can-fd-frames.md");
    assert!(source.contains("decider: Test Owner\nlinks:\n  Amends: [2, 1]\n---\n"));
    let target = read(project.path(), "docs/adr/0002-use-can.md");
    assert!(target.contains("decider: Test Owner\nlinks:\n  Amended by: 3\n---\n"));
    assert_eq!(ok(project.path(), &["check"]), "");

    assert!(
        fails(project.path(), &["link", "3", "Amends", "9", "Amended by"])
            .contains("ADR 9 does not exist")
    );
    assert!(fails(project.path(), &["link", "3", "Amends", "3", "Amended by"]).contains("itself"));
    assert!(
        fails(
            project.path(),
            &["link", "3", "Supersedes", "2", "Superseded by"]
        )
        .contains("adrlog supersede")
    );
}

#[test]
fn new_with_link_links_the_new_record() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(
        project.path(),
        &[
            "new",
            "-l",
            "2:Amends:Amended by",
            "-l",
            "1:Relates to:Relates to",
            "Use CAN FD frames",
        ],
    );

    let new = read(project.path(), "docs/adr/0003-use-can-fd-frames.md");
    assert!(new.contains("links:\n  Amends: 2\n  Relates to: 1\n---\n"));
    assert!(read(project.path(), "docs/adr/0002-use-can.md").contains("links:\n  Amended by: 3\n"));

    // A link to a record that does not exist stops the record from being created.
    assert!(
        fails(
            project.path(),
            &["new", "-l", "9:Amends:Amended by", "Use TSN"]
        )
        .contains("ADR 9 does not exist")
    );
    assert!(!project.path().join("docs/adr/0004-use-tsn.md").exists());
}

#[test]
fn generate_toc_and_graph() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(
        project.path(),
        &[
            "new",
            "Use EtherCAT",
            "-s",
            "2",
            "-l",
            "1:Amends:Amended by",
        ],
    );
    fs::write(project.path().join("intro.md"), "The decisions so far.\n").unwrap();

    let toc = ok(
        project.path(),
        &["generate", "toc", "-i", "intro.md", "-p", "adr/"],
    );
    assert_eq!(
        toc,
        "# Architecture Decision Records\n\nThe decisions so far.\n\n\
         * [1. Record architecture decisions](adr/0001-record-architecture-decisions.md)\n\
         * [2. Use CAN](adr/superseded/0002-use-can.md)\n\
         * [3. Use EtherCAT](adr/0003-use-ethercat.md)\n"
    );

    let graph = ok(project.path(), &["generate", "graph", "-e", ".pdf"]);
    assert_eq!(
        graph,
        "digraph {\n  node [shape=plaintext];\n  subgraph {\n\
         \x20   _1 [label=\"1. Record architecture decisions\"; URL=\"0001-record-architecture-decisions.pdf\"];\n\
         \x20   _2 [label=\"2. Use CAN\"; URL=\"0002-use-can.pdf\"];\n\
         \x20   _1 -> _2 [style=\"dotted\", weight=1];\n\
         \x20   _3 [label=\"3. Use EtherCAT\"; URL=\"0003-use-ethercat.pdf\"];\n\
         \x20   _2 -> _3 [style=\"dotted\", weight=1];\n\
         \x20 }\n\
         \x20 _3 -> _2 [label=\"Supersedes\", weight=0]\n\
         \x20 _3 -> _1 [label=\"Amends\", weight=0]\n\
         }\n"
    );
}

#[test]
fn status_changes_only_the_status_line() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    let before = read(project.path(), "docs/adr/0002-use-can.md");
    ok(project.path(), &["status", "2", "deprecated"]);
    let after = read(project.path(), "docs/adr/0002-use-can.md");
    assert_eq!(
        after,
        before.replace("status: accepted", "status: deprecated")
    );

    assert!(fails(project.path(), &["status", "2", "superseded"]).contains("adrlog supersede"));
}

#[test]
fn list_and_show() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(project.path(), &["new", "Use EtherCAT", "-s", "2"]);

    let list = ok(project.path(), &["list"]);
    let lines: Vec<&str> = list.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with("  ID  STATUS"));
    assert!(lines[1].starts_with("   1  accepted  "));
    assert!(lines[2].starts_with("   2  superseded  "));
    assert!(lines[2].ends_with("  Use CAN"));
    assert!(lines[3].starts_with("   3  accepted  "));

    let list = ok(project.path(), &["list", "--status", "superseded"]);
    assert_eq!(list.lines().count(), 2);

    let shown = ok(project.path(), &["show", "2"]);
    assert_eq!(
        shown,
        read(project.path(), "docs/adr/superseded/0002-use-can.md")
    );
}

#[test]
fn check_reports_inconsistent_records() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    let path = project.path().join("docs/adr/0002-use-can.md");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.replace("status: accepted", "status: superseded"),
    )
    .unwrap();
    fs::write(
        project.path().join("docs/adr/0009-broken.md"),
        "no front matter\n",
    )
    .unwrap();
    fs::write(project.path().join("docs/adr/README.md"), "not a record\n").unwrap();

    let problems = fails(project.path(), &["check"]);
    assert!(problems.contains("0002-use-can.md: superseded, but not in superseded/"));
    assert!(problems.contains("0002-use-can.md: superseded, but `superseded_by` is not set"));
    assert!(problems.contains("0009-broken.md: missing front matter"));
    assert!(!problems.contains("README.md"));
    // Other commands refuse to work on a directory with an unreadable record.
    assert!(fails(project.path(), &["new", "Use TSN"]).contains("0009-broken.md"));
}

#[test]
fn check_limits_the_length_of_a_record() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(project.path(), &["new", "Use CAN FD"]);
    let long = "docs/adr/0002-use-can.md";
    let text = read(project.path(), long).replace("## Context\n", "## Context\n\nword");
    // Longer than the limit of a project without settings, which is 1000 words.
    let text = text.replace("\nword", &"\nword".repeat(1000));
    fs::write(project.path().join(long), &text).unwrap();
    let problems = fails(project.path(), &["check"]);
    assert!(problems.contains("0002-use-can.md: the text is 10"));
    assert!(problems.contains("the limit is 1000 (`max_words` in config.yaml)"));
    assert_eq!(problems.lines().count(), 1);

    // The project can set another limit, or none.
    let config = project.path().join("docs/adr/config.yaml");
    fs::write(&config, "max_words: 2000\n").unwrap();
    assert_eq!(ok(project.path(), &["check"]), "");
    fs::write(&config, "max_words: 0\n").unwrap();
    assert_eq!(ok(project.path(), &["check"]), "");
    fs::write(&config, "max_words: 20\n").unwrap();
    let problems = fails(project.path(), &["check"]);
    assert!(problems.contains("0002-use-can.md: the text is 10"));
    assert!(problems.contains("0003-use-can-fd.md: the text is "));

    // A superseded record is history: the limit no longer applies to it.
    fs::write(&config, "# Only comments: every setting has its default.\n").unwrap();
    ok(project.path(), &["supersede", "2", "--by", "3"]);
    assert_eq!(ok(project.path(), &["check"]), "");

    // A setting that does not exist is a mistake.
    fs::write(&config, "max_word: 20\n").unwrap();
    assert!(fails(project.path(), &["check"]).contains("config.yaml is not valid"));
}

#[test]
fn check_reports_references_to_superseded_records() {
    let project = project();
    let root = project.path();
    ok(root, &["new", "--no-edit", "Use CAN"]);
    ok(
        root,
        &["new", "--no-edit", "--supersedes", "2", "Use EtherCAT"],
    );
    // The new record names the record it replaces, as records do.
    let record = root.join("docs/adr/0003-use-ethercat.md");
    let text = fs::read_to_string(&record).unwrap() + "\nThis replaces ADR 2.\n";
    fs::write(&record, text).unwrap();

    let write = |file: &str, text: &str| {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    // In Rust, only comments count: strings are often test data.
    write(
        "src/bus.rs",
        "// The bus follows ADR-0002.\nconst NOTE: &str = \"ADR 2\";\n/// See ADR 3.\n",
    );
    write("docs/guide.md", "Read ADR 2 and ADR-9.\n");
    // Not read: superseded records, ignored files, and other directories.
    write("docs/adr/superseded/notes.md", "ADR 2\n");
    write("docs/.gitignore", "book\n");
    write("docs/book/index.html", "ADR 2\n");
    write("tools/notes.md", "ADR 2\n");

    // Outside a git repository, the code is not read.
    assert_eq!(ok(root, &["check"]), "");

    let git = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(git.success());
    assert_eq!(
        fails(root, &["check"]),
        "docs/guide.md:1: names ADR 2, which is superseded by ADR 3\n\
         docs/guide.md:1: names ADR-9, which does not exist\n\
         src/bus.rs:1: names ADR-0002, which is superseded by ADR 3\n"
    );
}

#[test]
fn config_shows_and_changes_the_settings() {
    let project = project();
    assert_eq!(
        ok(project.path(), &["config", "list"]),
        "SETTING    VALUE  MEANING\n\
         max_words   1000  The most words the text of a record may have; 0 for no limit\n"
    );
    // The first change creates the file.
    assert!(!project.path().join("docs/adr/config.yaml").exists());
    assert_eq!(
        ok(project.path(), &["config", "set", "max_words", "500"]),
        ""
    );
    assert_eq!(
        read(project.path(), "docs/adr/config.yaml"),
        "max_words: 500\n"
    );
    assert!(ok(project.path(), &["config", "list"]).contains("max_words    500  "));

    // A later change replaces only the line of the setting, and keeps the
    // line endings of the file.
    let config = project.path().join("docs/adr/config.yaml");
    fs::write(&config, "# One page.\r\nmax_words: 500\r\n").unwrap();
    ok(project.path(), &["config", "set", "max_words", "0"]);
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        "# One page.\r\nmax_words: 0\r\n"
    );

    assert!(
        fails(project.path(), &["config", "set", "max_words", "many"]).contains("whole number")
    );
    let error = fails(project.path(), &["config", "set", "max_lines", "5"]);
    assert!(error.contains("possible values: max_words"));
    // A file that cannot be changed line by line is left as it is.
    fs::write(&config, "{max_words: 500}\n").unwrap();
    assert!(fails(project.path(), &["config", "set", "max_words", "9"]).contains("by hand"));
    assert_eq!(fs::read_to_string(&config).unwrap(), "{max_words: 500}\n");
}

#[test]
fn completions_prints_a_script_for_a_shell() {
    // No ADR directory is needed.
    let anywhere = tempfile::tempdir().unwrap();
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let script = ok(anywhere.path(), &["completions", shell]);
        assert!(script.contains("adrlog"), "{shell}");
        assert!(script.contains("supersede"), "{shell}");
        assert!(
            script.contains("max_words") || script.contains("config"),
            "{shell}"
        );
    }
    assert!(fails(anywhere.path(), &["completions", "cmd"]).contains("possible values"));
}

#[test]
fn new_takes_the_date_from_an_option_or_the_environment() {
    let project = project();
    // The helper sets ADR_DATE, as adr-tools reads it.
    ok(project.path(), &["new", "Use CAN"]);
    assert!(read(project.path(), "docs/adr/0002-use-can.md").contains("date: 2026-01-02\n"));
    // The option wins.
    ok(
        project.path(),
        &["new", "--date", "2025-06-30", "Use CAN FD"],
    );
    assert!(read(project.path(), "docs/adr/0003-use-can-fd.md").contains("date: 2025-06-30\n"));
    assert!(fails(project.path(), &["new", "--date", "tomorrow", "Use TSN"]).contains("--date"));
    // Only the form that is written to the record is accepted.
    let error = fails(project.path(), &["new", "--date", "20250630", "Use TSN"]);
    assert!(error.contains("a date like 2026-12-04"));
    assert!(!project.path().join("docs/adr/0004-use-tsn.md").exists());
}

#[test]
fn empty_environment_variables_are_the_same_as_none() {
    let project = project();
    let env = [("ADR_DATE", ""), ("ADR_DIR", "")];
    let output = adrlog_with(project.path(), &["new", "Use CAN"], &env);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The record is in the directory that was found, with today's date.
    let text = read(project.path(), "docs/adr/0002-use-can.md");
    assert!(!text.contains("date: 2026-01-02\n"));
    assert!(text.contains("\ndate: 20"));
}

#[test]
fn man_writes_a_page_for_every_command() {
    // No ADR directory is needed.
    let anywhere = tempfile::tempdir().unwrap();
    assert_eq!(ok(anywhere.path(), &["man", "pages/man1"]), "");
    let page = read(anywhere.path(), "pages/man1/adrlog.1");
    assert!(page.contains("Create and maintain architecture decision records"));
    let page = read(anywhere.path(), "pages/man1/adrlog-new.1");
    assert!(page.contains("supersedes"));
    assert!(
        anywhere
            .path()
            .join("pages/man1/adrlog-config-set.1")
            .is_file()
    );
}

#[test]
fn skill_prints_the_skill_for_agents() {
    // No ADR directory is needed.
    let anywhere = tempfile::tempdir().unwrap();
    let skill = ok(anywhere.path(), &["skill"]);
    assert!(skill.starts_with("---\nname: adrlog-record-writing\ndescription: "));
    // It is the skill that this repository uses itself.
    let own = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.claude/skills/adrlog-record-writing/SKILL.md"
    );
    assert_eq!(skill, fs::read_to_string(own).unwrap());
}

#[test]
fn commands_need_an_adr_directory() {
    let project = tempfile::tempdir().unwrap();
    assert!(fails(project.path(), &["list"]).contains("run `adrlog init` first"));
}

#[test]
fn init_does_not_start_a_second_set_of_records() {
    let project = tempfile::tempdir().unwrap();
    // A trailing slash does not end up in the text of the first record.
    ok(project.path(), &["init", "doc/decisions/"]);
    assert_eq!(read(project.path(), ".adr-dir"), "doc/decisions\n");
    let first = read(
        project.path(),
        "doc/decisions/0001-record-architecture-decisions.md",
    );
    assert!(first.contains("`doc/decisions/superseded`"));

    // `--dir` names the directory too, before or after the command.
    let other = tempfile::tempdir().unwrap();
    ok(other.path(), &["init", "--dir", "decisions"]);
    assert_eq!(read(other.path(), ".adr-dir"), "decisions\n");

    // Without a directory, init finds the project as the other commands do.
    assert!(fails(project.path(), &["init"]).contains("already contains records"));
    let nested = project.path().join("src");
    fs::create_dir_all(&nested).unwrap();
    assert!(fails(&nested, &["init"]).contains("already contains records"));
    assert!(!project.path().join("docs").exists());
    assert!(!nested.join("docs").exists());
}

#[test]
fn only_init_creates_the_directory() {
    let project = project();
    // Also a command that only reads the settings needs the directory.
    let error = fails(project.path(), &["--dir", "docs/adrs", "config", "list"]);
    assert!(error.contains("there is no ADR directory at docs/adrs"));
    let error = fails(project.path(), &["--dir", "docs/adrs", "new", "Use CAN"]);
    assert!(error.contains("there is no ADR directory at docs/adrs"));
    assert!(
        fails(project.path(), &["--dir", "docs/adrs", "tag", "new", "bus"]).contains("docs/adrs")
    );
    assert!(!project.path().join("docs/adrs").exists());
}

#[test]
fn new_refuses_what_it_cannot_record() {
    let project = project();
    assert!(fails(project.path(), &["new", "  "]).contains("title"));
    ok(project.path(), &["tag", "new", "bus"]);
    assert!(fails(project.path(), &["new", "--tags", "Bus", "Use CAN"]).contains("written `bus`"));
    assert!(!project.path().join("docs/adr/0002-use-can.md").exists());

    // A tag that is given twice is recorded once.
    ok(project.path(), &["new", "--tags", "bus,bus", "Use CAN"]);
    assert!(read(project.path(), "docs/adr/0002-use-can.md").contains("tags: [bus]\n"));
}

#[test]
fn a_command_that_cannot_change_every_record_changes_none() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(project.path(), &["new", "Use CAN FD frames"]);
    // Front matter that parses, but that `adrlog` cannot rewrite line by line:
    // the key is quoted.
    let target = "docs/adr/0002-use-can.md";
    let text = read(project.path(), target).replace(
        "decider: Test Owner\n",
        "decider: Test Owner\n\"links\":\n  Relates to: 1\n",
    );
    fs::write(project.path().join(target), &text).unwrap();
    let source = "docs/adr/0003-use-can-fd-frames.md";
    let before = read(project.path(), source);

    let error = fails(project.path(), &["link", "3", "Amends", "2", "Amended by"]);
    assert!(error.contains("cannot change the front matter of"));
    assert_eq!(read(project.path(), source), before);
    assert_eq!(read(project.path(), target), text);

    // `adrlog new` with a link or a record to retire is all or nothing too.
    fails(
        project.path(),
        &[
            "new",
            "-s",
            "3",
            "-l",
            "2:Extends:Extended by",
            "Use CANopen",
        ],
    );
    assert!(!project.path().join("docs/adr/0004-use-canopen.md").exists());
    assert_eq!(read(project.path(), source), before);
    assert!(!project.path().join("docs/adr/superseded").exists());
}

#[test]
fn new_can_retire_and_link_the_same_record() {
    let project = project();
    ok(project.path(), &["new", "Use CAN"]);
    ok(
        project.path(),
        &[
            "new",
            "-s",
            "2",
            "-l",
            "2:Extends:Extended by",
            "Use CAN FD",
        ],
    );
    let old = read(project.path(), "docs/adr/superseded/0002-use-can.md");
    assert!(old.contains("status: superseded\n"));
    assert!(old.contains("superseded_by: 3\nlinks:\n  Extended by: 3\n---\n"));
    let new = read(project.path(), "docs/adr/0003-use-can-fd.md");
    assert!(new.contains("supersedes: 2\nlinks:\n  Extends: 2\n---\n"));
    assert_eq!(ok(project.path(), &["check"]), "");
}

#[test]
fn tag_new_leaves_a_tags_file_it_cannot_add_to() {
    let project = project();
    let tags = project.path().join("docs/adr/tags.yaml");
    fs::write(&tags, "{bus: Buses}\n").unwrap();
    assert!(fails(project.path(), &["tag", "new", "safety"]).contains("by hand"));
    assert_eq!(fs::read_to_string(&tags).unwrap(), "{bus: Buses}\n");
    assert!(ok(project.path(), &["tag", "list"]).contains("bus"));
}
