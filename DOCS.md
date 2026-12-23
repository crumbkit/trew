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
