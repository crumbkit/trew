# Commands of `trew`

This reference is generated from the help of `trew`. Edit the help in the tool's code, and not this file.

## `trew`

Check a repository against the standards it declares in standards.toml

### Commands

- [`trew check`](#trew-check): Run every rule's checks and print one row per rule, failing rows first
- [`trew list`](#trew-list): List each rule and what its checks run, running nothing
- [`trew validate`](#trew-validate): Read standards.toml and the files it adopts, running nothing
- [`trew commands`](#trew-commands): Explore trew's commands
- [`trew schemas`](#trew-schemas): Explore the JSON documents that trew prints

### Arguments

- `--json`: Print the result as a JSON document. The default prints text. Works after every subcommand.
- `--fields <FIELD>`: Print only these comma-separated fields, in this order. The default prints the compact columns. Takes more than one value. Works after every subcommand.
- `--long`: Add the long columns after the compact ones. The default prints only the compact columns. Works after every subcommand.
- `--full`: With --json, print every field of every row. The default prints only the fields of the columns. Works after every subcommand.
- `--no-input`: Fail instead of asking a question. Works after every subcommand.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew check`

Run every rule's checks and print one row per rule, failing rows first

### Arguments

- `--out <FILE>`: Also write the report to this file, replacing it only once the run is done. With --rule, the report holds only that rule
- `--format <NAME>`: The writer of the report that --out writes. Default: `rules/report/v3`.
- `--rule <NAME>`: Run only this rule, such as local/readme

### Examples

Run every rule's checks and print one row per rule.

```sh
trew check
```

Also write the rules/report/v3 document that compliance-site builds its page from.

```sh
trew check --out compliance.json
```

Run one rule.

```sh
trew check --rule local/readme
```

### Columns

- `state`: `failing`, `not_readable`, `stale` or `current`.
- `rule`: The rule's full name, such as `local/readme`, or the name of an import that supplied no rules.
- `detail`: Why the row is not current, in one line.

### Columns that `--long` adds

- `check`: What the rule's checks run.

Effects: additive, idempotent, open-world.

Children: one indented line under each row for each of its lines.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew list`

List each rule and what its checks run, running nothing

### Arguments

- `--limit <N>`: Print at most this many rows. Default: `100`.
- `--all`: Print every row

### Examples

List each rule and what its checks run.

```sh
trew list
```

### Columns

- `rule`: The rule's full name, such as `local/readme`, or `<name>/*` for an import's rules.
- `check`: What the rule's checks run, or the import's kind.

### Columns that `--long` adds

- `text`: What the rule requires.

Effects: read-only, closed-world.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew validate`

Read standards.toml and the files it adopts, running nothing

### Examples

Read standards.toml and the files it adopts.

```sh
trew validate
```

Effects: read-only, closed-world.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew commands`

Explore trew's commands

### Commands

- [`trew commands list`](#trew-commands-list): List a branch of trew's commands with their arguments, examples and columns

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew commands list`

List a branch of trew's commands with their arguments, examples and columns

### Arguments

- `<PATH>`: The names of the commands below the root that lead to the branch, such as `books list`. Takes more than one value.
- `--limit <N>`: Print at most this many rows. Default: `25`.
- `--all`: Print every row

### Examples

List every command.

```sh
trew commands list
```

### Columns

- `path`: The command line that runs the command, such as `shelf books list`.
- `about`: The command's one-line description, or its full description when it has no one-line description.

Effects: read-only, closed-world.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew schemas`

Explore the JSON documents that trew prints

### Commands

- [`trew schemas list`](#trew-schemas-list): List the JSON documents that trew prints, with a description of each
- [`trew schemas show`](#trew-schemas-show): Print the JSON Schema of each document

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew schemas list`

List the JSON documents that trew prints, with a description of each

### Arguments

- `--limit <N>`: Print at most this many rows. Default: `25`.
- `--all`: Print every row

### Examples

List every document that trew prints.

```sh
trew schemas list
```

### Columns

- `id`: The document's id, such as `shelf/books-list/v1`, which `schemas show` takes.
- `kind`: output when a command prints the document with its schema id, unwrapped when a command prints it without the envelope that holds its schema id, and file when it is a file format that users write and no command prints.
- `form`: stream when a command prints the document as a stream, one document on each line as each row arrives, and document when a command prints it once or it is a file format.
- `description`: What the document holds, in one line.

### Columns that `--long` adds

- `commands`: The command lines that print the document. It is empty for the failure document, which every command prints when it fails with --json, and for a file format.

Effects: read-only, closed-world.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.

## `trew schemas show`

Print the JSON Schema of each document

### Arguments

- `<ID>`: The ids of the documents that `schemas list` lists, separated by spaces. Required. Takes more than one value.

### Examples

Print the JSON Schema of the rows that trew check prints.

```sh
trew schemas show trew/check/v1
```

### Columns

- `id`: The document's id, such as `shelf/books-list/v1`.
- `schema`: The document's 2020-12 JSON Schema.

Effects: read-only, closed-world.

### Exit codes

- `2`: standards.toml, or a file it adopts, cannot be read, so nothing ran.
