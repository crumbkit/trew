# trew

Declarative, pull-based standards scanner across repositories.

Write **one** central `standards.toml` declaring the verifiable facts you care
about—Rust lints, toolchain pins, subjective library standards (`jiff` over
`chrono`, no `anyhow`), safety bans in `clippy.toml`, file/glob limits—and run
`trew` directly against your repositories. Target repositories need **zero**
compliance files, adoption maps, committed indexes, or cron CI jobs.

## Commands

```sh
# Scan a fleet of repositories into a repos x facts matrix (working trees or a git ref)
trew matrix --standards examples/crumbverse-standards.toml --git-ref origin/main repo-a repo-b

# Render the same matrix as a single self-contained HTML page (zero external assets)
trew matrix --standards examples/crumbverse-standards.toml --git-ref origin/main --html repo-a repo-b > matrix.html

# Gate one repository in CI (exits 1 if any applicable unwaived fact fails)
trew check --standards path/to/standards.toml .

# Inspect every observed value for one repository
trew facts --standards path/to/standards.toml .
```

All commands support `--json` and `--git-ref <ref>`, and `trew matrix` also supports `--html`.

## Supported Fact Checks

- `toml_key` — assert key existence, equality, allowed set, exact `X.Y.Z` pin, min semver, or array membership in any TOML file.
- `json_key` — assert key existence, equality, or allowed set in any JSON file.
- `cargo_lock` — assert forbidden/required crates, minimum versions, or duplicate limits directly from `Cargo.lock`.
- `baseline_toml` — assert a TOML table (such as `[workspace.lints.clippy]`) contains every key/value from a shared baseline.
- `file` — assert presence, absence, word/line limits, or required/forbidden substrings.
- `glob_count` — cap the number of files matching a glob pattern (`*`, `**`).
- `cmd` — escape hatch to run any command in a working-tree repo (exit 0 passes).

## Waivers

Passing repositories need no configuration. Only when a repository genuinely
defers a failing fact, add a `[[waiver]]` in the central `standards.toml`
(`repo`, `fact`, `reason`) or in an optional `.trew-waivers.toml` at the
repository root (`fact`, `reason`).

## Example

See [examples/crumbverse-standards.toml](examples/crumbverse-standards.toml) for
a complete cross-repo standards file.

## Licence

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
