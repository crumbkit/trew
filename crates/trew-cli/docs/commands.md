# Commands of `trew`

This reference is generated from the help of `trew`. Edit the help in the tool's code, and not this file.

## `trew`

Lint a repository's standards.toml and turn its scripts' results into a compliance report

### Commands

- [`trew validate`](#trew-validate): Lint standards.toml and the files it adopts, running nothing
- [`trew list`](#trew-list): List each declared rule and how it is checked
- [`trew report`](#trew-report): Turn results files into one row per rule, failing rows first, and write the compliance report
- [`trew results`](#trew-results): Write results files
- [`trew ci`](#trew-ci): Measure CI checks
- [`trew commands`](#trew-commands): Explore trew's commands
- [`trew schemas`](#trew-schemas): Explore the JSON documents that trew prints
- [`trew self`](#trew-self): Review trew's own use, from its usage log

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

- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `100`.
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
- `--out <FILE>`: Also write the trew/compliance-report/v1 document to this file, replacing it only once the whole report is ready
- `--gate`: Exit with 1 when a rule is failing or not\_readable.

  trew exits after printing the rows and writing --out. A stale rule does not change the exit code.
- `--all`: Print every row
- `--limit <N>`: Print at most this many rows; without it, text prints at most 17. Default: `1000`.

### Examples

Print the rules that need attention in a script's results, failing rows first.

```sh
trew report --results results.json
```

Also write the trew/compliance-report/v1 document that compliance-site builds its page from.

```sh
trew report --results results.json --out compliance.json
```

Exit with 1 when a rule is failing or not\_readable, as a pull request check does.

```sh
trew report --results results.json --gate
```

### Columns

- `state`: The rule's state. With --gate, a `failing` or `not_readable` row exits with 1.
- `rule`: The rule's full name, such as `local/readme`.
- `detail`: Why the row is not current, that its review ends soon or is dated after today, or the words that the first file of its word limit holds, in one line of at most 200 characters.

### Columns that `--long` adds

- `check`: How the rule is checked, as standards.toml says.

Effects: additive, idempotent, closed-world.

Children: one indented line under each row for each of its lines.

## `trew results`

Write results files

### Commands

- [`trew results from-jobs`](#trew-results-from-jobs): Print the trew/results/v1 document of the rules and cases that standards.toml's \[\[job\]\] entries judge, from GitHub's needs

## `trew results from-jobs`

Print the trew/results/v1 document of the rules and cases that standards.toml's \[\[job\]\] entries judge, from GitHub's needs

### Arguments

- `--needs <FILE>`: The toJSON(needs) document of the GitHub Actions job that runs trew, which gives each job's result, or `-` to read it from standard input. Required.

### Examples

Print the results file of each rule and case that the jobs in needs.json judge.

```sh
trew results from-jobs --needs needs.json
```

Effects: read-only, closed-world.

## `trew ci`

Measure CI checks

### Commands

- [`trew ci cost`](#trew-ci-cost): Print each CI check's runner hours and how often it was the only failing check and a later commit passed it
- [`trew ci minutes`](#trew-ci-minutes): Print each pull request commit's test minutes and their median

## `trew ci cost`

Print each CI check's runner hours and how often it was the only failing check and a later commit passed it

### Arguments

- `--jobs <FILE>`: A file of GitHub Actions job records, one JSON object per line, or `-` to read standard input. This gh recipe exports the jobs of the runs created since SINCE, a date such as 30 days ago:

  gh api --paginate 'repos/OWNER/REPO/actions/runs?created=\>=SINCE\&per\_page=100' --jq '.workflow\_runs\[\].id' | while read -r run; do gh api --paginate "repos/OWNER/REPO/actions/runs/$run/jobs?filter=all\&per\_page=100" --jq '.jobs\[\] | {name, head\_sha, head\_branch, run\_id, run\_attempt, conclusion, started\_at, completed\_at}'; done \> jobs.jsonl

  Each run costs one API call, and GitHub lists at most 1,000 runs for a created filter, so a busy repository takes a later SINCE. filter=all keeps every attempt, so a rerun that passed shows as flaky, and the --jq keeps only the fields trew reads. Required.
- `--exclude <CHECK>`: A check to leave out, such as a final gate job that only repeats the other jobs' results. Repeat it to leave out several. Takes more than one value.
- `--main <BRANCH>`: The main branch, whose commits are no pull request's. Default: `main`.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `20`.
- `--all`: Print every row

### Examples

Print the 20 checks that caught the fewest failures for their runner time.

```sh
trew ci cost --jobs jobs.jsonl
```

Leave out a final gate job that repeats the other jobs' results, and print every check.

```sh
trew ci cost --jobs jobs.jsonl --exclude gate --all
```

### Columns

- `check`: The job's name, with a numbered part such as ` (1/3)` taken off.
- `commits`: The pull request commits it passed or failed on.
- `failed`: The pull request commits it failed on, flaky ones included.
- `sole_catches`: The commits where it was the only failing check and a later commit of the same branch passed it.
- `flaky`: The commits where it failed and a later attempt of the same run passed it. These never count as catches.
- `runner_hours`: The sum of each job's run time, branch and main runs together, before GitHub's rounding and runner multipliers.
- `per_100_hours`: Sole catches per 100 runner hours; null when it used no runner time.

### Columns that `--long` adds

- `main_runs`: The main branch commits it ran on.
- `first_seen`: When its first job started.
- `last_seen`: When its last job started.

Effects: read-only, closed-world.

## `trew ci minutes`

Print each pull request commit's test minutes and their median

### Arguments

- `--jobs <FILE>`: A file of GitHub Actions job records, one JSON object per line, or `-` to read standard input. This gh recipe exports the jobs of the runs created since SINCE, a date such as 30 days ago:

  gh api --paginate 'repos/OWNER/REPO/actions/runs?created=\>=SINCE\&per\_page=100' --jq '.workflow\_runs\[\].id' | while read -r run; do gh api --paginate "repos/OWNER/REPO/actions/runs/$run/jobs?filter=all\&per\_page=100" --jq '.jobs\[\] | {name, head\_sha, head\_branch, run\_id, run\_attempt, conclusion, started\_at, completed\_at}'; done \> jobs.jsonl

  Each run costs one API call, and GitHub lists at most 1,000 runs for a created filter, so a busy repository takes a later SINCE. filter=all keeps every attempt, so a rerun that passed shows as flaky, and the --jq keeps only the fields trew reads. Required.
- `--check <CHECK>`: A check whose minutes count, such as `test`; its numbered parts, such as `test (1/3)`, count as one. Repeat it to count several. Required. Takes more than one value.
- `--main <BRANCH>`: The main branch, whose commits are no pull request's. Default: `main`.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `20`.
- `--all`: Print every row

### Examples

Print the test minutes of the 20 newest pull request commits and their median.

```sh
trew ci minutes --jobs jobs.jsonl --check test
```

Count two checks, and print every commit.

```sh
trew ci minutes --jobs jobs.jsonl --check test --check lint --all
```

### Columns

- `commit`: The commit.
- `branch`: The branch it ran on.
- `minutes`: The runner minutes of the named checks' first attempts, before GitHub's rounding and runner multipliers.
- `rerun_minutes`: The runner minutes of the named checks' later attempts.
- `counted`: Whether the first attempt of every named check passed, so the commit counts toward the median.

### Columns that `--long` adds

- `started`: When its first test job started; null when no job gives a start.

Effects: read-only, closed-world.

## `trew commands`

Explore trew's commands

### Commands

- [`trew commands list`](#trew-commands-list): List a branch of trew's commands with their arguments, examples and columns

## `trew commands list`

List a branch of trew's commands with their arguments, examples and columns

### Arguments

- `<PATH>`: The names of the commands below the root that lead to the branch, such as `books list`. Takes more than one value.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `25`.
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

- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `25`.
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

Text: one line per row, `<ID>`; --fields and --long print a table.

## `trew schemas show`

Print the JSON Schema of each document

### Arguments

- `<ID>`: The ids of the documents that `schemas list` lists, separated by spaces. Required. Takes more than one value.

### Examples

Print the JSON Schema of the rows that trew list prints.

```sh
trew schemas show trew/list/v1
```

### Columns

- `id`: The document's id, such as `shelf/books-list/v1`.
- `schema`: The document's 2020-12 JSON Schema.

Effects: read-only, closed-world.

## `trew self`

Review trew's own use, from its usage log

### Commands

- [`trew self usage`](#trew-self-usage): Report the patterns in trew's usage log where callers waste effort
- [`trew self figures`](#trew-self-figures): Work with the figures of each command in trew's usage log
- [`trew self runs`](#trew-self-runs): Work with each run in trew's usage log

## `trew self usage`

Report the patterns in trew's usage log where callers waste effort

### Arguments

- `--since <DURATION>`: How far back to read the usage log, such as 12h, 7d or 2w. Default: `7d`.
- `--log <FILE>`: Read this usage log instead of the tool's own
- `--exclude-program <NAME>`: Leave out the runs that a program with this name marked, such as a test runner. Takes more than one value.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `25`.
- `--all`: Print every row

### Examples

Report the findings of the last 7 days.

```sh
trew self usage
```

Report the findings of the last day.

```sh
trew self usage --since 1d
```

### Columns

- `finding`: What the pattern is.
- `runs`: The runs that show the pattern.
- `command`: The command path below the tool's name, such as `books show`, or the tool's name for its root command.
- `suggestion`: What the pattern suggests, or the figure that raised it.

Effects: read-only, closed-world.

## `trew self figures`

Work with the figures of each command in trew's usage log

### Commands

- [`trew self figures list`](#trew-self-figures-list): List the figures of each command in trew's usage log

## `trew self figures list`

List the figures of each command in trew's usage log

### Arguments

- `--since <DURATION>`: How far back to read the usage log, such as 12h, 7d or 2w. Default: `7d`.
- `--log <FILE>`: Read this usage log instead of the tool's own
- `--exclude-program <NAME>`: Leave out the runs that a program with this name marked, such as a test runner. Takes more than one value.
- `--context <LABEL>`: Keep only the runs that reported this context, such as project. Takes more than one value.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `25`.
- `--all`: Print every row

### Examples

Print the figures of each command over the last 7 days.

```sh
trew self figures list
```

### Columns

- `command`: The command path below the tool's name, such as `books show`, or the tool's name for its root command.
- `runs`: The runs that did not print a help page.
- `help_pages`: The runs that printed the command's help page.
- `help_before`: The help pages that each run's session read since its last run that printed no help page, summed over the runs.
- `failed`: The runs that failed.
- `p50_out_bytes`: The median of the bytes that the runs wrote to standard output, by the nearest-rank method, or null when no run printed a result.
- `p95_out_bytes`: The 95th percentile of the bytes that the runs wrote to standard output, or null when no run printed a result.

### Columns that `--long` adds

- `refused`: The runs whose command line was refused.
- `p50_ms`: The median of the runs' wall time in milliseconds, by the nearest-rank method, or null when every run printed help.
- `p95_ms`: The 95th percentile of the runs' wall time in milliseconds, or null when every run printed help.
- `cut_short`: The runs whose output a listing or stream cut short, because it showed fewer rows than its total or the output budget stopped it.
- `typed_full`: The runs that typed `--full`.
- `typed_all`: The runs that typed `--all`.
- `typed_long`: The runs that typed `--long`.

Effects: read-only, closed-world.

## `trew self runs`

Work with each run in trew's usage log

### Commands

- [`trew self runs list`](#trew-self-runs-list): List each run in trew's usage log, grouped by session
- [`trew self runs export`](#trew-self-runs-export): Print the records of trew's usage log after a run, oldest first

## `trew self runs list`

List each run in trew's usage log, grouped by session

### Arguments

- `--since <DURATION>`: How far back to read the usage log, such as 12h, 7d or 2w. Default: `7d`.
- `--log <FILE>`: Read this usage log instead of the tool's own
- `--exclude-program <NAME>`: Leave out the runs that a program with this name marked, such as a test runner. Takes more than one value.
- `--context <LABEL>`: Keep only the runs that reported this context, such as project. Takes more than one value.
- `--limit <N>`: Print at most this many rows; without it, text prints at most 20. Default: `25`.
- `--all`: Print every row

### Examples

Print each run of the last 7 days, grouped by session.

```sh
trew self runs list
```

### Columns

- `session`: The run's session, numbered from 1 in the order of each session's first run in the listing's window.
- `step`: The run's place in its session, from 1.
- `command`: The command path below the tool's name, such as `books show`, or the tool's name for its root command.
- `exit`: The run's exit code, or null when the run ended before it exited.
- `code`: The code of the run's failure or refusal, such as `shelf::books::not_found`, or null when the run recorded none.
- `ms`: The run's wall time in milliseconds.
- `out_bytes`: The bytes that the run wrote to standard output, or null when the run did not reach `finish`.

### Columns that `--long` adds

- `at`: When the run ended, in RFC 3339 to the second in UTC, such as `2026-10-11T11:56:40Z`.
- `caller`: The coding agent's id, such as claude-code, person or unknown.
- `flags`: The names of the flags that the caller typed, never their values.
- `help`: Whether the run printed a help page.
- `truncated`: Whether a listing or stream cut the run's output short.
- `trace`: The id of the W3C trace that the run belongs to, as 32 lowercase hex digits.
- `run`: The run's own span id, as 16 lowercase hex digits, which its child runs name as their parent.
- `parent`: The span id of the run's caller, as 16 lowercase hex digits, or null when the run started a new trace.
- `lock_ms`: The milliseconds that the run spent waiting to take locks, or 0 when the tool reported none.
- `context`: The label of the place where the run took place, or null when the tool reported none.

Effects: read-only, closed-world.

## `trew self runs export`

Print the records of trew's usage log after a run, oldest first

### Arguments

- `--after <RUN>`: Print only the records after the run with this span id, the `run` of the last record an earlier export printed
- `--log <FILE>`: Read this usage log instead of the tool's own

### Examples

Print every line of the usage log as JSON.

```sh
trew self runs export --json
```

### Columns

- `gap`: Whether records may be missing before this one, because the run that `--after` named is no longer in the log, so the export printed every record the log holds. Only the first line of an export can be true.
- `record`: The record with every field and value that the usage log stores, including the run's span id under `run`, which `--after` takes, and the keyed hashes of the run's session and command line.

Effects: read-only, closed-world.

Output: one row per line as each arrives, and --json prints one JSON document per line.

Text: one line per row, `<RUN>  <COMMAND>  <EXIT>  [after a gap]`; --fields prints a table.
