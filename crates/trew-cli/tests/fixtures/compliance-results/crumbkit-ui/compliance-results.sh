#!/bin/sh
# Turns the result of CI's `lane` job into crumbkit-ui's results file, a
# trew/results/v1 document on standard output. CI's `results` job runs it
# with the job's result, as GitHub Actions reports it in `needs`:
#
#   sh scripts/compliance-results.sh lane=success
#
# The job is the case `gates/lane` of standards.toml's suite `gates`. Its
# `lint` and `test` steps also check typescript-standards' BASE-7 in full
# (the binding in typescript-standards.toml), so the script gives BASE-7
# the job's result too, printed before the case.
# `success` is `pass`, `failure` is `fail`, and `cancelled` and `skipped`
# are `not_run` with the code `crumbkit-ui::lanes::<result>`. trew refuses a
# code whose first segment holds `_`.
# The script refuses an unknown job, an unknown result, and a job that is
# missing or given twice: it exits with 2, says why on standard error and
# prints nothing on standard output. Every string it prints is fixed, so it
# needs no JSON escaping.
set -eu

refuse() {
  echo "compliance-results: $1" >&2
  exit 2
}

# A result inherited from the environment would stand in for a missing
# argument, so only the arguments set it.
unset result_lane

for argument in "$@"; do
  job="${argument%%=*}"
  result="${argument#*=}"
  if [ "$job" != lane ]; then
    refuse "the job '$job' judges nothing; the one job is: lane"
  fi
  if [ -n "${result_lane+set}" ]; then
    refuse "the job 'lane' is given twice"
  fi
  case "$result" in
    success | failure | cancelled | skipped) ;;
    *) refuse "the job 'lane' has the result '$result'; a result is success, failure, cancelled or skipped" ;;
  esac
  result_lane="$result"
done

if [ -z "${result_lane+set}" ]; then
  refuse "the job 'lane' has no result; give lane=<result>"
fi

# Prints the entry of the rule or case `$1` that the `lane` job judged.
entry() {
  case "$result_lane" in
    success) echo "{\"id\": \"$1\", \"result\": \"pass\"}" ;;
    failure) echo "{\"id\": \"$1\", \"result\": \"fail\", \"output\": \"the lane job failed; its log in this workflow run says why\"}" ;;
    *) echo "{\"id\": \"$1\", \"result\": \"not_run\", \"code\": \"crumbkit-ui::lanes::$result_lane\", \"message\": \"The lane job was $result_lane, so this run did not judge it.\"}" ;;
  esac
}

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n    %s,\n    %s\n  ]\n}\n' \
  "$(entry typescript-standards/BASE-7)" "$(entry gates/lane)"
