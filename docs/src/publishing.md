# Publishing the records

The records are Markdown files, so they can be read where they are. `adrlog` can
also put them in an mdBook, and it can print two reports about them.

## In an mdBook

`adrlog mdbook` is a preprocessor for [mdBook](https://rust-lang.github.io/mdBook/).
It adds the records to a chapter of a book each time the book is built, so
the book always shows the records as they are in the files.

Enable it in `book.toml`:

```toml
[preprocessor.adrlog]
command = "adrlog mdbook"
```

Then create a chapter for the records, and put the marker `<!-- adr -->` on a
line of its own where the records should go:

```markdown
# Architecture Decision Records

The decisions made in this project.

<!-- adr -->
```

List the chapter in `SUMMARY.md` like any other chapter. When the book is
built:

- The marker becomes a table of the records that stand, with their status,
  date and tags.
- Each of those records becomes a sub-chapter. Its page shows the fields of
  the record and links to the records it supersedes or is linked to.
- Superseded records get a sub-chapter of their own, named "Superseded",
  with its own table. They are not in the main table.

The address of the page of a record does not change when the record is
superseded.

### Where the preprocessor finds the records

The preprocessor finds the ADR directory the way the other commands do, but
it starts at the directory of `book.toml`: it looks there and in the
directories above for a `.adr-dir` file or a `docs/adr` directory. A book in
`docs/` therefore finds the records in `docs/adr` by itself.

To use another directory, set `dir`, relative to `book.toml`:

```toml
[preprocessor.adrlog]
command = "adrlog mdbook"
dir = "../decisions"
```

Only the first chapter with the marker gets the records. The marker does not
count inside a code block, so a chapter can show it as an example.

To make `mdbook serve` rebuild the book when a record changes, tell mdBook to
watch the directory:

```toml
[build]
extra-watch-dirs = ["adr"]
```

The preprocessor is built for mdBook 0.5.

## Reports

### A table of contents

`adrlog generate toc` prints a Markdown list with a link to every record. It is
useful for a `README.md` in the ADR directory, which makes the records easy
to browse on a site such as GitHub:

```console
$ adrlog generate toc
# Architecture Decision Records

* [1. Record architecture decisions](0001-record-architecture-decisions.md)
* [2. Use CAN for the motor bus](superseded/0002-use-can-for-the-motor-bus.md)
* [3. Use EtherCAT for the motor bus](0003-use-ethercat-for-the-motor-bus.md)
```

| Option | Effect |
|---|---|
| `-i <FILE>` | Puts the contents of a Markdown file before the list. |
| `-o <FILE>` | Puts the contents of a Markdown file after the list. |
| `-p <PREFIX>` | Puts a prefix before the path in each link. |

### A graph

`adrlog generate graph` prints the records and the relations between them in the
language of [Graphviz](https://graphviz.org/). Pipe it into `dot` to get a
picture:

```sh
adrlog generate graph | dot -Tsvg > graph.svg
```

There is a node for every record, in the order of their ids, with a dotted
arrow from each record to the next. A solid arrow shows that a record
supersedes another, or links to it.

A link is stored in both records. The graph leaves out the direction whose
name ends in "by", such as "Amended by", so that such a link is drawn once.
A link whose two names both do not end in "by", such as "Relates to" in
both records, is drawn in both directions.

Each node links to the published page of its record, which is the file name
with `.html` in place of `.md`.

| Option | Effect |
|---|---|
| `-e <EXT>` | Uses another extension than `.html` in the links. |
| `-p <PREFIX>` | Puts a prefix before each link. |
