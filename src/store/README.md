The ADR directory, and every operation that changes it.

The directory is `docs/adr` unless the project names another one:

```text
docs/adr/
├── 0001-record-architecture-decisions.md    records that stand
├── 0003-use-ethercat.md
├── tags.yaml                                the tags records can use
├── config.yaml                              settings, if any are changed
└── superseded/
    └── 0002-use-can.md                      records that were replaced
```

`Store` is the entry point. It finds the directory, reads the records, and
makes the changes behind the commands: creating a record, changing its
status, superseding, linking, adding a tag and changing a setting. Its
`check` reports what is inconsistent, what is longer than the settings of
the project allow, and references in the code to superseded records.

## Rules this module keeps

- **An id is never reused.** A new record gets the highest id in the
  directory plus one, and superseded records count
  ([ADR 11](https://eirik2020.github.io/adrlog-rs/adr/0011-never-reuse-the-id-of-a-record.html)).
- **A superseded record is history.** It moves to `superseded/`, and no
  command changes its status again
  ([ADR 1](https://eirik2020.github.io/adrlog-rs/adr/0001-record-architecture-decisions.html)).
- **Only `adrlog init` creates the directory.** Every other command fails
  when it is not there, so a mistyped path does not start a second set of
  records ([ADR 12](https://eirik2020.github.io/adrlog-rs/adr/0012-create-the-adr-directory-only-with-adrlog-init.html)).
- **A command works out every file it is going to change before it writes
  the first one**, and refuses a result that no longer parses. So a record
  that cannot be changed stops the command while the directory is still as
  it was ([ADR 13](https://eirik2020.github.io/adrlog-rs/adr/0013-work-out-every-change-before-writing-any-file.html)).
- **Writing several files is still not atomic.** If the disk fails halfway,
  run the command again: `adrlog supersede` and `adrlog link` finish what is
  missing. `adrlog check` reports a half-done superseding, but it cannot see
  a link that is missing its link back.

## Finding the directory

As in adr-tools, the nearest directory at or above the current one decides:
by the path in its `.adr-dir` file, or by having `docs/adr`. `--dir` and
`ADR_DIR` override the search.

## Tags and settings

The tags are a map in `tags.yaml`, and a new tag is added as one line at
the end of it, so the comments and the order of the file stay as they are.
The settings are in `config.yaml`, and a change replaces the line of that
one setting. Both rely on files written one entry per line, which is how
`adrlog` writes them. A file that is not valid as it is, is refused rather
than changed.
