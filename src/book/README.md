The mdBook preprocessor behind `adrlog mdbook`
([ADR 14](https://eirik2020.github.io/adrlog-rs/adr/0014-make-the-record-pages-in-the-mdbook-preprocessor.html)).

mdBook runs a preprocessor as a command: it writes the whole book to the
command as JSON, and reads the changed book back. `AdrPreprocessor` adds the
records to that book. The book therefore always shows the records as they
are on disk, and no generated page has to be committed.

## Where the records go

The records go into the first chapter that has the marker `<!-- adr -->` on
a line of its own:

- The marker becomes a table of the records that stand.
- Each of those records becomes a sub-chapter.
- Superseded records go below one more sub-chapter, "Superseded", which has
  a table of its own. They stay out of the main list that way.

A marker in running text, in a code block, or indented as far as a code
block does not count, so a chapter can show the marker as an example. Which
lines are code is left to a Markdown parser, pulldown-cmark.

## The pages

The pages exist only in the book that is sent back: a record has no
Markdown file under the `src` of the book. The page of a record is
`adr/<file name>.html` next to the chapter, whatever its status, so the
address does not change when the record is superseded and links to it keep
working. Only its place in the table of contents changes.

The page shows the fields of the record, and links to the records it
supersedes, is superseded by, or is linked to.
