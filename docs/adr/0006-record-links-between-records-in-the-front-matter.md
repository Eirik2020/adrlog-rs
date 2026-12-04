---
id: 6
title: Record links between records in the front matter
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [format]
links:
  Amends: 2
---

## Context

`adrlog link 12 Amends 10 "Amended by"` in adr-tools writes a relation with a
free name into the Status section of both records. ADR 2 moved the metadata
to front matter, but it only defined fields for superseding.

## Decision

We will record links in a `links` map in the front matter. Each key is the
name of a relation, and its value is one id or a list of ids:

```yaml
links:
  Amends: 10
  Relates to: [4, 7]
```

`adrlog link` writes the link into the source and the reverse link into the
target, as adr-tools does. Superseding keeps its own fields, because it also
changes the status and the place of the old record.

## Consequences

- The name of a relation is free text, so a typing mistake creates a new
  relation.
- `adrlog check` can tell that a linked record exists, but not that the
  reverse link matches.
- `adrlog generate graph` draws each link once. Like adr-tools, it takes a
  name that ends in "by" for the reverse link and leaves it out.
