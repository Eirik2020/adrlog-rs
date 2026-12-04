---
id: 1
title: Record architecture decisions
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [process]
---

## Context

We need to record the architectural decisions made on this project.

## Decision

We will use Architecture Decision Records, as described by Michael Nygard in
[Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions).

Each record is a Markdown file with YAML front matter, kept in `docs/adr` and
numbered in sequence. A decision that replaces an earlier one gets a new
record; the earlier record is marked as superseded and moved to
`docs/adr/superseded`.

## Consequences

See Michael Nygard's article, linked above.
