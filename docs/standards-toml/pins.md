# Version pins

A pin says where a repository pins the release of its language or tool.
A standard declares its pins in `profiles/pins.toml`, which write-index
copies into the index, and a repository's `[[group]]` may declare pins
of its own as `[[group.pin]]`. `trew report` judges each rule that has a
pin, and a results file that also gives that rule is refused with
`trew::results::duplicate_id`. A rule passes only when every one of its
pins holds; a failing row names each file whose pin failed.

A repository that adopts no standard for its language pins it in a
`[[group]]`. Each pin's `rule` names a rule of the group, which trew
declares with a text it writes from the pins:

```toml
[[group]]
name = "language-version"

[[group.pin]]
rule = "rust-version"
file = "rust-toolchain.toml"
key = "toolchain.channel"
release = "x.y.z"
```

This declares `language-version/rust-version`, whose text is
"rust-toolchain.toml's toolchain.channel is a release x.y.z."

| Key | Holds |
| --- | --- |
| `rule` | The rule's id: an id of the index's `[rules]`, or the id of a rule of the group. |
| `file` | The file, `/`-separated with no empty, `.` or `..` name, no backslash and no drive letter. An index's pin reads it in the folder of the adoption map, so `ui/acme-standards.toml` reads `ui/<file>`; a group's pin reads it at the repository's root. |
| `key` | A dotted path of bare TOML keys, such as `toolchain.channel`. It takes no other place. |
| `line` | `"first"`: the file's first line. |
| `prefix` | Text that starts the line, such as `// swift-tools-version:`, alone or with `line`. |
| `release` | `x.y.z`, `x.y` or `x.y[.z]`, each letter a run of ASCII digits, optionally led by letters in brackets, such as `[v]x.y.z`, that may be absent. |

trew reads the file as UTF-8, splits it at `\n` and drops each `\r`.
Whitespace is space, tab, vertical tab and form feed.

- A `key` pin passes when the value at the key is a string that is
  exactly a release.
- A `line` pin passes when a release starts the first line and only
  whitespace follows it.
- A `prefix` pin passes when the line starts with the prefix, in which
  each run of whitespace matches any run, including none, and after more
  whitespace a release follows; anything may come after it. With `line`
  only the first line counts; without it, the first line that starts
  with the prefix.
- A missing file, one that is not a regular file, a link that resolves
  outside the repository, and a file that cannot be read as UTF-8 fail
  the pin.

trew checks only that a pin names an exact release. Whether it is the
newest release is checked outside trew.

