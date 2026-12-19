#!/usr/bin/env bash

# Usage: scripts/compare.sh NEW_AMBER OLD_AMBER TARGET
# Runs each fixture with NEW and its lowered form with OLD, and requires the same output.
set -euo pipefail

new=$1 old=$2 target=$3
echo "Comparing $("$new" --version) with $("$old" --version)"
if [ "$("$new" --version)" = "$("$old" --version)" ]; then
  echo "::error::both compilers are the same version"
  exit 1
fi
status=0
for source in tests/lowering/*.ab; do
  case "$source" in *.*.ab) continue ;; esac
  lowered="${source%.ab}.$target.ab"
  expected=$("$new" run "$source" 2>/dev/null) || true
  actual=$("$old" run "$lowered" 2>/dev/null) || true
  if [ "$expected" = "$actual" ]; then
    echo "ok: $source"
  else
    echo "::error file=$source::output differs between Amber $("$new" --version) and $("$old" --version)"
    diff <(printf '%s\n' "$expected") <(printf '%s\n' "$actual") || true
    status=1
  fi
done
exit "$status"
