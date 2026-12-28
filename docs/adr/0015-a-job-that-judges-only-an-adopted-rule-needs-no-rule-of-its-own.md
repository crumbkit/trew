# 15. A job that judges only an adopted rule needs no rule of its own

Status: accepted. It supersedes the part of
[ADR 4](0004-trews-own-rules-are-its-ci-lanes.md) that gives each job of
.github/workflows/ci.yml that runs on a push to main a rule named after it.

Date: 2026-12-28.

## Decision

A job of ci.yml whose result judges only rules of an adopted standard
gets a `[[job]]` in standards.toml and a place in the `needs` of the jobs
that call compliance.yml, and no `local/<job>` rule and no case of the
suite `gates`. The `file-size` job is the one such job: it runs on each
pull request and on main, and its `[[job]]` judges repo-standards'
REPO-12.

## Why

REPO-12 already names what the job checks, so a `local/file-size` rule
would report the same result twice under two ids.

## What it rules out

It rules out a job on main whose result judges no rule. Such a job
still gets a `local/<job>` rule, as ADR 4 says.
