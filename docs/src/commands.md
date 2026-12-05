# Command reference

Every command also explains itself: run `adrlog help`, or
`adrlog <command> --help`.

| Command | What it does |
|---|---|
| [`adrlog init`](#adrlog-init) | Creates the ADR directory and the first record. |
| [`adrlog new`](#adrlog-new) | Creates a record. |
| [`adrlog list`](#adrlog-list) | Lists the records. |
| [`adrlog show`](#adrlog-show) | Prints a record. |
| [`adrlog status`](#adrlog-status) | Changes the status of a record. |
| [`adrlog supersede`](#adrlog-supersede) | Marks a record as replaced by another record. |
| [`adrlog link`](#adrlog-link) | Links two records. |
| [`adrlog tag`](#adrlog-tag) | Lists the tags, or makes a new one. |
| [`adrlog config`](#adrlog-config) | Shows the settings of the project, or changes one. |
| [`adrlog check`](#adrlog-check) | Reports records that are invalid or inconsistent. |
| [`adrlog generate`](#adrlog-generate) | Prints a table of contents or a graph. |
| [`adrlog completions`](#adrlog-completions) | Prints a script that makes a shell complete `adrlog` commands. |
| [`adrlog skill`](#adrlog-skill) | Prints instructions for an AI agent on how to write records. |
| [`adrlog man`](#adrlog-man) | Writes the manual pages of `adrlog`. |
| [`adrlog mdbook`](#adrlog-mdbook) | Adds the records to an mdBook. |

## Options for every command

`--dir <DIR>` names the ADR directory. It can be given before or after the
command. Without it, `adrlog` uses the environment variable `ADR_DIR`, and
without that it finds the directory itself: see
[The ADR directory](records.md#the-adr-directory).

## adrlog init

```text
adrlog init [--date <YYYY-MM-DD>] [DIR]
```

Creates the ADR directory and record 1, "Record architecture decisions", and
prints the path of that record.

With `DIR`, the records go in that directory, and `adrlog init` writes its path
to a `.adr-dir` file in the current directory so that the other commands find
it. Without `DIR`, they go in the directory that a `.adr-dir` file names, or
else in `docs/adr` below the current directory.

`adrlog init` fails if that directory already has records. It is the only
command that creates the directory: the other commands fail if it does not
exist.

## adrlog new

```text
adrlog new [OPTIONS] <TITLE>...
```

Creates a record with the next id and prints its path. The title can be
given as several words without quotes.

| Option | Effect |
|---|---|
| `-s`, `--supersedes <ID>` | The new record replaces record `ID`. Can be given more than once. See [Superseding](relations.md#superseding). |
| `-l`, `--link <TARGET:LINK:REVERSE-LINK>` | Links the new record to record `TARGET`. Can be given more than once. See [Links](relations.md#links). |
| `--status <STATUS>` | The status to start with: `proposed`, `accepted`, `rejected` or `deprecated`. The default is `accepted`. |
| `--date <YYYY-MM-DD>` | The date of the record. The default is today. |
| `--agent` | Records `Agent` as the decider. See [Owner and decider](records.md#owner-and-decider). |
| `-t`, `--tags <TAGS>` | Tags for the record, separated by commas. Each one has to be in the [list of tags](tags.md). |
| `--no-edit` | Does not open the record in an editor. |

`adrlog new` opens the record in the editor named by `$VISUAL` or, if that is
not set, `$EDITOR`. It does so only when it is run from a terminal, so a
script or a CI job does not wait for an editor.

If the record cannot be created as asked, for example because a tag is not in
the list or a record to supersede does not exist, nothing is written.

## adrlog list

```text
adrlog list [--status <STATUS>] [--tag <TAG>]
```

Prints a table of the records, superseded ones included, with their id,
status, date, title and tags. The options limit the table to the records
with one status or one tag.

## adrlog show

```text
adrlog show <ID>
```

Prints the file of a record as it is.

## adrlog status

```text
adrlog status <ID> <STATUS>
```

Sets the status of a record to `proposed`, `accepted`, `rejected` or
`deprecated`. To mark a record as superseded, use `adrlog supersede`. A record
that is superseded keeps that status. See [Status](records.md#status).

## adrlog supersede

```text
adrlog supersede <OLD> --by <NEW>
```

Marks record `OLD` as replaced by record `NEW`, where both exist already. To
write the new record in the same step, use `adrlog new --supersedes`. See
[Superseding](relations.md#superseding).

## adrlog link

```text
adrlog link <SOURCE> <LINK> <TARGET> <REVERSE-LINK>
```

Records the relation `LINK` from record `SOURCE` to record `TARGET`, and
`REVERSE-LINK` in the other direction. Quote a name of more than one word.
Running the same command twice changes nothing. See
[Links](relations.md#links).

## adrlog tag

```text
adrlog tag list
adrlog tag new <NAME> [DESCRIPTION]...
```

`adrlog tag list` prints the tags that records can use, with the number of
records that use each and its description.

`adrlog tag new` adds a tag to the list. It fails if the tag already exists.
See [Tags](tags.md).

## adrlog config

```text
adrlog config list
adrlog config set <NAME> <VALUE>
```

`adrlog config list` prints the settings of the project with their values.

`adrlog config set` changes a setting. `NAME` is one of the names that
`adrlog config list` prints. The value goes to the `config.yaml` file in the
ADR directory, which is created if the project has none. See
[Settings](records.md#settings).

## adrlog check

```text
adrlog check
```

Prints one line for everything that is wrong with the records, and exits
with status 1 if it found anything. It prints nothing if all is well. See
[Editing a record by hand](records.md#editing-a-record-by-hand) for what it
looks at.

It also reports a record that is longer than the project allows. The limit
is 1000 words unless the [settings](records.md#settings) of the project say
otherwise.

And it reports each comment or page below `src/` and `docs/` that names a
superseded record or one that does not exist, with its file and line. See
[References in the code](relations.md#references-in-the-code).

## adrlog generate

```text
adrlog generate toc [-i <FILE>] [-o <FILE>] [-p <PREFIX>]
adrlog generate graph [-p <PREFIX>] [-e <EXT>]
```

Prints a table of contents in Markdown, or a graph of the records for
Graphviz. See [Reports](publishing.md#reports).

## adrlog completions

```text
adrlog completions <SHELL>
```

Prints a script that makes a shell complete the commands and options of
`adrlog` when you press Tab. `SHELL` is `bash`, `zsh`, `fish`, `powershell`
or `elvish`. See
[Complete commands with Tab](getting-started.md#complete-commands-with-tab)
for how to load the script.

The script completes commands and options. In bash, zsh and fish it also
completes the fixed values of an option, such as the statuses after
`--status`. It does not complete record ids or tags.

## adrlog skill

```text
adrlog skill
```

Prints a skill: a Markdown file that tells an AI agent how to write records
with `adrlog`. It covers when to supersede and when to link, the tag
workflow, when to pass `--agent`, what belongs in each section, and what to
check afterwards.

To give the skill to [Claude Code](https://claude.com/claude-code) in your
project, save it where Claude Code looks for skills:

```sh
mkdir -p .claude/skills/adrlog-record-writing
adrlog skill > .claude/skills/adrlog-record-writing/SKILL.md
```

The skill belongs to the version of `adrlog` that prints it. Save it again
after you upgrade.

Put your own preferences in a file named `conventions.md` in the ADR
directory, not in the skill. The skill tells the agent to read that file
first and to follow it where the two differ, and saving the skill again
does not touch it. For example:

```markdown
# Conventions for our records

- Write records in Norwegian.
- Keep a record under 300 words.
- Add a section "Alternatives" after "Decision".
```

`adrlog` itself does not read `conventions.md`, and does not treat it as a
record. It cannot change what `adrlog check` enforces: for the length
limit, use [`adrlog config`](#adrlog-config).

## adrlog man

```text
adrlog man <DIR>
```

Writes the manual pages of `adrlog` to `DIR`, which it creates if needed.
There is one page for `adrlog` and one for each command, such as
`adrlog-new.1`. This is meant for packaging `adrlog`. To read a page
without installing it, run `man <DIR>/adrlog.1`.

## adrlog mdbook

```text
adrlog mdbook
adrlog mdbook supports <RENDERER>
```

The mdBook preprocessor. mdBook runs both forms itself once the preprocessor
is enabled in `book.toml`: see
[Publishing the records](publishing.md#in-an-mdbook).

## Environment variables

| Variable | Effect |
|---|---|
| `ADR_DIR` | The ADR directory, as with `--dir`. |
| `ADR_DATE` | The date for new records, as with `--date`. adr-tools reads the same variable. |

A variable that is set but empty counts as not set.
| `VISUAL`, `EDITOR` | The editor that `adrlog new` opens a record in. `VISUAL` comes first. It may include options, as in `code --wait`. |

## Exit status

| Status | Meaning |
|---|---|
| 0 | The command did what it was asked. |
| 1 | The command failed, or `adrlog check` found a problem. The reason is on standard error. |
| 2 | The command line was not valid. |
