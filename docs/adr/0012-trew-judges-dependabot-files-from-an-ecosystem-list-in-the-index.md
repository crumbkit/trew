# 12. trew judges Dependabot files from an ecosystem list in the index

Status: accepted.

## Decision

A standard declares Dependabot checks and the list of package ecosystems
in `profiles/dependabot.toml`. `scripts/write-index` copies both into the
index, which becomes `trew/index/v4`. `trew report` reads
`.github/dependabot.yml` and the files git tracks, and judges three kinds
of check: every implied ecosystem and folder has an entry, every entry has
the declared schedule, cooldown and one version group, and every entry of
an ecosystem with security updates has a security group.

An `[[exception]]` of the adoption map with `paths` and no `max_words`
leaves those paths out of the ecosystem check. trew reads the file with
serde-saphyr, which the eval trew-dependabot-yaml-crate chose.

## Why

Each repository wrote its Dependabot file by hand, and an ecosystem added
later, such as a Dockerfile, went without updates and nobody noticed.

The list of ecosystems changes when GitHub adds one. Keeping it in the
standard's data means a standards change updates every adopter, and trew
names no ecosystem, as ADR 7 asks.

A fixture can hold a manifest that nothing builds. An exception that names
its paths and says why is how adoption maps already record a departure
(ADR 10).

serde-saphyr refused a tab indent, a repeated key and an alias bomb, and
it is pure Rust. yaml-rust2 kept expanding the alias bomb; serde_norway
and serde_yaml_ng depend on unmaintained C translations.

## What it rules out

- Reading a repository's settings or a pull request's merge: a standard
  checks those by review.
- Detecting Kubernetes manifests, which GitHub's docker ecosystem reads.
- Glob syntax in `directories` other than `*` and `**`.
- A pattern in `files` with a folder that does not start at the root.
