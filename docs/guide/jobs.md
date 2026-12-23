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
id = "audit"
text = "No dependency has a known advisory."
check = "the audit job of .github/workflows/ci.yml"

[[job]]
name = "lane"
judges = ["local/tests"]

[[job]]
name = "audit"
judges = ["local/audit"]
```

`[[job]]` needs `schema = "trew/standards/v3"`; a `v2` file that holds
one is refused. `trew validate` also refuses an id that is neither a
declared rule nor a suite case, an id listed twice, two entries of one
name, and a rule whose version pin, word limit, Dependabot check or
secrets check `trew report` judges itself.

The job that runs trew lists the jobs in its `needs` and runs whatever
their results are. It passes GitHub's `needs` document whole to trew's
compliance.yml, at the commit of the tag v0.8.0 or of a newer one:

```yaml
compliance:
  needs: [lane, audit]
  if: ${{ !cancelled() }}
  permissions:
    contents: read
  uses: crumbkit/trew/.github/workflows/compliance.yml@<commit>
  with:
    needs: ${{ toJSON(needs) }}
```

The workflow passes the document to `trew results from-jobs --needs -`.
For a run where `lane` passed and `audit` was cancelled, GitHub's
document is:

```json
{"lane": {"result": "success", "outputs": {}}, "audit": {"result": "cancelled", "outputs": {}}}
```

and `trew results from-jobs` prints:

```json
{
  "schema": "trew/results/v1",
  "rules": [
    {"id": "local/tests", "result": "pass"},
    {
      "id": "local/audit",
      "result": "not_run",
      "code": "trew::lanes::cancelled",
      "message": "The audit job was cancelled, so this run did not judge it."
    }
  ]
}
```

`success` gives `pass` and `failure` gives `fail`. `cancelled`, `skipped`
and `abandoned`, which GitHub gives a job that got no runner, give
`not_run` with the code `trew::lanes::<result>`.

`trew results from-jobs` exits with 1 and prints nothing when the
document names a job that no `[[job]]` names, lacks a job that a
`[[job]]` names, names a job twice, or holds a result it does not know.
So add a job to `needs` and its `[[job]]` in the same change.
