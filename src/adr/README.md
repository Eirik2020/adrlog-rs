The format of a record file, and how to read and change one.

A record is a Markdown file that starts with YAML front matter between two
`---` lines, and continues with the text of the decision. `FrontMatter`
lists the keys, and `Adr` is a record as read from disk: the front matter,
the Markdown body and the path. The metadata is in front matter so that a
program can read it without interpreting prose
([ADR 2](https://eirik2020.github.io/adrlog-rs/adr/0002-keep-record-metadata-in-yaml-front-matter.html)).

## Changing a record

Records are written by people as well as by this tool, so a change to a
record never rewrites the whole front matter
([ADR 2](https://eirik2020.github.io/adrlog-rs/adr/0002-keep-record-metadata-in-yaml-front-matter.html)).
`set_field` replaces or adds the lines of one key and leaves every other
line as written: the order of the keys, the comments on other keys, the line
endings, and keys that this tool does not know. Only a comment inside the
value that is replaced is lost with it.

The old value is found by its layout, not by parsing it, so a changed text
can come out invalid. The caller parses every changed text before it writes
it; the store does that for every command.

## What else is here

- The helpers that format a value for the front matter: a YAML scalar, a
  list of ids, and the map of links.
- The rule for what a tag may look like: one word
  ([ADR 8](https://eirik2020.github.io/adrlog-rs/adr/0008-tag-records-from-a-shared-list-of-tags.html)).
- Escaping text from the front matter for the modules that show it in
  Markdown.

The text of a new record is in the `template` module. Everything that
involves the directory or more than one record is in the `store` module.
