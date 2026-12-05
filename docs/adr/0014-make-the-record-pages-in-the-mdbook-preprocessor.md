---
id: 14
title: Make the record pages in the mdBook preprocessor
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [book]
---

## Context

The records belong in the project's book, next to the rest of the
documentation. Generated Markdown files would have to be committed and kept
in step with the records. A record also moves to `superseded/` when it is
superseded, and a page that moved with it would break every link to it.

## Decision

We will add the records to the book in an mdBook preprocessor,
`adrlog mdbook`, each time the book is built.

- The chapter with the marker `<!-- adr -->` gets a table of the records
  that stand, and a sub-chapter for each of them. Superseded records go
  below a sub-chapter of their own.
- The page of a record is `adr/<file name>.html` next to that chapter,
  whatever the status of the record, so its address does not change when
  it is superseded.

## Consequences

- The book always shows the records as they are in the files, and no
  generated page is committed.
- Links to the page of a record keep working after it is superseded.
- Building the book needs `adrlog` installed, and the book of `adrlog`
  itself builds it from source.
