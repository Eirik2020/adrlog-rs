# Working on adrlog

## Build and run

You need a Rust toolchain, 1.88 or later, and git.

```sh
cargo build
cargo run -- list          # runs the tool from source; this lists its own records
cargo install --path .     # installs the `adrlog` binary
```

## Tests

```sh
cargo test
```

There are three kinds of tests:

- **Unit tests** are at the bottom of the file they test, in a `tests`
  module. They cover single functions, such as parsing front matter or
  finding the marker in a chapter.
- **End-to-end tests** are in `tests/cli.rs`. Each one runs the built `adrlog`
  binary in a temporary project and checks what it printed and what is in
  the files. The date and the git user name are fixed, so the result does
  not depend on the day or the machine.
- **The examples in this book** are tests too. `tests/book.rs` runs every
  `console` code block in the chapters: each line that starts with `$` is
  run, and what it prints has to match the lines below it. An example that
  no longer matches the tool fails `cargo test`.

A change in what a command does needs an end-to-end test. A bug fix needs a
test that fails without the fix.

In a chapter, use a `console` block for an example with its output, and a
`sh` block for commands that are only shown. The examples of a chapter run
in order in one directory. `tests/book.rs` says what that directory holds
at the start.

## Format, lints and doc comments

```sh
cargo fmt
cargo clippy --all-targets
```

Both must be clean.

Every item has a doc comment, private ones included, and every module starts
with a block that says what the module is for. `cargo clippy` reports an item
without one, because `Cargo.toml` turns that lint on.

To read the doc comments as pages:

```sh
cargo doc --no-deps --open
```

A link between doc comments that leads nowhere is a warning there.

The doc comments on the commands and options in `src/main.rs` are the help
texts that `adrlog --help` prints. Write those for users of the tool.

## This book

The book is in `docs/`, and its chapters are in `docs/src/`. Build it with
[mdBook](https://rust-lang.github.io/mdBook/) 0.5:

```sh
mdbook serve docs --open
```

The book uses the `adrlog` preprocessor from source: `docs/book.toml` runs it
with `cargo run`, so the Decisions chapter always shows what the current code
makes of the records in `docs/adr`. The output goes to `docs/book`, which git
ignores.

When you change what a command does, update the user guide in the same
change.

The book is published at <https://eirik2020.github.io/adrlog-rs/>. Every
push to `main` builds and publishes it again, through the workflow in
`.github/workflows/book.yml`. The same workflow publishes the doc comments
as pages at <https://eirik2020.github.io/adrlog-rs/rustdoc/adrlog/>.

## What CI checks

Every push to `main` and every pull request has to pass:

- `cargo fmt --check`, `cargo clippy` with warnings as errors, and
  `cargo test`.
- `adrlog check` on the records in `docs/adr`, and on the references to
  them in `src/` and `docs/`.
- `archbook check` on the module READMEs: each has its chapter, and none
  awaits review.
- A build of the book and of the rustdoc pages, with warnings as errors.
- A link check with [lychee](https://lychee.cli.rs/) of the built book,
  `README.md` and `CHANGELOG.md`. Links to the published book are checked
  against the build, so a link to a record that the same change adds
  counts. Links to other sites are followed, so the check can fail when one
  of those is down. Run it again before you look for a mistake of your own.

## Changelog

`CHANGELOG.md` lists what changed for users in each release, and the book
shows the same file as its last chapter. It is written by hand.

A change that a user of the tool can notice gets a line under
`Unreleased`, in the same change, below one of the headings `Added`,
`Changed`, `Deprecated`, `Removed` or `Fixed`. Changes to the tests, the
workflows or the book alone get no line.

## Making a release

1. In `CHANGELOG.md`, rename `Unreleased` to the new version and today's
   date, put a new empty `Unreleased` section above it, and update the two
   links at the bottom of the file.
2. Raise `version` in `Cargo.toml`, and run `cargo build` so that
   `Cargo.lock` follows.
3. Commit both, and check that `cargo publish --dry-run` passes.
4. Push, and wait for CI to pass.
5. Publish and tag:

   ```sh
   cargo publish
   git tag v0.2.0
   git push origin v0.2.0
   ```

Before 1.0, a change that breaks a command, an option or the file format
raises the second number, and everything else raises the third.

## Conventions

**Stay close to adr-tools.** Commands, options and defaults follow
[adr-tools](https://github.com/npryce/adr-tools) unless there is a reason to
differ. The differences that exist are deliberate, and
[Why it exists](index.md#why-it-exists) lists them.

**Record decisions with the tool.** A decision about how `adrlog` works gets a
record in `docs/adr`, made with `adrlog` itself:

```sh
cargo run -- tag list
cargo run -- new --tags cli "Print paths relative to the current directory"
```

- If an AI agent made the decision, add `--agent`. The owner is still the
  person whose session it is.
- Use a tag from `adrlog tag list`. Make a new one with `adrlog tag new` only if
  none fits.
- Keep the record to one page. `adrlog check` fails on a record of more
  than 1000 words, but aim for far less.
- When a decision replaces an earlier one, use `--supersedes`. Do not edit
  the old record.

**Check the records.** `cargo run -- check` must print nothing.

**Point to the record from the code.** Where a comment explains a choice
that a record covers, it names the record. In a `//` comment, write
`See ADR 2.`; in a doc comment or a README, link to the record's page in
the book, as in
`[ADR 2](https://eirik2020.github.io/adrlog-rs/adr/0002-keep-record-metadata-in-yaml-front-matter.html)`.
`adrlog check` reports a reference to a record that is superseded, so
superseding a record shows every comment to update. A choice that a comment
explains but no record covers is worth a record of its own.

**Keep the module READMEs current.** The modules `adr`, `book`,
`references`, `store` and `template` have a README that explains how they
work, and [archbook](https://github.com/Eirik2020/archbook) puts them in
this book. When you change the code of one of them, read its README, update
it if needed, and record the review:

```sh
cargo install archbook
archbook check
archbook review store
```

A new module that needs more than a few sentences of explanation gets a
folder with a README next to its file, and `archbook sync` adds its
chapter. The README follows the
[rules of archbook](https://eirik2020.github.io/archbook/module-readmes.html#what-to-write-in-a-readme):
no `#` title, no intra-doc links and no relative links.

**Keep the skill in step.** `.claude/skills/adrlog-record-writing/SKILL.md`
tells an AI agent how to write records. Agents that work in this repository
load it, and `adrlog skill` prints the same file for users. When a command
or a rule for records changes, update the skill in the same change.

What only this project wants, such as the one-page aim, is not in the skill.
It is in `docs/adr/conventions.md`, which the skill tells agents to read.
