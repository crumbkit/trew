# Architecture

trew is a Cargo workspace of two crates. `crates/trew` is the library,
which reads declarations, runs checks and writes reports. `crates/trew-cli`
is the `trew` binary, whose `main` is one call:
`trew::cli::run(trew::Registry::builtin())`.

## The run

A run goes through four steps, each owned by one module:

1. `standards.rs` reads `standards.toml` and each file it adopts into
   `Declarations`: the repository's name, the standards set, the rules,
   the imports and the groups. Any problem stops the run with a
   `StandardsError`, whose code is `trew::standards::<reason>`.
2. `run.rs` takes the `Declarations`, a `Registry` and `RunOptions` (the
   root, the day, an optional rule and the default timeout). It runs each
   rule's checks through the registry's `CheckKind`s and each import
   through its `RuleSource`, and returns `Results`: each rule with its
   `Outcome`, each refused import, and the groups in order.
3. A `ReportWriter` turns the `Results`, with the `About` of the run (the
   repository, its git commit and the CI run), into bytes. `writers/v3.rs`
   writes `rules/report/v3`, and `writers/rows.rs` the rows `trew check`
   prints.
4. `files.rs` writes the bytes through crumbkit-durable, which replaces the
   earlier file in one rename, so a run killed before the rename leaves the
   earlier report.

## Extension points

Each extension point is a public trait, and a `Registry` holds every
implementation by name. `Registry::builtin()` holds trew's own, and the
builder methods `format`, `source`, `check` and `writer` add a team's.
`Registry::duplicates` lists two implementations with one name, and the
command line refuses to run with any.

| Trait | Picked by | Does | Built-ins |
| --- | --- | --- | --- |
| `Format` | an adopted file's `schema` | reads the file into rules | `rust-standards/adoption/v1`, `typescript-standards/adoption/v1` in `formats/adoption.rs` |
| `RuleSource` | an import's `kind` | runs at check time and returns rules with outcomes | `command` in `sources/import.rs` |
| `CheckKind` | a check's `kind` | validates a check's parameters, describes it for `trew list`, and runs it | `command` in `checks/command.rs`, `review` in `checks/review.rs` |
| `ReportWriter` | `trew check --format` | writes `Results` as bytes | `rules/report/v3`, `trew/rows/v1` |

An extension reports its own failure as an `ExtensionError`, a `Code` and
a message. A check that returns one reads as not run with that code, and
the other rules still run. `Outcome`, `Rule`, `Check` and the other public
types are `#[non_exhaustive]`, so trew can add a variant or a field in a
minor release.

## Boundaries

- **Declarations.** `standards/file.rs` parses standards.toml with serde,
  refusing unknown keys, and keeps each value's position so a refusal
  names its line. `standards/adopt.rs` reads only an adopted file whose
  path, with links resolved, stays under the repository's root.
  `standards/entries.rs` turns the parsed entries into
  `Rule`s and checks each check's parameters with its `CheckKind`.
- **Processes.** `process.rs` is the one module that starts a process. It
  runs a check or an import with `sh -c` and reads the commit with git,
  both through crumbkit-process: each child runs in its own process group
  with a deadline and a 1 MiB limit on each stream, and a timeout stops the
  whole group with SIGTERM, then SIGKILL two seconds later. `cli::run`
  installs crumbkit-process's signal forwarder, so a SIGINT, SIGTERM or
  SIGHUP to trew stops the running group before trew ends. Its doc
  comments state, for each operation, the program, the arguments, the
  environment, the streams and the deadline, and who ends the child.
- **Files.** `files.rs` is the one module that reads or writes a file.
- **Time and environment.** The library reads no clock and no
  environment variable. The command line in `cli.rs` reads the directory,
  the clock and the environment once and passes them down as an
  `Environment`. `CheckContext` carries the day and the root to each
  check.
- **The command line.** `cli.rs` and `cli/` sit behind the default `cli`
  feature and build trew's commands on crumbkit: `cli/commands.rs` runs
  each command and returns a crumbkit document, `cli/failure.rs` turns
  every error into a `CliError` with a code and a recovery, and
  `cli/codes.rs` declares the codes.

## The report

`rules/report/v3` is the document Board's rules plugin writes, and
compliance-site reads only part of it. `writers/v3.rs` fills that part:
the repository and its commit, `board.version` as `trew <version>`,
`board.rules_from` as the standards set, each rule with its `result`,
`code` and groups, each group with its fourteen counts, and `refused`.
It leaves suites and drift empty. Every rule has `checker: null`, which
puts it in the page's written section.
`crates/trew-cli/tests/compliance_site.rs` builds a page from the report
with the compliance-site release that CI pins.
