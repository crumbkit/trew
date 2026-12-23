#!/bin/sh
# Turns the results of CI's `lane`, `contract` and `ui` jobs into
# compliance-site's results file, a trew/results/v1 document on standard
# output. CI's `results` job runs it with each job's result, as GitHub
# Actions reports it in `needs`:
#
#   sh scripts/compliance-results.sh lane=success contract=failure ui=success
#
# The `lane` job's Clippy and tests check the rules in `lane_rules`, so each
# of those takes that job's result. A rule that no job checks in full has a
# review in standards.toml instead. Each job is also the case
# `gates/<job>` of standards.toml's suite `gates`, printed after the rules.
# `success` is `pass`, `failure` is `fail`, and `cancelled` and `skipped` are
# `not_run` with the code `trew::lanes::<result>`, as trew's own script maps
# them. The script refuses an unknown job, an unknown result, and a job that
# is missing or given twice: it exits with 2, says why on standard error and
# prints nothing on standard output.
# Every string it prints is fixed, so it needs no JSON escaping.
set -eu

# The jobs whose results the script takes, each a case of the suite `gates`,
# in the order printed.
jobs="lane contract ui"

# The rules that the `lane` job's Clippy and tests check, in the order
# printed. The checks of BASE-5, BASE-50 and PROC-1 are Clippy with
# clippy.toml and the tests that their bindings in rust-standards.toml name.
# BASE-21's check is the test that its binding names. EMB-5's check is the
# test that its binding in ui/typescript-standards.toml names.
lane_rules="crumbkit/KIT-2 crumbkit/KIT-4 crumbkit/KIT-5 crumbkit/KIT-6
  crumbkit/KIT-7 crumbkit/KIT-8 crumbkit/KIT-PROC-1 crumbkit/KIT-USE-2
  rust-standards/BASE-5 rust-standards/BASE-21 rust-standards/BASE-50
  rust-standards/PROC-1 typescript-standards/EMB-5"

# A result_<job> inherited from the environment would count as a repeat of
# that job or stand in for a job the arguments leave out, so only the
# arguments set them.
for job in $jobs; do
  unset "result_$job"
done

refuse() {
  echo "compliance-results: $1" >&2
  exit 2
}

# Stores each job's result in the variable result_<job>.
for argument in "$@"; do
  case "$argument" in
    *=*) ;;
    *) refuse "the argument '$argument' is not <job>=<result>" ;;
  esac
  job="${argument%%=*}"
  result="${argument#*=}"
  known=no
  for name in $jobs; do
    if [ "$job" = "$name" ]; then
      known=yes
    fi
  done
  if [ "$known" = no ]; then
    refuse "the job '$job' is not a case of the suite gates; the jobs are: $jobs"
  fi
  if eval "[ -n \"\${result_$job+set}\" ]"; then
    refuse "the job '$job' is given twice"
  fi
  case "$result" in
    success | failure | cancelled | skipped) ;;
    *) refuse "the job '$job' has the result '$result'; a result is success, failure, cancelled or skipped" ;;
  esac
  eval "result_$job=\$result"
done

for job in $jobs; do
  if eval "[ -z \"\${result_$job+set}\" ]"; then
    refuse "the job '$job' has no result; give $job=<result>"
  fi
done

# Prints the entry of the rule or case `$1` that the job `$2` judged with `$3`.
entry() {
  case "$3" in
    success) echo "{\"id\": \"$1\", \"result\": \"pass\"}" ;;
    failure) echo "{\"id\": \"$1\", \"result\": \"fail\", \"output\": \"the $2 job failed; its log in this workflow run says why\"}" ;;
    *) echo "{\"id\": \"$1\", \"result\": \"not_run\", \"code\": \"trew::lanes::$3\", \"message\": \"The $2 job was $3, so this run did not judge it.\"}" ;;
  esac
}

entries=""
add() {
  entries="$entries${entries:+,
}    $1"
}

for rule in $lane_rules; do
  add "$(entry "$rule" lane "$result_lane")"
done
for job in $jobs; do
  eval "result=\$result_$job"
  add "$(entry "gates/$job" "$job" "$result")"
done

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n%s\n  ]\n}\n' "$entries"
