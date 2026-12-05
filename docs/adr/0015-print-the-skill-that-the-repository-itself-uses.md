---
id: 15
title: Print the skill that the repository itself uses
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [process]
---

## Context

AI agents write some of the records, and they need to know how: when to
supersede and when to link, when to pass `--agent`, and what goes in each
section. This repository has a skill for its own agents that says so. A
second copy for users would drift from it.

## Decision

We will compile the skill that this repository uses,
`.claude/skills/adrlog-record-writing/SKILL.md`, into the binary, and print
it with `adrlog skill`.

What only this project wants goes in `docs/adr/conventions.md`, not in the
skill. The skill tells agents to read that file of their project first.

## Consequences

- The skill that users get is the one this project tests on itself.
- A change to a command or a rule for records has to update the skill in
  the same change.
- The skill belongs to one version of `adrlog`, so users save it again
  after they upgrade.
