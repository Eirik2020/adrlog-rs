# Changelog

This file lists what changed for users of `adrlog` in each release. The
format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the version numbers follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `adrlog check` reports each reference below `src/` and `docs/` that names
  a superseded record or one that does not exist, such as
  `// See ADR-0002.`, with its file and line and the records that replaced
  it. `ADR 2`, `ADR-2` and `ADR-0002` are all references. In `.rs` files
  only comments are read, and records in `superseded/` are not read.

## [0.1.0] - 2026-12-04

The first release.

### Added

- Records with YAML front matter: `adrlog init`, `adrlog new`, `adrlog list`,
  `adrlog show` and `adrlog status`.
- Superseding with `adrlog supersede` and `adrlog new --supersedes`. A
  superseded record moves to the `superseded` directory.
- Named links between records with `adrlog link` and `adrlog new --link`.
- An owner and a decider on every record, and `adrlog new --agent` for a
  decision that an AI agent made.
- Tags from a shared list: `adrlog tag list` and `adrlog tag new`.
- `adrlog check`, which reports invalid and inconsistent records.
- A length limit for records, 1000 words by default, set with
  `adrlog config set max_words <N>`.
- `adrlog generate toc` and `adrlog generate graph`.
- `adrlog mdbook`, a preprocessor that adds the records to an mdBook.
- `adrlog completions <SHELL>` for completion with Tab, and
  `adrlog man <DIR>` for manual pages.
- `adrlog skill`, which prints instructions for AI agents that write
  records.

[Unreleased]: https://github.com/Eirik2020/adrlog-rs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Eirik2020/adrlog-rs/releases/tag/v0.1.0
