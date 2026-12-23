#!/bin/sh
# Turns the result of each CI lane job into trew's own results file, a
# trew/results/v1 document on standard output. CI's `compliance` job runs it
# with each job's result, as GitHub Actions reports it in `needs`:
#
#   sh scripts/compliance-results.sh lane=success contract=failure
#
# Each lane is the rule `local/<lane>` of standards.toml. `success` is
# `pass`, `failure` is `fail`, and `cancelled` and `skipped` are `not_run`
# with the code `trew::lanes::<result>`. The `lane` job's Clippy and tests
# also check the crumbkit rules in `lane_rules`, so each of those, after the
# lanes, takes the `lane` job's result the same way (ADR 8). Each lane is
# also the case `gates/<lane>` of standards.toml's suite `gates`, printed
# last (ADR 9). The script refuses an unknown lane, an unknown result, and a lane that is missing or
# given twice: it exits with 2, says why on standard error and prints
# nothing on standard output.
# Every string it prints is fixed, so it needs no JSON escaping.
set -eu

# The lanes that standards.toml declares a rule and a case of the suite
# `gates` for, in the order printed.
lanes="lane contract"

# The crumbkit rules that the `lane` job's Clippy and tests check, in the
# order printed. KIT-1, KIT-3 and KIT-USE-1 are judged by review instead.
lane_rules="KIT-2 KIT-4 KIT-5 KIT-6 KIT-7 KIT-8 KIT-DUR-1 KIT-DUR-2 KIT-PROC-1 KIT-USE-2"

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

for lane in $lanes; do
  if eval "[ -z \"\${result_$lane+set}\" ]"; then
    refuse "the lane '$lane' has no result; give $lane=<result>"
  fi
done
for lane in $lanes; do
  eval "result=\$result_$lane"
  add "$(entry "local/$lane" "$lane" "$result")"
done
for rule in $lane_rules; do
  add "$(entry "crumbkit/$rule" lane "$result_lane")"
done
for lane in $lanes; do
  eval "result=\$result_$lane"
  add "$(entry "gates/$lane" "$lane" "$result")"
done

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n%s\n  ]\n}\n' "$entries"
