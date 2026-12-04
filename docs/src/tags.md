# Tags

Tags group the records by topic, so that you can find the decisions about one
area:

```console
$ adrlog list --tag hardware
  ID  STATUS      DATE        TITLE
   2  superseded  2026-12-04  Use CAN for the motor bus  [hardware]
   3  accepted    2026-12-04  Use EtherCAT for the motor bus  [hardware]
```

## The list of tags

A record can only use a tag that is in the list of tags. Without such a list,
one topic soon ends up under several names, such as `hardware`, `Hardware`
and `hw`, and a filter misses records.

The list is the file `tags.yaml` in the ADR directory. It maps each tag to a
description, one tag per line:

```yaml
hardware: Boards, buses and wiring
firmware: Code that runs on the controllers
```

## Tagging a record

1. Look at the tags that exist:

   ```console
   $ adrlog tag list
   TAG       RECORDS  DESCRIPTION
   hardware        2  Boards, buses and wiring
   ```

2. If one of them fits, use it:

   ```sh
   adrlog new --tags hardware Use shielded cable for the motor bus
   ```

3. If none fits, make a new tag and then use it:

   ```sh
   adrlog tag new safety "Protection of people and equipment"
   adrlog new --tags safety Add a hardware emergency stop
   ```

`adrlog tag new` fails if the tag already exists, also when only the case
differs. `adrlog new` fails if it is given a tag that is not in the list.

Give several tags separated by commas: `--tags hardware,safety`.

## Rules for a tag

A tag is a single word of letters, digits, `-`, `_` and `.`. The description
is optional, but it helps the next person decide whether the tag fits.

## Changing tags later

There is no command to tag a record that exists, or to rename or remove a
tag. Edit the `tags` list in the front matter of the record, or the
`tags.yaml` file, by hand. `adrlog check` reports a record that uses a tag that
is not in the list.
