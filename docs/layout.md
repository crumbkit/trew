# Where trew keeps its plans, decisions and docs

trew's standards.toml declares this layout in its `[layout]` table, and
`trew validate` checks it.

| Folder | Holds |
| --- | --- |
| `docs/plans/` | One plan for each change, named after the change, written before the change is built. The plan stays as the record of the change once it lands. |
| `docs/adr/` | One architecture decision record for each lasting decision, written by the change whose plan makes it. |
| `docs/` | The docs, which DOCS.md maps. |

## Size

`max_words` is 1200. `trew validate` warns about a Markdown file in these
folders past 80% of it, 960 words, and trew's tests fail on that warning.
The next step for such a file is a folder of the same name with an
`index.md`, as `docs/guide.md` became `docs/guide/index.md`, with its
parts as files beside it.

A plan near the limit is trimmed, or continued in a new plan file in
`docs/plans/`. It never becomes a folder, because the change that tracks
the plan names its path. [ADR 3](adr/0003-docs-stay-under-max-words.md)
records this limit.
