---
id: 2
title: Keep record metadata in YAML front matter
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [format]
links:
  Amended by: [6, 7, 8]
---

## Context

adr-tools keeps the number and title of a record in its heading, the date on
a line of its own and the status in a `## Status` section. Links to other
records are sentences in that section. A tool that wants any of this has to
parse prose.

We want to list the records, check them for consistency and publish them in
a book, and all three need the metadata.

## Decision

We will keep the metadata of a record in YAML front matter: `id`, `title`,
`status`, `date` and `deciders`, plus `supersedes` and `superseded_by` when
they apply. The body holds only the Context, Decision and Consequences
sections.

## Consequences

- `adrlog list`, `adrlog check` and the mdBook preprocessor read the metadata
  without parsing prose.
- Our records are not compatible with adr-tools. Neither tool can read the
  files of the other.
- A command that changes a record rewrites only the front matter lines it
  has to, so formatting written by hand survives.
- A Markdown viewer that does not know front matter shows it as plain text
  above the first heading.
