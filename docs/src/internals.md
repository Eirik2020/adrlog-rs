# How the code is organised

`adrlog` is one binary crate of about 3,100 lines. This chapter is the map.

The modules that need an explanation of how they work have a `README.md` in
a folder next to their file, such as `src/store/README.md` next to
`src/store.rs`. The README is the module's page in rustdoc, and the
chapters below this one in the book. The other modules start with a short
description of what they are for. Read all of them as pages in the
[rustdoc of `adrlog`](https://eirik2020.github.io/adrlog-rs/rustdoc/adrlog/),
which is built from the `main` branch, or build them from your checkout with
`cargo doc --no-deps --open`.

## Modules

| File | Responsibility |
|---|---|
| `src/main.rs` | The command line: the commands and their options, and the code that turns a command into calls to the other modules. |
| `src/adr.rs` | The format of one record file: reading it, and changing one key of its front matter. |
| `src/template.rs` | The text a new record starts with. The bodies are the Markdown files in `src/template/`. |
| `src/store.rs` | The ADR directory: finding it, reading all records, and every operation that changes files. |
| `src/references.rs` | References to records in the files of the repository, for `adrlog check`. |
| `src/generate.rs` | The reports of `adrlog generate`. |
| `src/book.rs` | The mdBook preprocessor. |

The modules build on each other in one direction:

- `adr.rs` uses none of the others. It knows about one file, not about
  directories.
- `template.rs` uses `adr.rs`.
- `references.rs` uses `adr.rs`. It asks git which files the repository
  has, and reads them; it changes no files.
- `store.rs` uses `adr.rs`, `template.rs` and `references.rs`. It knows
  nothing about the command line.
- `generate.rs` and `book.rs` use `store.rs` and `adr.rs` to read the
  records. They change no files.
- `main.rs` uses all of them. Only `main.rs` reads who the user is, what day
  it is and which editor to open, and it passes those on.

## What happens when a command runs

Take `adrlog new --supersedes 2 Use EtherCAT`:

1. `main.rs` parses the command line with [clap](https://docs.rs/clap), reads
   the owner from `git config user.name` and takes today's date.
2. `Store::discover` finds the ADR directory. It looks upwards from the
   current directory for a `.adr-dir` file or a `docs/adr` directory.
3. `Store::create` reads and parses every record in the directory. Nothing is
   cached between runs. The files are the only state.
4. It checks the request: the tags are in `tags.yaml`, and record 2 exists
   and is not superseded already.
5. It works out the text of every file it will change: the new record, which
   `template::Draft` renders, and record 2 with its new status.
6. It writes the new record, moves record 2 to `superseded/` and writes it.
7. `main.rs` opens the new record in the editor and prints its path.

The other commands follow the same steps with a different operation in the
middle.

## Design rules

The code keeps a few rules. A change that breaks one of them needs a good
reason, and probably a [decision record](adr.md).

**The files are the only state.** There is no index and no cache. Every
command reads the directory again. This keeps the tool honest about records
that were edited by hand, and the number of records in a project is small
enough that speed does not matter.

**What a project sets is in the project.** The `.adr-dir` file, the list of
tags and the settings in `config.yaml` are files in the repository. `adrlog`
has no configuration file of its own in the home directory of the user, so
every checkout is checked against the same rules.

**A change to a record touches only the lines it has to.** People write
records, so `adrlog` does not parse the front matter and write it out again:
that would reorder keys and drop comments. `adr::set_field` replaces the
lines of one key and leaves every other line alone.

**A changed record is parsed before it is written.** `set_field` finds the
old value by its layout, and YAML allows layouts it does not expect. So every
rewritten text is parsed again, and a result that does not parse is refused.

**A command writes nothing until it knows every change will work.** A command
that changes two records adds both changes to a `store::Changes` and writes
them at the end. If the second record cannot be changed, the first one is not
touched.

**Ids are never reused.** A new record gets the highest id in the directory
plus one, and superseded records count.

**Only `adrlog init` creates the directory.** A mistyped `--dir` must not start
a second set of records.

**The owner comes from git and nowhere else.** There is no option that sets
it, because the owner is the person who answers for the record.

## The preprocessor

mdBook runs a preprocessor as a command. It writes the whole book to the
command as JSON, and reads the changed book back. `book.rs` looks for the
chapter that has the marker `<!-- adr -->` on a line of its own, and adds to
that chapter:

- a table of the records that stand, in place of the marker,
- a sub-chapter for each of those records,
- a sub-chapter "Superseded" with the records that were replaced.

The pages exist only in the book that is sent back. No Markdown file is
generated under `src`, so there is nothing to commit or to keep in step.

The marker counts only outside code blocks. Otherwise a chapter that explains
the marker, such as [Publishing the records](publishing.md), would be filled
with records itself. `book.rs` leaves that judgement to a Markdown parser,
[pulldown-cmark](https://docs.rs/pulldown-cmark).

## What clap does

The command line is defined with [clap](https://docs.rs/clap), and several
things come from those definitions and are not written by hand:

- the help texts, which are the doc comments on the commands and options,
- the values an option accepts, with the error for any other value,
- the shell completions (`adrlog completions`) and the manual pages
  (`adrlog man`),
- reading `ADR_DIR` and `ADR_DATE` from the environment.

So a new command or option gets all of these by being defined. A unit test
in `main.rs` lets clap check the definitions for mistakes.

## Where to make a change

| To | Change |
|---|---|
| Add a command or an option | The `Command` type in `main.rs` and the `match` in `run`. The doc comments there are the help texts. Put the work in `store.rs` and add a test to `tests/cli.rs`. |
| Add a front matter field | `FrontMatter` in `adr.rs` to read it, `Draft` in `template.rs` to write it, `Store::check` if it can be wrong, and `page_content` in `book.rs` to show it. |
| Change the text of a new record | `src/template/record.md`, or `src/template/init.md` for record 1. |
| Add a check | `Store::check` in `store.rs`, and a case in the test `check_reports_inconsistent_records`. A check of the files outside the ADR directory goes in `references.rs`, with a case in `check_reports_references_to_superseded_records`. |
| Add a setting | In `store.rs`: a field of `Settings` with its default, a variant of `Setting` with its name, and a case in `Settings::value` and in `Setting::parse`. Add it to the table in [Settings](records.md#settings). |
| Change the pages in the book | `fill`, `index_table` and `page_content` in `book.rs`. |
