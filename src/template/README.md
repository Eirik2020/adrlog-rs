The text that `adrlog new` and `adrlog init` start a record with.

A new record has two parts, and they come from different places:

- **The body** is a Markdown file in this folder, compiled into the binary.
  `record.md` holds the three sections of Michael Nygard's format with the
  placeholder text of the adr-tools template
  ([ADR 5](https://eirik2020.github.io/adrlog-rs/adr/0005-follow-the-conventions-of-adr-tools.html)). `init.md` is
  the first record of a project, which records the decision to keep
  records.
- **The front matter** is written by `Draft::render`. It is data, not text:
  every value has to be quoted correctly as YAML, and some keys are only
  there when they apply.

This module only produces text. Giving the record an id and writing the
file is the job of the `store` module, and reading or changing a record
that already exists is in the `adr` module.
