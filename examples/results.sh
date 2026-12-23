#!/bin/sh
# Checks the two rules of docs/guide/index.md's standards.toml and prints
# what it found as a trew/results/v1 document. Run it from the repository's root:
#
#   sh examples/results.sh > results.json
#   trew report --results results.json
#
# Each check prints fixed strings only, so the script needs no JSON
# escaping. A check that copies a tool's output into `output` needs a JSON
# writer such as jq.
set -eu

# Prints one result: the rule's full name, `pass` or `fail`, and what a
# failure found.
result() {
  if [ "$2" = pass ]; then
    printf '    {"id": "%s", "result": "pass"}' "$1"
  else
    printf '    {"id": "%s", "result": "fail", "output": "%s"}' "$1" "$3"
  fi
}

# local/readme: the README says how to run the tests.
if [ -f README.md ] && grep -qi 'test' README.md; then
  readme=pass
else
  readme=fail
fi

# local/licence: the repository has a licence.
licence=fail
for file in LICENSE LICENSE-*; do
  if [ -f "$file" ]; then
    licence=pass
  fi
done

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n'
result local/readme "$readme" "README.md does not say how to run the tests"
printf ',\n'
result local/licence "$licence" "the repository's root has no LICENSE file"
printf '\n  ]\n}\n'
