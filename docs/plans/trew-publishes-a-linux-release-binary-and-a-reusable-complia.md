# trew publishes a Linux release binary and a reusable compliance workflow that checks the language-version pin

The Board change of the same name holds a copy of this text.

## Problem

The compliance page needs one row now: Language version across the crumbkit repositories, by concern group and by standard. Each repository will report its language-version rule from CI on a push to main. Today a repository can get trew only by compiling it, so a Swift, Go or TypeScript repository would install Rust on every push. Nothing checks the language-version pins, and trew's own standards.toml compares against crumbkit/rust-standards, not the shared set crumbkit/standards. This is step 1 of the approved rollout.

## Outcome

- `.github/workflows/release.yml` runs when a `v*` tag is pushed. It checks advisories with cargo-deny (BASE-29), builds `trew` with `cargo auditable build --locked --release` (BASE-30), refuses a tag that differs from the binary's version, and attaches `trew-x86_64-unknown-linux-gnu` and `trew-x86_64-unknown-linux-gnu.sha256` to a GitHub release. There is no other target and no Homebrew formula.
- `.github/workflows/compliance.yml` is a reusable workflow (`workflow_call`) on ubuntu-latest. It pins one trew release in `TREW_VERSION`, downloads its binary and checks the SHA-256, takes `scripts/language-version.sh` from trew at the same tag, runs it with the rules the caller names in the `language-version` input, each as `<rule>` for a pin at the repository's root or `<rule>=<folder>` for a pin in a folder inside it (such as `typescript-standards/BASE-35=ui`), runs `trew validate`, runs `trew report` with the script's results and every .json results file in any folder of the artifact the caller names in `results-artifact`, and uploads `compliance.json` as the artifact `compliance`.
- `scripts/language-version.sh <rule>...` prints a `trew/results/v1` document. It knows five rules and checks only that each pin is exact: `rust-standards/BASE-58` and `language-version/rust-version` (rust-toolchain.toml's `channel` is `X.Y.Z`), `typescript-standards/BASE-35` (`.node-version` is `X.Y.Z`, with an optional `v`), `swift-standards/BASE-44` (`.xcode-version` is `X.Y` or `X.Y.Z`, and Package.swift's first line names a swift-tools-version), and `language-version/go-version` (go.mod has `toolchain goX.Y.Z`, or, when it has no toolchain line, `go X.Y.Z`). A missing file or an inexact pin is `fail` with a fixed message. It refuses an unknown rule, a repeated rule or no rule with exit 2 and nothing on standard output. Whether a pin is the newest release stays outside trew, with the toolchain rules that already check every app.
- trew's standards.toml sets `set = "crumbkit/standards"`.
- compliance.yml's header comment says how a repository calls it, with an example job; DOCS.md links the workflow (README is at its 650-word limit), and CHANGELOG lists both under a 0.1.0 heading. rust-standards.toml's `lanes` decision lists the release lane. docs/plans/ holds a copy of this plan.
- The v0.1.0 tag is pushed through `board github` after this pull request lands, outside this change's build.

## Out of scope

trew's own ci.yml keeps its current compliance job, and trew binds no language-version rule yet, because the reusable workflow needs the v0.1.0 release to exist; trew's own adoption is a later change of the rollout. Other repositories, other targets, a Homebrew formula, pinning the SHA-256 in the workflow, and checking that a pin is the newest release are out of scope. scripts/refresh-standards is not touched (PR 9 changes it).

## UX

None. The workflow and script are used by CI.

## Data

None. Nothing new is stored; the artifact `compliance` already exists.

## Failure paths

- A tag whose version differs from Cargo.toml's: release.yml fails before creating a release.
- A checksum mismatch or a missing release: the compliance job fails before running trew.
- An unknown rule name in `language-version`: the script exits 2 and the job fails, which is a fault in the caller's commit.
- `trew report` exits 0 whatever the rules' states, so a failing pin never reds main.

## Consumers

compliance-site, deadband, crumbkit-ui, board-app, crumbkit-go and board call compliance.yml in later steps. compliance-site reads the `compliance` artifact through its `github-artifact` source.

## Lifecycle

None. No state machine or stored state changes.

## Order with other changes

PR 9 adds a test module line to crates/trew-cli/tests/cli.rs beside the one this change adds. Whichever lands second rebases.

## Test plan

- `crates/trew-cli/tests/cli/language_version.rs`: for each rule, an exact pin passes and its twin (a range, a channel name, a missing file) fails; refusals of an unknown, repeated or missing rule each have an admitted twin; the script's output meets schemas/trew-results-v1.schema.json, and `trew report` reads it for a repository that declares the rules.
- actionlint and zizmor pass on release.yml and compliance.yml.
- The full suite passes with `cargo nextest run --workspace --all-features`.

## What the tests prove

The script judges each of the five pins as the rules say, refuses bad arguments with exit 2, and writes results that trew accepts. A rule reads its pin in the folder its argument names, or at the root when it names none. compliance.yml's report step passes every .json results file in any folder of the artifact to `trew report`. The workflows parse and pass the lint and security checks.

## What the tests do not prove

That release.yml publishes a working release and that compliance.yml downloads it: neither can run until v0.1.0 is tagged. The first caller's run on main proves both.
