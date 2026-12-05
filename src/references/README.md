References to records in the code and the documentation of the project,
and the ones that point to a record that was superseded or that does not
exist ([ADR 10](https://eirik2020.github.io/adrlog-rs/adr/0010-report-references-in-the-code-to-superseded-records.html)).

## What a reference is

`ADR`, a space or a dash, and an id, which may have leading zeros:
`ADR 1`, `ADR-1` and `ADR-0001` all name record 1. `ADR` must not be the
end of a longer word, and the id must not run on into a letter or a digit.

The examples here name record 1 because `adrlog check` reads this file too,
and record 1 of `adrlog` is not superseded.

## What is read

- The files below `src/` and `docs/` at the top of the git repository
  that holds the ADR directory, as `git ls-files` lists them: the files git
  tracks, and new files that it does not ignore. So a built book in an
  ignored directory is left out. Outside a git repository, nothing is read.
- Not the records in `superseded/`. They are history, and name the records
  of their time.
- In a `.rs` file, only the comments, doc comments included. Strings in
  code, such as the test data of `adrlog` itself, name the records of
  made-up projects. A small lexer finds the comments: it knows strings, raw
  strings, character literals and nested block comments, and keeps every
  line break so that a reference keeps its line.

A record may name the records it supersedes: that is how it says what it
replaces.

## What it does not do

It finds references written in one of the three forms only. A reference
such as "decision 1" is not found.
