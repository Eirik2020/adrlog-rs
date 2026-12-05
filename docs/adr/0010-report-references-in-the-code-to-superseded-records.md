---
id: 10
title: Report references in the code to superseded records
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Kaldstrand
tags: [cli]
---

## Context

Code comments and documentation name the records that explain them, such
as `// The bus follows ADR 2.` When a record is superseded, those
references still point to it, and nothing reports them. A reader then
follows a decision that no longer holds.

## Decision

We will make `adrlog check` report every reference in the code and the
documentation that names a superseded record or one that does not exist.

- A reference is `ADR`, a space or a dash, and an id with or without
  leading zeros: `ADR 2`, `ADR-2` and `ADR-0002` all name record 2.
- The files read are those below `src/` and `docs/` at the top of the git
  repository, as `git ls-files` lists them, so ignored files such as a
  built book are left out. Outside a git repository, no files are read.
- Records in `superseded/` are not read, because they are history.
- In `.rs` files, only comments are read. Strings in code are often test
  data that names records of a made-up project.
- A record may name the records it supersedes, because that is how it
  says what it replaces.

Each reference is reported with its file and line, and the records that
replaced it.

## Consequences

- Superseding a record shows every place that still points to it, and CI
  fails until they are updated.
- `adrlog check` now needs git to read the code. Without git it checks the
  records alone.
- A reference written another way, such as `decision 2`, is not found.
- `adrlog check` reads every file below `src/` and `docs/`, so it takes
  longer in a large repository.
