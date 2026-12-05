# AdrLog

`AdrLog` is a command-line tool for architecture decision records (ADRs):
short Markdown files, kept next to the code, that each record one decision
and the reasons for it.

The format follows Michael Nygard's
[Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions),
and the commands work like Nat Pryce's
[adr-tools](https://github.com/npryce/adr-tools) wherever they can. Unlike
adr-tools, `adrlog` keeps the metadata of a record in YAML front matter, so
the two tools cannot read each other's files.

A record looks like this:

```markdown
---
id: 3
title: Replace CAN with EtherCAT for the motor bus
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [hardware]
supersedes: 2
---

## Context

The control loop has moved from 250 Hz to 1 kHz, and classic CAN cannot
carry the frames that rate needs.

## Decision

We will use EtherCAT for the motor bus.

## Consequences

- The bus supports the 1 kHz loop with margin for more joints.
- Each joint controller board needs a respin.
```

## Install

You need a Rust toolchain (1.88 or later) and git.

```sh
cargo install adrlog
```

To install the latest state of the repository instead of the latest release:

```sh
cargo install --git https://github.com/Eirik2020/adrlog-rs
```

This installs one binary, `adrlog`. It reads the owner of a new record from
`git config user.name`, so that has to be set.

## Quick start

```sh
adrlog init                               # creates docs/adr and the first record
adrlog new "Use CAN for the motor bus"    # creates record 2 and opens your editor
adrlog new -s 2 "Use EtherCAT instead"    # creates record 3, which replaces record 2
adrlog list                               # lists all records
adrlog check                              # reports invalid or inconsistent records
```

The records are in `docs/adr`. A record that has been replaced is marked as
superseded and moved to `docs/adr/superseded`.

## What it does

- **Numbered records.** `adrlog new` gives each record the next id and a file
  name made from its title. Ids are never reused.
- **Superseding.** A decision that changes gets a new record. The old one is
  kept as history, with a pointer to the record that replaced it.
- **Owner and decider.** Every record names its owner, who is the person
  running the session, and its decider, who is the owner or `Agent` when an
  AI agent made the decision (`adrlog new --agent`).
- **A skill for agents.** `adrlog skill` prints instructions that teach an
  AI agent to write records the way this tool expects.
- **Tags from a shared list.** `adrlog tag list` shows the tags and
  `adrlog tag new` adds one. A record can only use tags from that list.
- **Links.** `adrlog link 12 Amends 10 "Amended by"` records a named relation
  in both records.
- **Checks.** `adrlog check` finds broken front matter, reused ids, links to
  records that do not exist, and more. It is meant for CI.
- **References in the code.** `adrlog check` also reports a comment or a
  page below `src/` or `docs/` that names a superseded record, such as
  `// See ADR-0002.`, together with the records that replaced it.
- **A length limit.** `adrlog check` also reports a record of more than 1000
  words, about two pages. A project sets its own limit with
  `adrlog config set max_words <N>`.
- **Reports.** `adrlog generate toc` prints a table of contents and
  `adrlog generate graph` prints a Graphviz graph of the records.
- **mdBook.** `adrlog mdbook` is a preprocessor that adds the records to a
  chapter of an [mdBook](https://rust-lang.github.io/mdBook/).

Run `adrlog help` or `adrlog <command> --help` for all options.

For completion of commands and options with Tab, load the script that
`adrlog completions <SHELL>` prints, for example with
`source <(adrlog completions bash)` in `~/.bashrc`. It supports bash, zsh,
fish, PowerShell and elvish. `adrlog man <DIR>` writes manual pages.

## Publishing the records in an mdBook

Enable the preprocessor in `book.toml`:

```toml
[preprocessor.adrlog]
command = "adrlog mdbook"
```

Then put the line `<!-- adr -->` in the chapter that should hold the records.
It becomes a table of the records, and each record becomes a sub-chapter.
Superseded records go into a sub-chapter of their own. The preprocessor is
built for mdBook 0.5.

## Documentation

The full documentation is at <https://eirik2020.github.io/adrlog-rs/>.

It is an mdBook in [`docs/`](docs/). To build and open it yourself:

```sh
mdbook serve docs --open
```

The chapters are also readable as Markdown in [`docs/src/`](docs/src/),
starting from the [introduction](docs/src/index.md):

- The **user guide** covers [getting started](docs/src/getting-started.md),
  the [file format](docs/src/records.md),
  [superseding and links](docs/src/relations.md), [tags](docs/src/tags.md),
  [publishing](docs/src/publishing.md) and
  [every command](docs/src/commands.md).
- The **developer guide** explains
  [how the code is organised](docs/src/internals.md) and
  [how to work on it](docs/src/contributing.md). The doc comments of the
  source are published as
  [rustdoc pages](https://eirik2020.github.io/adrlog-rs/rustdoc/adrlog/).
- The **Decisions** chapter holds the decisions made in the development of
  `adrlog` itself, which are the records in [`docs/adr`](docs/adr).
- The [changelog](CHANGELOG.md) lists what changed in each release.

## Development

```sh
cargo test      # unit tests and end-to-end tests of the binary
cargo clippy    # lints
cargo fmt       # formatting
```

The source is in five modules besides `main.rs`, which holds the command
line:

| File | Contents |
|---|---|
| [`src/adr.rs`](src/adr.rs) | The file format: parsing and editing a record |
| [`src/template.rs`](src/template.rs) | The text of a new record; the bodies are the Markdown files in [`src/template/`](src/template/) |
| [`src/store.rs`](src/store.rs) | The ADR directory: creating, superseding, linking, tags, settings, checks |
| [`src/references.rs`](src/references.rs) | References to records in the code and the documentation |
| [`src/generate.rs`](src/generate.rs) | The table of contents and the graph |
| [`src/book.rs`](src/book.rs) | The mdBook preprocessor |

`tests/cli.rs` runs the built binary against temporary project directories,
and `tests/book.rs` runs the examples in the book, so that the documentation
cannot drift from the tool.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
