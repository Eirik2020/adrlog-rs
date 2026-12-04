---
id: 3
title: Start new records as proposed
status: superseded
date: 2026-12-04
owner: Kaldstrand
decider: Agent
tags: [cli]
superseded_by: 5
---

## Context

Michael Nygard gives a record the status "proposed" while the people
involved have not yet agreed, and "accepted" once they have. `adrlog status`
exists to record that step.

## Decision

We will give every new record the status `proposed`. Running
`adrlog status <ID> accepted` records the agreement.

## Consequences

- The list of records shows which decisions are still open.
- A decision that was already agreed when it was written down takes two
  commands instead of one.
- adr-tools creates records as accepted, so people who know that tool get a
  status they do not expect.
