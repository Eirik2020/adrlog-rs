---
name: adrlog-record-writing
description: Use when writing, superseding, linking or reviewing architecture decision records in a repo that uses adrlog (Markdown records with YAML front matter in docs/adr).
---

# Writing adrlog decision records

adrlog (https://github.com/Eirik2020/adrlog-rs) keeps one decision per Markdown
file. The tool owns the front matter; you write the body. Create and relate
records with the commands, never by hand-writing a new file.

## The project's own conventions

This skill is the same for every project: `adrlog skill` prints it. What a
project wants done differently is in `conventions.md` in its ADR directory
(`docs/adr/conventions.md` unless `.adr-dir` names another directory).

If that file exists, read it before you write. Where it differs from this
skill, follow the file. It can change how records are written, such as
their language, length, extra sections or preferred tags. It cannot change
what the tool enforces, such as the front matter or the list of tags.

## Before you write

1. Confirm the repo uses adrlog: a `docs/adr` directory or a `.adr-dir` file.
   If neither exists, stop and ask; only `adrlog init` creates the directory.
2. Run `adrlog list` and read the records the new decision touches
   (`adrlog show <ID>`). Decide which case applies:
   - New decision, nothing earlier affected: plain `new`.
   - Replaces an earlier decision entirely: `new --supersedes <ID>`.
   - Changes part of an earlier decision that otherwise stands: `new` with
     an `Amends` link. This is how adrlog-rs's own records do it (ADR 6, 7
     and 8 amend ADR 2); the amended record's text is left as written.
3. Run `adrlog tag list`. Use an existing tag if one fits. Make a new one
   with `adrlog tag new <name> "<description>"` only if none fits. A tag is
   one word of letters, digits, `-`, `_`, `.`.

## Create the record

```sh
adrlog new --no-edit [--agent] [--status proposed] \
  [--tags a,b] [--supersedes <ID>]... \
  [--link "<TARGET>:<Link>:<Reverse link>"]... <Title words>
```

- Always pass `--no-edit`, so no editor is opened.
- `--agent`: pass it when you, the agent, made the decision. Leave it out
  when the user made the decision and you are only writing it down. The
  owner is always the human, read from `git config user.name`; there is no
  way to set it and `new` fails without it.
- Status defaults to `accepted`. Use `--status proposed` for a decision the
  user has not agreed to yet, then `adrlog status <ID> accepted` later.
- `--supersedes` sets the old record to `superseded`, adds `superseded_by`,
  and moves its file to `docs/adr/superseded/`. Repeat the flag to replace
  several records. A superseded record cannot be superseded again or have
  its status changed.
- Links: use the same names the repo already uses, with the same
  capitalisation (`Amends` / `Amended by`, `Relates to`). Names are free
  text, so `amends` would be a different relation. Superseding is not a
  link; `adrlog link ... Supersedes ...` is refused.
- The command prints the path of the new file. If anything is invalid (unknown
  tag, missing record), nothing is written.

Title: the decision in a few words, imperative, sentence case, no trailing
period. Examples from adrlog-rs: "Keep record metadata in YAML front
matter", "Tag records from a shared list of tags". The file name is derived
from it (`0007-record-the-owner-...md`), so do not rename the file.

## Front matter (reference; the tool writes it)

```yaml
---
id: 3                     # counts up, never reused
title: Use EtherCAT for the motor bus
status: accepted          # proposed | accepted | rejected | deprecated | superseded
date: 2026-12-04          # creation day
owner: Kaldstrand         # git user.name, always a human
decider: Kaldstrand       # the owner, or Agent
tags: [hardware]          # optional, each must be in tags.yaml
supersedes: 2             # optional, one id or [2, 5]
superseded_by: 4          # optional, set by the tool
links:                    # optional, set by `adrlog link` / `--link`
  Amends: 10
  Relates to: [4, 7]
---
```

The first six fields are required. Do not edit `id`, `date`, `owner`,
`supersedes`, `superseded_by` or `links` by hand; use `adrlog status`,
`adrlog supersede <OLD> --by <NEW>` and `adrlog link <SRC> <Link> <TARGET>
"<Reverse link>"`. The one routine hand edit is `tags` on an existing
record, because there is no command for it. Unknown fields are kept.

## Write the body

The new file contains three sections with placeholder sentences. Replace
all three placeholders; `adrlog check` does not notice leftover placeholder
text. Keep exactly these headings, in this order, and add no `#` title
heading (the title lives in the front matter):

```markdown
## Context

## Decision

## Consequences
```

**Context**: the facts that force the decision, in plain present tense.
What exists now, what it cannot do, what we need. No decision and no
advocacy here. Name earlier records as `ADR 2`. Usually one or two short
paragraphs.

**Decision**: starts with "We will ..." and states the decision in one
sentence. Follow with a short list or a small code block when the decision
has parts (field names, command forms, a YAML shape). Say what is decided,
not how to implement it. When superseding or amending, say which part of
which record this replaces ("This replaces ADR 3.").

**Consequences**: a bulleted list, one consequence per bullet, each a full
sentence. List what becomes easier and what becomes harder or impossible,
in the same neutral tone. The adrlog-rs records routinely include the costs
("A record cannot name several people who decided together."). Do not
invent a downside to balance the list, and do not leave out a real one.

Style, as used in adrlog-rs's own records:

- One decision per record. A second decision gets a second record.
- Short: most of the repo's records are 150 to 250 words. `adrlog check`
  fails above `max_words` (default 1000, body only, front matter excluded).
- Plain declarative sentences, "we" for the project, no hedging, no
  marketing words.
- Commands, flags, field names, file paths and values in backticks.
- Wrap prose at about 78 columns.
- Write for a reader who was not there when it was decided.

## After writing

1. Run `adrlog check`. It must print nothing and exit 0. It reports invalid
   front matter, duplicate ids, file names that do not match the id,
   superseded records in the wrong place, references to missing records,
   unknown tags, a decider that is neither the owner nor `Agent`, and
   records over the word limit. It also reports each comment or page below
   `src/` and `docs/` that names a superseded or missing record (as
   `ADR 2`, `ADR-2` or `ADR-0002`).
2. After superseding a record, update the references that `adrlog check`
   reports to name the record that replaced it. A record may keep naming the
   records it supersedes.
3. Never rewrite an existing record to change its decision. Fixing a typo
   is fine; a changed decision is a new record that supersedes or amends.
4. Commit the new record together with every file the command touched: the
   moved superseded record, the record on the other end of a link, and
   `tags.yaml` if a tag was added.
5. Tell the user the id, title, status, and whether the decider was
   recorded as `Agent`.

## Example

ADR 7 of adrlog-rs, shortened. The user made this decision, so the command
has no `--agent`.

```sh
adrlog tag list
adrlog new --no-edit --tags format \
  --link "2:Amends:Amended by" Record the owner and the decider of every record
```

```markdown
## Context

ADR 2 gave every record a `deciders` list of free names. A decision here is
made by a person, or by an AI agent working in that person's session. The
list cannot tell the two apart.

## Decision

We will replace `deciders` with two fields, `owner` and `decider`.

## Consequences

- Every record names a person who answers for it.
- A record cannot name several people who decided together.
```
