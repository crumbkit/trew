# Where trew keeps its plans, decisions and docs

trew's standards.toml declares this layout in its `[layout]` table, and
`trew validate` checks it.

| Folder | Holds |
| --- | --- |
| `docs/plans/` | One plan for each change, named after the change, written before the change is built. The plan stays as the record of the change once it lands. |
| `docs/adr/` | One architecture decision record for each lasting decision. At land, each lasting decision in a plan becomes its own ADR here. |
| `docs/` | The docs, which DOCS.md maps. |

## Size

`max_words` is 1200. `trew validate` warns about a Markdown file in these
folders past 80% of it, 960 words, and trew's tests fail on that warning.
The next step for such a file is a folder of the same name with an
`index.md`: `docs/guide.md` becomes `docs/guide/index.md`, with its parts
as files beside it.
