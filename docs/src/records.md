# Records

A record is a Markdown file. It starts with front matter, which is YAML
between two `---` lines, and continues with the text of the decision.

```markdown
---
id: 3
title: Use EtherCAT for the motor bus
status: accepted
date: 2026-12-04
owner: Kaldstrand
decider: Kaldstrand
tags: [hardware]
supersedes: 2
---

## Context

...

## Decision

...

## Consequences

...
```

## Fields

| Field | Meaning |
|---|---|
| `id` | Number of the record. Counts up from 1 and is never reused. |
| `title` | The decision in a few words. |
| `status` | Where the decision stands. See [Status](#status). |
| `date` | The day the record was created, as `YYYY-MM-DD`. |
| `owner` | The person who answers for the record. See [Owner and decider](#owner-and-decider). |
| `decider` | Who made the decision: the owner, or `Agent`. |
| `tags` | Topics of the record. See [Tags](tags.md). |
| `supersedes` | The records that this one replaces. See [Superseding and links](relations.md). |
| `superseded_by` | The records that replace this one. |
| `links` | Other relations to records. |

The first six fields are required. The last four are only there when they
apply. `supersedes` and `superseded_by` hold one id, or a list such as
`[2, 5]`.

You may add fields of your own. `adrlog` ignores a field it does not know and
keeps it when it changes the record.

## Status

| Status | Meaning |
|---|---|
| `proposed` | Written down, but not agreed yet. |
| `accepted` | Agreed and in effect. |
| `rejected` | Considered and turned down. |
| `deprecated` | No longer applies, and nothing replaced it. |
| `superseded` | Replaced by a later record. |

A new record is `accepted`, as in adr-tools. For a decision that is still
under discussion, create it with `adrlog new --status proposed` and run
`adrlog status <ID> accepted` once it is agreed.

`adrlog status` sets every status except `superseded`. A record becomes
superseded through `adrlog new --supersedes` or `adrlog supersede`, because that
involves a second record.

## Owner and decider

Every record names two parties.

- The **owner** is the person in whose session the record was made. It is
  always a human. `adrlog` reads it from `git config user.name`, and there is no
  option to set it to anything else. Without a git user name, `adrlog new`
  fails.
- The **decider** is who made the decision. It is the owner, or `Agent` when
  an AI agent made the decision while working for the owner.

`adrlog new` records the owner as the decider. `adrlog new --agent` records
`Agent`:

```yaml
# A decision made by Kaldstrand
owner: Kaldstrand
decider: Kaldstrand

# A decision made by an agent in a session of Kaldstrand
owner: Kaldstrand
decider: Agent
```

So every record has a person who answers for it, and the records show which
decisions an agent made.

## File names

The file name of a record is its id in four digits and its title in
lowercase with dashes: `0003-use-ethercat-for-the-motor-bus.md`. `adrlog` only
treats a file as a record if its name starts with a number and a dash, so
other files in the directory, such as a `README.md`, are left alone.

## The ADR directory

The records are in `docs/adr`, and superseded records are in
`docs/adr/superseded`.

To keep them somewhere else, give `adrlog init` a directory. It writes that
directory to a `.adr-dir` file in the current directory, as adr-tools does.

The commands work from any directory inside the project. They look upwards
from the current directory for a `.adr-dir` file or a `docs/adr` directory
and use the first one they find. The option `--dir <DIR>` or the environment
variable `ADR_DIR` overrides the search.

Only `adrlog init` creates the directory. Every other command fails if the
directory does not exist, so a mistyped path does not start a second set of
records.

## Editing a record by hand

The text of a record is yours to write, and you can edit the front matter by
hand too. When `adrlog` changes a record later, it replaces only the lines of
the field it changes, and keeps your other lines and comments as they are.

Run `adrlog check` after you have edited front matter. It reports, among other
things:

- front matter that is missing or not valid,
- two records with the same id,
- a file name that does not start with the id of the record,
- a superseded record outside `superseded/`, or the other way round,
- a record that supersedes or links to a record that does not exist,
- a tag that is not in the list of tags,
- a decider that is neither the owner nor `Agent`.

While a record is invalid, the other commands refuse to run and name the file
that has to be fixed.

`adrlog check` cannot see a link that is missing its link back, because the two
directions of a link have different names. Use `adrlog link` to make links, and
this does not come up.
