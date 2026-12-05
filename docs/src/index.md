# adrlog

`adrlog` is a command-line tool for architecture decision records (ADRs). An
ADR is a short Markdown file, kept next to the code, that records one
decision: what the situation was, what was decided, and what follows from it.

A record looks like this:

```markdown
---
id: 3
title: Use EtherCAT for the motor bus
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

The three sections come from Michael Nygard's article
[Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions),
which introduced the format.

## Why it exists

A decision log only helps if it is kept up, and it is only kept up if writing
a record takes one command. Nat Pryce's
[adr-tools](https://github.com/npryce/adr-tools) is the tool most people use
for that, and `adrlog` works the same way wherever it can. It exists because
adr-tools leaves five things undone:

- **Metadata that a program can read.** adr-tools writes the status of a
  record and its links to other records as sentences in the text. `adrlog` keeps
  them in YAML front matter, so it can list, filter and check the records
  without interpreting prose.
- **Old decisions out of the way.** In adr-tools a replaced record stays
  among the ones that still stand. `adrlog` moves it to a directory of its own,
  and lists it separately in the book.
- **Who answers for a decision.** When AI agents work on a project, some
  decisions are theirs. Every record names an owner, who is always a person,
  and a decider, who is that person or an agent.
- **Tags that stay consistent.** Records can be grouped by topic, and the
  tags come from one shared list, so the same topic does not end up under
  three names.
- **The records in the documentation.** `adrlog` adds the records to an
  [mdBook](https://rust-lang.github.io/mdBook/) as a chapter, straight from
  the files.

Because the metadata is stored differently, `adrlog` and adr-tools cannot read
each other's files.

## How it works

Everything `adrlog` knows is in plain files in one directory of your repository,
`docs/adr` by default. There is no database and no configuration beyond that
directory.

- **One file per decision.** `adrlog new` gives the record the next number and
  a file name made from its title, such as `0003-use-ethercat-for-the-motor-bus.md`.
- **Records are not rewritten.** When a decision changes, the new decision
  gets a new record. The old record is marked as superseded, points to its
  replacement, and moves to `docs/adr/superseded`.
- **The files stay yours.** You write the text of a record in your editor.
  When `adrlog` changes a record, it changes only the front matter lines it has
  to and leaves the rest as you wrote it.
- **Mistakes are found.** `adrlog check` reports records that are invalid or
  that contradict each other, and comments in the code that still name a
  superseded record. It is meant to run in CI.

## In this book

- The **user guide** starts with [Getting started](getting-started.md) and
  ends with a [Command reference](commands.md).
- The **developer guide** explains [how the code is organised](internals.md)
  and [how to work on it](contributing.md).
- The **Decisions** chapter holds the
  [decisions made in the development of `adrlog` itself](adr.md), kept with the
  tool.
- The [Changelog](changelog.md) lists what changed in each release.
