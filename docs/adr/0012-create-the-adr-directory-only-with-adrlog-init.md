---
id: 12
title: Create the ADR directory only with adrlog init
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [cli]
---

## Context

Every command finds the ADR directory by looking upwards from the current
directory, or takes it from `--dir` or `ADR_DIR`. A mistyped path, or a
command run outside the project, would otherwise lead to a directory that
does not exist.

## Decision

We will create the ADR directory only in `adrlog init`. Every other command
fails with an error that names the path when the directory is not there.

## Consequences

- A mistyped `--dir` cannot start a second set of records next to the real
  one.
- A project has to run `adrlog init` once before any other command works.
- `adrlog init` refuses a directory that already has records, so it cannot
  start the numbering over.
