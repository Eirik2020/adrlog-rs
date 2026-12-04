---
id: 7
title: Record the owner and the decider of every record
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [format]
links:
  Amends: 2
---

## Context

ADR 2 gave every record a `deciders` list of free names. In this project a
decision is made by a person, or by an AI agent that works in the session of
a person. The list could not tell these two cases apart, and it did not say
which person answers for a decision that an agent made.

## Decision

We will replace `deciders` with two fields.

- `owner` is the person in whose session the record was made. It is always
  a human. `adrlog` takes it from `git config user.name` and has no option to
  set it to anything else.
- `decider` is who made the decision: the owner, or `Agent` when an agent
  made it. `adrlog new --agent` records the second case.

## Consequences

- Every record names a person who answers for it, also when an agent made
  the decision.
- The records show which decisions an agent made, so that the owner can
  find and review them.
- `adrlog new` fails when git has no user name.
- A record cannot name several people who decided together.
- `adrlog check` reports a decider that is neither the owner nor `Agent`.
