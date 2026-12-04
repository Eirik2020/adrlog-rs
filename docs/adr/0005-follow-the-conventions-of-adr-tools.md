---
id: 5
title: Follow the conventions of adr-tools
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [cli, process]
supersedes: [3, 4]
---

## Context

adr-tools is the tool that most people who write decision records already
know. ADR 3 and ADR 4 each chose a behaviour that differs from it. Both had
a reason, but together they make `adrlog` unfamiliar for little gain.

## Decision

We will do what adr-tools does, unless a record says otherwise.

- New records start as `accepted`. `--status proposed` marks a decision
  that is still open. This replaces ADR 3.
- `adrlog new` opens the record in `$VISUAL` or `$EDITOR`, but only on a
  terminal, which keeps the protection that ADR 4 was after. `--no-edit`
  skips the editor. This replaces ADR 4.
- `adrlog init [DIR]` writes the directory to a `.adr-dir` file, and every
  command finds the directory through that file.

Three things stay different: the front matter of ADR 2, the directory for
superseded records of ADR 1, and `docs/adr` as the default directory.

## Consequences

- Habits and scripts from adr-tools carry over.
- Before we add or change a command, we look at what adr-tools does.
- We inherit the quirks of adr-tools unless we record an exception here.
