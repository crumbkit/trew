# 2. ADRs are numbered and never rewritten

Status: accepted.

## Decision

Each lasting decision is one file in `docs/adr/`, named
`NNNN-<decision>.md` and numbered in the order the decisions are made. The
change whose plan makes a lasting decision writes its ADR in the same pull
request, and the plan's "Lasting decisions" section names it. An ADR is
never rewritten: a decision that replaces one adds a new ADR and marks the
old one superseded.

## Why

Writing the ADR with the change means the review sees it, and no commit
after the review is needed. A numbered, unchanged file keeps the history
of a decision readable in order.

## What it rules out

Editing an accepted ADR in place, and writing ADRs after a change lands.
