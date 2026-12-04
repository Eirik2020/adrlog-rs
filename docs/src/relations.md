# Superseding and links

Records refer to each other in two ways. One record can replace another, and
two records can be related in a way that you name yourself.

## Superseding

A record is not rewritten when the decision changes. The new decision gets a
new record, and the old one is kept as history.

To write the new record and retire the old one in one step:

```sh
adrlog new --supersedes 2 Use EtherCAT for the motor bus
```

To retire a record in favour of one that already exists:

```sh
adrlog supersede 2 --by 3
```

Either way, `adrlog` does three things to the old record:

- it sets the status to `superseded`,
- it adds `superseded_by` with the id of the new record,
- it moves the file to `docs/adr/superseded`.

The new record gets `supersedes` with the id of the old one:

```yaml
# docs/adr/0003-use-ethercat-for-the-motor-bus.md
supersedes: 2

# docs/adr/superseded/0002-use-can-for-the-motor-bus.md
status: superseded
superseded_by: 3
```

A record can supersede several records: give `--supersedes` more than once.

A superseded record is history. It cannot be superseded again, and
`adrlog status` does not change it.

## Links

A link is any other relation between two records, such as one record amending
another. You choose the name of the link and the name of the link back:

```sh
adrlog link 12 Amends 10 "Amended by"
```

This is the form adr-tools uses: source, link, target, reverse link. `adrlog`
writes both directions to a `links` map in the front matter:

```yaml
# In record 12
links:
  Amends: 10

# In record 10
links:
  Amended by: 12
```

A relation can point to several records, as in `Relates to: [4, 7]`.

To link a record as you create it, use `--link` with the target, the link and
the reverse link, separated by colons:

```sh
adrlog new --link "10:Amends:Amended by" Send feedback frames at 2 kHz
```

The name of a link is free text, so be consistent: `Amends` and `amends` are
two different relations.

Superseding is not a link. `adrlog link 3 Supersedes 2 "Superseded by"` is
refused, because superseding also changes the status and the place of the old
record.
