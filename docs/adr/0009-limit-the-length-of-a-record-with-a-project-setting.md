---
id: 9
title: Limit the length of a record with a project setting
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [process]
---

## Context

A decision record is meant to be read, often by someone who was not there
when the decision was made. A record that runs to many pages is rarely read
to the end. Until now, the length of a record was only a convention, and
nothing reported a record that had grown too long.

Projects differ in how much they want in a record, so one fixed limit would
not suit all of them.

## Decision

We will limit the length of a record, and let each project set the limit.

- `adrlog check` reports a record whose text has more words than the limit.
  The front matter does not count.
- The limit is 1000 words, which is about two pages, unless the project sets
  `max_words`. A limit of 0 means no limit.
- `adrlog config set max_words <N>` sets it, and `adrlog config list` shows
  it. The setting is stored in `docs/adr/config.yaml`.
- Superseded records are not measured, because they are history.

The limit counts words and not lines, so that it does not depend on where
the lines of a paragraph are broken.

## Consequences

- A record that is too long fails the check, also in CI.
- A project has one more file in its ADR directory, `config.yaml`, once it
  changes a setting. The file is committed, so everyone checks against the
  same limit.
- The file gives later settings a place to go.
- A project that lowers the limit may have to shorten records that already
  exist, or supersede them.
