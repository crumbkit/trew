# Writing a standards.toml: results from CI jobs

This part of the [guide](index.md) lets CI jobs judge rules, so the
team writes no script for them. [jobs.md](../standards-toml/jobs.md)
lists every key and every refusal.

## 9. Name the jobs that judge rules

A `[[job]]` names a CI job by its id in the workflow, which is its key
in GitHub's `needs`. `judges` lists the full name of each rule and
suite case that the job's result judges. Add these entries to the
guide's example file:

```toml
[[rule]]
id = "tests"
text = "The test suite passes."
check = "the lane job of .github/workflows/ci.yml"

[[rule]]
id = "contract"
text = "The contract tests pass."
check = "the contract job of .github/workflows/ci.yml"

[[job]]
name = "lane"
judges = ["local/tests"]

[[job]]
name = "contract"
judges = ["local/contract"]
```

`[[job]]` needs `schema = "trew/standards/v3"`; a `v2` file that holds
one is refused. `trew validate` also refuses an id that is neither a
declared rule nor a suite case, an id listed twice, two entries of one
name, and a rule whose version pin, word limit, Dependabot check or
secrets check `trew report` judges itself.

The job that runs trew lists the jobs in its `needs` and runs whatever
their results are. It passes GitHub's `needs` document whole to trew's
compliance.yml, at the commit of the tag v0.9.0 or of a newer one. v0.8.0
also reads `needs`, but its report lists no standard's version. This job
publishes the report, so it runs only on main, as the header of
compliance.yml shows:

```yaml
compliance:
  needs: [lane, contract]
  if: >-
    !cancelled()
    && github.event_name != 'pull_request' && github.ref == 'refs/heads/main'
  permissions:
    contents: read
  uses: crumbkit/trew/.github/workflows/compliance.yml@<commit>
  with:
    needs: ${{ toJSON(needs) }}
```

A pull request's job with `gate: true` passes the same `needs`.

The workflow passes the document to `trew results from-jobs --needs -`.
For a run where `lane` passed and `contract` was cancelled, GitHub's
document is:

```json
{"lane": {"result": "success", "outputs": {}}, "contract": {"result": "cancelled", "outputs": {}}}
```

and `trew results from-jobs` prints:

```json
{
  "schema": "trew/results/v1",
  "rules": [
    {"id": "local/tests", "result": "pass"},
    {
      "id": "local/contract",
      "result": "not_run",
      "code": "trew::lanes::cancelled",
      "message": "The contract job was cancelled, so this run did not judge it."
    }
  ]
}
```

`success` gives `pass` and `failure` gives `fail`. `cancelled`, `skipped`
and `abandoned`, which GitHub gives a job that got no runner, give
`not_run` with the code `trew::lanes::<result>`.

`trew results from-jobs` exits with 1 and prints nothing when the
document cannot be read (`trew::jobs::unreadable`), is not an object of
results or holds more than 16 MiB (`trew::jobs::invalid`), names a job
that no `[[job]]` names (`trew::jobs::unknown_job`), lacks a job that a
`[[job]]` names (`trew::jobs::missing_job`), names a job twice
(`trew::jobs::duplicate_job`), or holds a result it does not know
(`trew::jobs::unknown_result`).
So add a job to `needs` and its `[[job]]` in the same change.
