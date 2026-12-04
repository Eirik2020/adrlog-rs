---
id: 4
title: Open the editor only on request
status: superseded
date: 2026-12-04
owner: Kaldstrand
decider: Agent
tags: [cli]
superseded_by: 5
---

## Context

`adrlog new` creates a file that the author still has to fill in. adr-tools
opens the file in an editor right away. An editor that opens unasked blocks
a script or a CI job that calls `adrlog new`, because nobody is there to close
it.

## Decision

We will open the editor only when `adrlog new` is given `--edit`.

## Consequences

- Scripts and CI jobs never wait for an editor.
- Writing a record by hand, which is the common case, takes an extra flag
  or an extra step.
- People who know adr-tools expect the editor to open and have to learn the
  flag.
