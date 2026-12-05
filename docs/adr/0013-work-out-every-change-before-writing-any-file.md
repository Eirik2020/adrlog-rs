---
id: 13
title: Work out every change before writing any file
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [cli]
---

## Context

Several commands change more than one file. `adrlog supersede` changes two
records and moves one of them, and `adrlog link` changes two records. A
record that a person edited by hand can be in a state that a change cannot
be applied to, such as front matter that is no longer valid.

## Decision

We will work out every change a command makes before it writes the first
file. Each changed text is parsed as it is worked out, and a command that
cannot make every change writes nothing.

Files are then written one by one. A file that moves is moved first and
written after, so that running the command again finishes what a failure
left undone.

## Consequences

- A record that cannot be changed stops the command while the directory is
  still as it was.
- Writing several files is still not atomic. A failure of the disk halfway
  leaves some files changed. Running the command again repairs it, and
  `adrlog check` reports a half-done superseding.
