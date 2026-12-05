---
id: 11
title: Never reuse the id of a record
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [format]
---

## Context

Records refer to each other by id: in `supersedes`, `superseded_by` and
`links`, and in the text and the code, as `ADR 2`. A superseded record is
kept as history in `superseded/`, and references to it stay in old records
and in the history of the repository.

## Decision

We will never give an id to a second record. A new record gets the highest
id in the ADR directory plus one, and the superseded records count.

## Consequences

- An id names the same decision for as long as the repository exists, also
  in old commits and in references written before the record was
  superseded.
- The ids of the records that stand have gaps where records were
  superseded.
- Deleting the record with the highest id frees its id again. Records are
  not meant to be deleted, so `adrlog` does not guard against this.
