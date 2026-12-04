# Getting started

## Install

You need a Rust toolchain (1.88 or later) and git.

```sh
cargo install adrlog
```

This installs one binary, `adrlog`.

`adrlog` takes the owner of a new record from git, so git has to know your name:

```sh
git config --global user.name "Your Name"
```

## Start a decision log

Run `adrlog init` at the root of your project:

```console
$ adrlog init
docs/adr/0001-record-architecture-decisions.md
```

It creates the directory `docs/adr` and the first record, which records the
decision to keep records. To use another directory, name it:
`adrlog init doc/decisions`.

## Record a decision

```console
$ adrlog new Use CAN for the motor bus
docs/adr/0002-use-can-for-the-motor-bus.md
```

`adrlog new` creates the next record and opens it in your editor, with the three
sections ready to fill in. It prints the path of the record when the editor
closes. The editor is the one named by `$VISUAL` or `$EDITOR`.

Write the three sections:

- **Context**: the situation and the forces at play, in neutral terms.
- **Decision**: what you will do, in full sentences: "We will ...".
- **Consequences**: what becomes easier and what becomes harder. List all of
  them, not only the good ones.

Keep a record short. One page is a good length, and `adrlog check` reports
a record of more than about two pages. See [Length](records.md#length).

## Replace a decision

When a decision changes, do not edit the old record. Create a new one that
supersedes it:

```console
$ adrlog new --supersedes 2 Use EtherCAT for the motor bus
docs/adr/0003-use-ethercat-for-the-motor-bus.md
```

Record 2 is now marked as superseded, points to record 3, and has moved to
`docs/adr/superseded`.

## See what is there

```console
$ adrlog list
  ID  STATUS      DATE        TITLE
   1  accepted    2026-12-04  Record architecture decisions
   2  superseded  2026-12-04  Use CAN for the motor bus
   3  accepted    2026-12-04  Use EtherCAT for the motor bus
```

`adrlog show 3` prints a record.

## Check the records

```console
$ adrlog check
```

`adrlog check` prints nothing when all is well. Otherwise it lists what is wrong
and exits with an error, which makes it a good step in CI. Run it after you
have edited front matter by hand.

## Complete commands with Tab

`adrlog` can make your shell complete its commands and options when you
press Tab. `adrlog completions <SHELL>` prints the script for that. Load it
when the shell starts:

| Shell | Add this line to | Line |
|---|---|---|
| bash | `~/.bashrc` | `source <(adrlog completions bash)` |
| zsh | `~/.zshrc`, after `compinit` | `source <(adrlog completions zsh)` |
| fish | `~/.config/fish/config.fish` | `adrlog completions fish \| source` |
| PowerShell | your profile | `adrlog completions powershell \| Out-String \| Invoke-Expression` |

Open a new shell, type `adrlog su` and press Tab: the shell completes it to
`adrlog supersede`. In bash, zsh and fish, the fixed values of an option
are completed too, such as the statuses after `adrlog new --status`. Record
ids and tags are not completed.

## Next

- [Records](records.md) explains every field of a record.
- [Superseding and links](relations.md) covers how records refer to each
  other.
- [Publishing the records](publishing.md) shows how to put the records in an
  mdBook.
