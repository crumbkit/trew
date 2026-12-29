# trew's docs

- [README.md](README.md): what trew does, how to install and run it, its
  limits and its exit codes.
- [docs/guide/index.md](docs/guide/index.md): how a team writes its
  standards.toml, a script that writes results, and the `[[job]]` entries
  whose CI jobs' results trew turns into results, from an empty
  repository to a report.
- [docs/layout.md](docs/layout.md): where trew keeps its plans, ADRs and
  docs, and when a doc becomes a folder.
- [docs/plans/](docs/plans/): one plan for each change.
- [docs/adr/README.md](docs/adr/README.md): the architecture decision
  records.
- [docs/standards-toml.md](docs/standards-toml.md): every key of
  standards.toml v3, the adoption maps trew reads, the version of each
  standard that the report names, the index each repository commits for a
  standard, the concern groups an adopted rule
  joins, the version pins and word limits trew judges, the opt-outs and
  rules that do not apply, the suites, the CI jobs whose results judge
  rules and cases, the results file, and the secret records and checks.
- [docs/architecture.md](docs/architecture.md): the library's modules, the
  command line, and the data that crosses each boundary.
- [schemas/README.md](schemas/README.md): the JSON Schemas of
  standards.toml, the index, the results file, the secret records and the
  report.
- [crates/trew-cli/docs/commands.md](crates/trew-cli/docs/commands.md): every
  command and flag, generated from the binary by the convention tests.
- [.github/workflows/compliance.yml](.github/workflows/compliance.yml):
  the reusable workflow a repository calls to publish its report from the
  release binary, or to check a pull request, with its inputs and example
  jobs in its header.
- [CHANGELOG.md](CHANGELOG.md): the changes in each release.

## Exporting CI jobs for `trew ci cost` and `trew ci minutes`

`trew ci cost --jobs jobs.jsonl` reads one GitHub Actions job object per
line. trew makes no network call, so export the jobs with `gh` first. This
recipe exports the jobs of every run created since `SINCE`, a date such as
30 days ago, in the repository `OWNER/REPO`:

```sh
gh api --paginate 'repos/OWNER/REPO/actions/runs?created=>=SINCE&per_page=100' \
  --jq '.workflow_runs[].id' |
while read -r run; do
  gh api --paginate "repos/OWNER/REPO/actions/runs/$run/jobs?filter=all&per_page=100" \
    --jq '.jobs[] | {name, head_sha, head_branch, run_id, run_attempt, conclusion, started_at, completed_at}'
done > jobs.jsonl
```

- Each run costs one API call, and GitHub lists at most 1,000 runs for a
  `created` filter without saying so, so a busy repository takes a later
  `SINCE`.
- `filter=all` keeps every attempt of a job. Without it GitHub returns only
  the last attempt, and a rerun that passed would not show as flaky.
- The `--jq` keeps only the fields trew reads. A full job object is about
  2.8 KB, and trew reads at most 64 MiB.
- `runner_hours` is each job's wall time, before GitHub's rounding and
  runner multipliers. A renamed job counts as two checks.
- A failure is flaky when a later attempt of the same run passed. A commit
  that failed in one run and passed in another counts as failed, but as
  neither flaky nor a catch.
- A pull request from a fork's branch named like the main branch counts
  as main.
- Pass `--exclude <CHECK>` for a final job that only repeats the other
  jobs' results; otherwise no check can be the only one failing.

`trew ci minutes --jobs jobs.jsonl --check test` reads the same export and
adds up, for each pull request commit, the minutes of the first attempts of
the named checks; later attempts go in `rerun_minutes`. A commit counts
toward the median only when the first attempt of every named check passed.
The median covers the newest 20 counted commits, and `--json` holds it under
`summary`. Add `event=pull_request&` to the runs query to export pull
request runs alone.
