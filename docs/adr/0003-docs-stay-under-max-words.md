# 3. Docs stay under max_words 1200

Status: accepted.

## Decision

trew's standards.toml sets `[layout] max_words = 1200`. `trew validate`
warns about a Markdown file in a layout folder past 960 words, 80% of the
limit, and trew's own tests fail on that warning. A doc near the limit
becomes a folder of the same name with an `index.md` and its parts beside
it. A plan near the limit is trimmed, or continued in a new plan file,
because the change that tracks it names its path; it never becomes a
folder.

## Why

A short doc is read whole. Failing trew's own tests at the warning makes
the split happen in the change that grows the doc, not later.

## What it rules out

Docs that grow past the limit with a warning nobody acts on, and a plan
whose path moves after the change names it.
