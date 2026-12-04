# trew

trew checks a repository against the standards it declares in
`standards.toml` and writes a compliance report. The report is the
`rules/report/v3` document that
[compliance-site](https://github.com/crumbkit/compliance-site) builds its
page from, so a team can see every repository's standing on one page.

## Install

```sh
cargo install --locked --git https://github.com/crumbkit/trew trew-cli
```

trew runs on Linux and macOS.

## Use

Write `standards.toml` at the repository's root:

```toml
schema = "trew/standards/v1"
repository = "acme/widgets"        # the repository's name on the compliance page
set = "acme/standards"             # the standards set the page compares against

[[adopt]]                          # rules from an adoption map
file = "rust-standards.toml"

[[rule]]
id = "readme"
text = "The README says how to run the tests."
check = "test -f README.md"        # a shell command, "review", or { kind = "<custom>", ... }

[[rule]]
id = "threat-model"
text = "The threat model is reviewed."
check = "review"
reviewed = { by = "a.person", on = 2026-11-30 }
```

Then run it:

```sh
trew validate                      # read the declarations, running nothing
trew list                          # each rule and what its checks run
trew check                         # run every check, failing rows first
trew check --out compliance.json   # also write the report
```

`trew check` prints one row per rule. A failing row shows the last 20
lines of its command's output, and a stale review shows the lines to add
to standards.toml. Every command takes `--json`.

| Exit | Meaning |
| --- | --- |
| 0 | No check failed. Stale or missing reviews only warn. |
| 1 | A check failed, or an import was refused. |
| 2 | standards.toml or a file it adopts cannot be read, so nothing ran. |

Each command runs with `sh -c` from the repository's root, with a
10-minute timeout unless the rule sets `timeout_s`. A command that times
out, prints more than 1 MiB or cannot start reads as not run, with a
code such as `trew::checks::timeout`.

[docs/standards-toml.md](docs/standards-toml.md) describes every key of
standards.toml, and
[crates/trew-cli/docs/commands.md](crates/trew-cli/docs/commands.md)
lists every command and flag.

## In CI

Run `trew check --out compliance.json` in a CI job and upload the file as
a build artifact. compliance-site's config names the workflow, the artifact
and the branch it fetches the report from. The report's `repository` and
`set` must equal the repository's name and the `imposed.from` of that
config.

trew runs every command that standards.toml and its adopted files name,
with trew's whole environment, CI secrets included. Run it only where you
would run the repository's own build: never in a `pull_request_target`
workflow, or anywhere else that checks out a contributor's branch with the
base repository's secrets.

`--rule` with `--out` writes a report that holds only that rule, so
compliance-site would show every other rule as absent. Upload only a report
of a full run.

## Your own binary

The `trew` library holds four extension points: `Format` reads another
declaration file, `RuleSource` supplies rules from another tool, `CheckKind`
adds a kind of check, and `ReportWriter` writes another output. A team's
binary registers its own beside the built-ins:

```rust,ignore
fn main() -> std::process::ExitCode {
    let registry = trew::Registry::builtin().check(MyCheck);
    trew::cli::run(registry)
}
```

[docs/architecture.md](docs/architecture.md) describes the modules.

## Licence

trew is licensed under either of the [Apache License 2.0](LICENSE-APACHE)
or the [MIT licence](LICENSE-MIT), at your option.
