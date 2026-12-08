# Commands of `trew`

This reference is generated from the help of `trew`. Edit the help in the tool's code, and not this file.

## `trew`

Lint a repository's standards.toml and turn its scripts' results into a compliance report

### Commands

- [`trew validate`](#trew-validate): Lint standards.toml and the files it adopts, running nothing
- [`trew list`](#trew-list): List each declared rule and how it is checked
- [`trew report`](#trew-report): Turn results files into one row per rule, failing rows first, and write the compliance report
- [`trew commands`](#trew-commands): Explore trew's commands
- [`trew schemas`](#trew-schemas): Explore the JSON documents that trew prints

### Arguments

- `--json`: Print the result as a JSON document. The default prints text. Works after every subcommand.
- `--fields <FIELD>`: Print only these comma-separated fields, in this order. The default prints the compact columns. Takes more than one value. Works after every subcommand.
- `--long`: Add the long columns after the compact ones. The default prints only the compact columns. Works after every subcommand.
- `--full`: With --json, print every field of every row. The default prints only the fields of the columns. Works after every subcommand.
- `--no-input`: Fail instead of asking a question. Works after every subcommand.

## `trew validate`

Lint standards.toml and the files it adopts, running nothing

### Examples

Lint standards.toml and the files it adopts.

```sh
trew validate
```

Effects: read-only, closed-world.

## `trew list`

List each declared rule and how it is checked

### Arguments

- `--limit <N>`: Print at most this many rows. Default: `100`.
- `--all`: Print every row

### Examples

List each rule and how it is checked.

```sh
trew list
```

### Columns

- `rule`: The rule's full name, such as `local/readme`, or `<group>/*` for the rules a results file supplies.
- `check`: How the rule is checked, as standards.toml says.

### Columns that `--long` adds

- `text`: What the rule requires.

Effects: read-only, closed-world.

## `trew report`

Turn results files into one row per rule, failing rows first, and write the compliance report

### Arguments

- `--results <FILE>`: A trew/results/v1 file that a script wrote. Repeat --results, or separate the files with commas, to read several. Takes more than one value.
- `--out <FILE>`: Also write the rules/report/v3 document to this file, replacing it only once the whole report is ready
- `--gate`: Exit with 1 when a rule is failing or not\_readable, after printing the rows and writing --out. A stale rule does not change the exit code

### Examples

Print one row per rule from a script's results, failing rows first.

```sh
trew report --results results.json
```

Also write the rules/report/v3 document that compliance-site builds its page from.

```sh
trew report --results results.json --out compliance.json
```

Exit with 1 when a rule is failing or not\_readable, as a pull request check does.

```sh
trew report --results results.json --gate
```

### Columns

- `state`: `failing`, `not_readable`, `stale` or `current`. With --gate, a `failing` or `not_readable` row makes the command exit with 1. Without it, no state changes the exit code.
- `rule`: The rule's full name, such as `local/readme`.
- `detail`: Why the row is not current, that its review ends soon or is dated after today, or the words that the first file of its word limit holds, in one line of at most 200 characters.

### Columns that `--long` adds

- `check`: How the rule is checked, as standards.toml says.

Effects: additive, idempotent, closed-world.

Children: one indented line under each row for each of its lines.

## `trew commands`

Explore trew's commands

### Commands

- [`trew commands list`](#trew-commands-list): List a branch of trew's commands with their arguments, examples and columns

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

## `trew schemas`

Explore the JSON documents that trew prints

### Commands

- [`trew schemas list`](#trew-schemas-list): List the JSON documents that trew prints, with a description of each
- [`trew schemas show`](#trew-schemas-show): Print the JSON Schema of each document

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

## `trew schemas show`

Print the JSON Schema of each document

### Arguments

- `<ID>`: The ids of the documents that `schemas list` lists, separated by spaces. Required. Takes more than one value.

### Examples

Print the JSON Schema of the rows that trew report prints.

```sh
trew schemas show trew/report/v1
```

### Columns

- `id`: The document's id, such as `shelf/books-list/v1`.
- `schema`: The document's 2020-12 JSON Schema.

Effects: read-only, closed-world.
