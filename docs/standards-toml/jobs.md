# Jobs: results from CI jobs

A `[[job]]` names a CI job and each rule and suite case its result judges.
`trew results from-jobs` reads GitHub Actions' `needs` document of the job
that runs trew and prints the `trew/results/v1` file that `trew report
--results` reads, so a repository needs no script of its own to turn its
jobs' results into a results file. `[[job]]` needs `schema =
"trew/standards/v3"`; a `v2` or `v1` file that holds one is refused with
`trew::standards::invalid`.

```toml
[[job]]
name = "lane"
judges = ["local/lane", "acme-standards/BASE-5", "gates/lane"]

[[job]]
name = "app"
judges = ["acme-standards/BASE-5", "gates/app"]
```

| Key | Holds |
| --- | --- |
| `name` | The job's id in its workflow, which is its key in `needs`: a letter or `_`, then letters, digits, `-` or `_`. |
| `judges` | The full name of each rule and case the job's result judges, each once. An empty list suits a job that the workflow needs but whose result judges nothing. |

Each id in `judges` is a declared rule, such as `local/lane` or a rule an
adoption map binds, or a case of a [`[[suite]]`](suites.md), such as
`gates/lane`, as a results file names it. `trew validate` refuses:

| Code | When |
| --- | --- |
| `trew::standards::unknown_rule` | An id is neither a declared rule nor a case of a suite. |
| `trew::standards::invalid` | A name is not a job id, an id is listed twice, or an id is a rule with a version pin, a word limit, a Dependabot check or a secrets check, which `trew report` judges itself. |
| `trew::standards::duplicate_id` | Two entries share a name. |

## What each result gives

| The job's result | The entry |
| --- | --- |
| `success` | `pass` |
| `failure` | `fail`, with the output `the <job> job failed; its log in this workflow run says why` |
| `cancelled`, `skipped` or `abandoned` | `not_run`, with the code `trew::lanes::<result>` and the message `The <job> job was <result>, so this run did not judge it.` |

GitHub gives `abandoned` to a job that got no runner. A rule or case that
two entries list takes the result of the first job that failed, in the
order of the entries; with no failure, of the first job that did not
pass; and it passes only when every job passed. The entries come in the
order of the `[[job]]` entries and their `judges`, each id once.

## Refusals of the needs document

`trew results from-jobs --needs <file>` reads `<file>`, or standard input
when it is `-`. It prints nothing on standard output and exits with 1 when
the document is refused:

| Code | When |
| --- | --- |
| `trew::jobs::unreadable` | The file or standard input cannot be read. |
| `trew::jobs::invalid` | It holds more than 16 MiB, is not JSON, or is not an object whose every value has a string `result`. |
| `trew::jobs::duplicate_job` | It names a job twice. |
| `trew::jobs::unknown_job` | It names a job that no `[[job]]` names. |
| `trew::jobs::missing_job` | A `[[job]]` names a job that it does not. |
| `trew::jobs::unknown_result` | A result is none of `success`, `failure`, `cancelled`, `skipped` and `abandoned`. |

A contributor who adds a job to the `needs` of the job that runs trew adds
its `[[job]]` in the same change; the first run without one names the
job.

## In the reusable workflow

trew's `.github/workflows/compliance.yml` takes the caller's `needs` as
its `needs` input, from trew 0.8.0, and reports with the file
`trew results from-jobs` writes from it beside the files of
`results-artifact`. Its header shows the caller's job.
