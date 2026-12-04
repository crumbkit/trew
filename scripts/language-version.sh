#!/bin/sh
# Judges a repository's language-version rules and prints a trew/results/v1
# document on standard output. The reusable workflow
# .github/workflows/compliance.yml runs it from the repository's root with
# the rules its caller names:
#
#   sh language-version.sh rust-standards/BASE-58 language-version/go-version
#
# A rule reads its files at the repository's root unless the argument names
# a folder after `=`, such as `typescript-standards/BASE-35=ui` for a pin in
# ui/.node-version. The folder is relative to the root and stays inside it.
#
# It checks only that each pin names an exact release; whether that release
# is the newest is checked elsewhere. It knows these rules:
#
#   rust-standards/BASE-58, language-version/rust-version
#       rust-toolchain.toml's `channel` is a release such as 1.100.0, in
#       double or single quotes.
#   typescript-standards/BASE-35
#       .node-version is a release such as 26.13.0, with or without a `v`.
#   swift-standards/BASE-44
#       .xcode-version is a release such as 27.1 or 27.1.1, and the first
#       line of Package.swift names its swift-tools-version.
#   language-version/go-version
#       go.mod has a `toolchain` line naming a release such as go1.27.3, or,
#       when it has none, a `go` line naming one such as 1.27.3. The go
#       command drops a toolchain line equal to the go line, so an exact go
#       line alone pins the release.
#
# A missing file or an inexact pin is `fail`. The two `language-version/`
# rules belong to a `[[group]]`, so their entries also give the rule's text.
# The script refuses no rule, an unknown rule, a rule given twice and a
# folder that is empty, absolute, has a `..` component, starts with `-` or
# does not exist: it
# exits with 2, says why on standard error and prints nothing on standard
# output. Every string it prints is fixed, so it needs no JSON escaping.
set -eu

refuse() {
  echo "language-version: $1" >&2
  exit 2
}

known="rust-standards/BASE-58 typescript-standards/BASE-35 swift-standards/BASE-44 language-version/rust-version language-version/go-version"

[ "$#" -gt 0 ] || refuse "name at least one rule; the rules are: $known"

seen=" "
for argument in "$@"; do
  rule="${argument%%=*}"
  if [ "$rule" != "$argument" ]; then
    folder="${argument#*=}"
    case "$folder" in
      "" | /* | .. | ../* | */.. | */../*)
        refuse "the folder '$folder' of the rule '$rule' is not a folder inside the repository"
        ;;
      -*)
        refuse "the folder '$folder' of the rule '$rule' starts with '-', which cd would read as an option"
        ;;
    esac
    [ -d "./$folder" ] || refuse "the folder '$folder' of the rule '$rule' does not exist"
  fi
  case " $known " in
    *" $rule "*) ;;
    *) refuse "the rule '$rule' is not one this script judges; the rules are: $known" ;;
  esac
  case "$seen" in
    *" $rule "*) refuse "the rule '$rule' is given twice" ;;
  esac
  seen="$seen$rule "
done

# Prints the first line of the file $1 without a carriage return, or
# nothing when the file does not exist.
first_line() {
  if [ -f "$1" ]; then
    head -n 1 "$1" | tr -d '\r'
  fi
}

# Exits with 0 when rust-toolchain.toml names an exact release.
rust_exact() {
  [ -f rust-toolchain.toml ] &&
    grep -Eq "^[[:space:]]*channel[[:space:]]*=[[:space:]]*(\"[0-9]+\\.[0-9]+\\.[0-9]+\"|'[0-9]+\\.[0-9]+\\.[0-9]+')[[:space:]]*(#.*)?\$" rust-toolchain.toml
}

node_exact() {
  first_line .node-version | grep -Eq '^v?[0-9]+\.[0-9]+\.[0-9]+[[:space:]]*$'
}

swift_exact() {
  first_line .xcode-version | grep -Eq '^[0-9]+\.[0-9]+(\.[0-9]+)?[[:space:]]*$' &&
    first_line Package.swift | grep -Eq '^//[[:space:]]*swift-tools-version:[[:space:]]*[0-9]+\.[0-9]+(\.[0-9]+)?'
}

go_exact() {
  [ -f go.mod ] || return 1
  if tr -d '\r' <go.mod | grep -Eq '^toolchain[[:space:]]'; then
    tr -d '\r' <go.mod | grep -Eq '^toolchain[[:space:]]+go[0-9]+\.[0-9]+\.[0-9]+[[:space:]]*$'
  else
    tr -d '\r' <go.mod | grep -Eq '^go[[:space:]]+[0-9]+\.[0-9]+\.[0-9]+[[:space:]]*$'
  fi
}

# Prints the entry of rule $1: pass when the check $2 succeeds in the
# folder $folder, otherwise fail with the output $3. $4 is the rule's text,
# for a group's rule.
entry() {
  text=""
  if [ -n "$4" ]; then
    text=", \"text\": \"$4\""
  fi
  if (cd "./$folder" && "$2"); then
    printf '{"id": "%s"%s, "result": "pass"}' "$1" "$text"
  else
    printf '{"id": "%s"%s, "result": "fail", "output": "%s"}' "$1" "$text" "$3"
  fi
}

rust_output="rust-toolchain.toml does not name an exact Rust release in its channel, such as 1.100.0"
entries=""
for argument in "$@"; do
  rule="${argument%%=*}"
  folder="."
  if [ "$rule" != "$argument" ]; then
    folder="${argument#*=}"
  fi
  case "$rule" in
    rust-standards/BASE-58) line="$(entry "$rule" rust_exact "$rust_output" "")" ;;
    language-version/rust-version)
      line="$(entry "$rule" rust_exact "$rust_output" "rust-toolchain.toml names an exact Rust release.")"
      ;;
    typescript-standards/BASE-35)
      line="$(entry "$rule" node_exact ".node-version does not name an exact Node release, such as 26.13.0" "")"
      ;;
    swift-standards/BASE-44)
      line="$(entry "$rule" swift_exact ".xcode-version does not name an exact Xcode release, such as 27.1, or Package.swift's first line names no swift-tools-version" "")"
      ;;
    language-version/go-version)
      line="$(entry "$rule" go_exact "go.mod names no exact Go release in its toolchain line, such as go1.27.3, or, with no toolchain line, in its go line" "go.mod's toolchain line, or its go line when it has none, names an exact Go release.")"
      ;;
  esac
  entries="$entries${entries:+,
}    $line"
done

printf '{\n  "schema": "trew/results/v1",\n  "rules": [\n%s\n  ]\n}\n' "$entries"
