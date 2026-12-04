#!/bin/sh
# Turns the result of each CI lane job into trew's own results file, a
# trew/results/v1 document on standard output. CI's `compliance` job runs it
# with each job's result, as GitHub Actions reports it in `needs`:
#
#   sh scripts/compliance-results.sh lane=success contract=failure
#
# Each lane is the rule `local/<lane>` of standards.toml. `success` is
# `pass`, `failure` is `fail`, and `cancelled` and `skipped` are `not_run`
# with the code `trew::lanes::<result>`. The script refuses an unknown lane,
# an unknown result, and a lane that is missing or given twice: it exits
# with 2, says why on standard error and prints nothing on standard output.
# Every string it prints is fixed, so it needs no JSON escaping.
set -eu

# The lanes that standards.toml declares a rule for, in the order printed.
lanes="lane contract"

# A result_<lane> inherited from the environment would count as a repeat of
# that lane or stand in for a lane the arguments leave out, so only the
# arguments set them.
for lane in $lanes; do
  unset "result_$lane"
done

refuse() {
  echo "compliance-results: $1" >&2
  exit 2
}

# Stores each lane's result in the variable result_<lane>.
for argument in "$@"; do
  lane="${argument%%=*}"
  result="${argument#*=}"
  known=no
  for name in $lanes; do
    if [ "$lane" = "$name" ]; then
      known=yes
    fi
  done
  if [ "$known" = no ]; then
    refuse "the lane '$lane' has no rule; the lanes are: $lanes"
  fi
  if eval "[ -n \"\${result_$lane+set}\" ]"; then
    refuse "the lane '$lane' is given twice"
  fi
  case "$result" in
    success | failure | cancelled | skipped) ;;
    *) refuse "the lane '$lane' has the result '$result'; a result is success, failure, cancelled or skipped" ;;
  esac
  eval "result_$lane=\$result"
done

entries=""
for lane in $lanes; do
  if eval "[ -z \"\${result_$lane+set}\" ]"; then
    refuse "the lane '$lane' has no result; give $lane=<result>"
  fi
  eval "result=\$result_$lane"
  case "$result" in
    success) entry="{\"id\": \"local/$lane\", \"result\": \"pass\"}" ;;
    failure) entry="{\"id\": \"local/$lane\", \"result\": \"fail\", \"output\": \"the $lane job failed; its log in this workflow run says why\"}" ;;
    *) entry="{\"id\": \"local/$lane\", \"result\": \"not_run\", \"code\": \"trew::lanes::$result\", \"message\": \"The $lane job was $result, so this run did not judge the rule.\"}" ;;
  esac
  entries="$entries${entries:+,
}    $entry"
done

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n%s\n  ]\n}\n' "$entries"
