# Writing a standards.toml

This guide takes a team from an empty repository to a compliance report.
It shows each part of standards.toml once;
[standards-toml.md](../standards-toml.md) lists every key and every
refusal. This page covers sections 1 to 5, [results.md](results.md)
covers sections 6 to 8, and [jobs.md](jobs.md) covers section 9.

trew never runs what standards.toml names. The file says which rules the
repository keeps and how each is checked. The team's own script does the
checking and writes a results file, or `trew results from-jobs` writes it
from the results of the CI jobs that do the checking. `trew report` turns
that file into the report.

The sections below explain this file, which uses every part:

```toml
schema = "trew/standards/v3"
repository = "acme/widgets"
set = "acme/standards"

[[adopt]]
file = "acme-standards.toml"
index = "standards/acme-standards.toml"

[[rule]]
id = "readme"
text = "The README says how to run the tests."
check = "examples/results.sh"

[[rule]]
id = "licence"
text = "The repository has a licence."
check = "examples/results.sh"

[[rule]]
id = "threat-model"
text = "The threat model is reviewed."
check = "a person reads docs/threat-model.md"
max_age_days = 180

[[review]]
rule = "local/threat-model"
by = "a.person"
on = 2026-11-30

[layout]
plans = "docs/plans"
adrs = "docs/adr"
docs = "docs"
max_words = 1200
```

## 1. Name the repository and its set

`schema` is `trew/standards/v3`, which trew 0.8.0 and newer read. An
older trew reads `trew/standards/v2`, which has no `[[job]]`.

`repository` is the repository's name on the compliance page. `set` is
the standards set the page compares it against. Both must equal the names
in the compliance page's config.

## 2. Adopt a standard's file

A shared standard gives each repository an adoption map: a file that says
which of the standard's rules apply and which files meet each one.
`[[adopt]]` names that file. The smallest map that validates is one line:

```toml
schema = "acme-standards/adoption/v1"
```

Each rule that the map binds becomes one rule in trew, such as
`acme-standards/BASE-50`, even if several `[[binding]]` entries name it.
`index` names the standard's committed index,
which gives each rule's concern group and the checks trew judges;
[concern-groups.md](../standards-toml/concern-groups.md#the-committed-index)
says how to write it. The smallest index names the standard and its
commits:

```toml
schema = "trew/index/v3"
standard = "acme-standards"
source = "acme/acme-standards"
commit = "1111111111111111111111111111111111111111"
groups_commit = "2222222222222222222222222222222222222222"
```

A map with no `index` is read with a warning. A team that adopts no
standard drops `[[adopt]]`.

## 3. Write a rule and its check

Each `[[rule]]` is a rule of the repository's own. Its full name is
`local/<id>`. `text` says what must hold, in a sentence a newcomer can
judge. `check` says how it is checked, as words: a script's path, a
command, or a person reading a file. trew prints `check` in `trew list`
and never runs it.

## 4. Record a review and its maximum age

Some rules are checked by a person, such as reading a threat model. Record
each review as a `[[review]]` with the rule's full name, who reviewed it
and the day. The review keeps the rule current for `max_age_days`, 90
unless the rule or the review sets it. When the review is older, the rule
is `stale` on the page.

The signal that a review is due is a row that warns with 14 days left.
The next step is a new review and a new `[[review]]` entry; keep the old
ones, because trew uses the newest.

## 5. Declare where plans, ADRs and docs live

`[layout]` names the folders of plans, architecture decision records and
docs, and `max_words`, the size at which a Markdown file there becomes a
folder of the same name with an `index.md`. Each folder must exist, or
`trew validate` refuses the file. Git keeps no empty folder, so put a
file, such as a `README.md`, in each one, or a fresh checkout in CI
fails. `trew validate` warns about a file past 80% of `max_words`; size
never fails a run. trew's own layout is in [layout.md](../layout.md).

Check the whole file with:

```sh
trew validate
trew list
```

The guide continues in [results.md](results.md).
