---
id: 8
title: Tag records from a shared list of tags
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [format]
links:
  Amends: 2
---

## Context

Tags group the records by topic, so that `adrlog list --tag` finds the
decisions about one area. When everyone who writes a record invents its
tags, one topic ends up under several names, such as `cli`, `CLI` and
`commands`, and a filter misses records.

## Decision

We will keep the tags that records can use in `docs/adr/tags.yaml`, a map
from each tag to a short description. Tagging a record goes like this:

1. `adrlog tag list` shows the tags.
2. If one of them fits, use it.
3. If none fits, `adrlog tag new <NAME> [DESCRIPTION]` makes a new one. It
   fails when the tag already exists, also when only the case differs.

A tag is a single word. `adrlog new --tags` accepts only tags from the list
and writes them to a `tags` list in the front matter.

## Consequences

- One topic keeps one tag.
- A new tag is a deliberate step, and it shows up in review as a change to
  `tags.yaml`.
- `adrlog check` reports a record with a tag that is not in the list.
- There is no command to tag an existing record or to rename or remove a
  tag. Those changes are made by hand in the files.
