# The version of each standard

`trew report --out` writes the list `standards`, which names the version of
each standard that standards.toml adopts (ADR 14). It comes from the
adoption map's `standards` key:

```toml
schema = "acme-standards/adoption/v1"
standards = { version = "0.1.0", commit = "7c9a7577fed4fe5ba0682960c0380af0a75dace4" }
```

The report then holds:

```json
"standards": [
  {
    "standard": "acme-standards",
    "source": "acme/acme-standards",
    "version": "0.1.0",
    "commit": "7c9a7577fed4fe5ba0682960c0380af0a75dace4"
  }
]
```

| Key | Holds | Null when |
| --- | --- | --- |
| `standard` | The standard, from the map's `schema`. | Never. |
| `source` | The repository of the standard, from its index. | No map of the standard names an index, or the index's `source` is not `<owner>/<name>`. |
| `version` | The map's `standards.version`, such as `0.1.0` or `draft`: letters, digits, `.`, `_`, `-` and `+`, starting with a letter or a digit. | The map names none, or not in that form. |
| `commit` | The map's `standards.commit`, as 7 to 64 lowercase hex digits. A short commit is written as the map holds it. A map with no `standards` key gives the index's `commit`. | The map has the key and its commit is missing or not in that form, or the map has no key and the standard has no index. |

A `standards` key that trew cannot read never refuses the map, and trew
gives no warning about it.

The entries are in `[[adopt]]` order. Two maps of one standard give one
entry when they name the same version and commit, and otherwise one each.
A repository that adopts no standard has an empty list. trew 0.8.0 and
older wrote no `standards`, so a report without the list does not say
which standards the repository adopts.

trew does not check that the commit exists, that it is the version's, or
that either is the newest.
