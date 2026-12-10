#!/usr/bin/env bash
# run_all.sh — run every example through the VM and typechecker.
#
# Usage:
#   ./run_all.sh [--run] [--typecheck] [-- <binary>]
#
# With no flags, the VM and typechecker are run.

set -uo pipefail

EXAMPLES_DIR="$(dirname "$0")"
BINARY="./target/debug/sapphire-lang"

run_examples=false
run_typecheck=false
explicit=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --run) run_examples=true; explicit=true; shift ;;
    --typecheck)   run_typecheck=true;   explicit=true; shift ;;
    --) shift; BINARY="${1:-$BINARY}"; shift ;;
    *)  BINARY="$1"; shift ;;
  esac
done

if [[ "$explicit" == false ]]; then
  run_examples=true
  run_typecheck=true
fi

if [[ ! -x "$BINARY" ]]; then
  echo "Binary not found: $BINARY"
  echo "Run 'cargo build' first, or pass the binary path as an argument."
  exit 1
fi

run_pass=0; run_fail=0
tc_pass=0; tc_fail=0

run_example() {
  local backend="$1"
  local file="$2"
  local label
  label="$(basename "$file") [$backend]"

  if "$BINARY" "$backend" "$file" > /dev/null 2>&1; then
    echo "  PASS  $label"
    return 0
  else
    echo "  FAIL  $label"
    return 1
  fi
}

echo "=== Sapphire example runner ==="
echo "Binary: $BINARY"

if [[ "$run_examples" == true ]]; then
  echo ""
  echo "── Run (sapphire run) ─────────────────────────────────"
  for spr_file in "$EXAMPLES_DIR"/*.spr; do
    if run_example run "$spr_file"; then
      run_pass=$((run_pass + 1))
    else
      run_fail=$((run_fail + 1))
    fi
  done
fi

if [[ "$run_typecheck" == true ]]; then
  echo ""
  echo "── Typechecker (sapphire typecheck) ───────────────────────────"
  for spr_file in "$EXAMPLES_DIR"/*.spr; do
    if run_example typecheck "$spr_file"; then
      tc_pass=$((tc_pass + 1))
    else
      tc_fail=$((tc_fail + 1))
    fi
  done
fi

echo ""
[[ "$run_examples" == true ]] && echo "Run: ${run_pass} passed, ${run_fail} failed"
[[ "$run_typecheck"   == true ]] && echo "Typechecker: ${tc_pass} passed, ${tc_fail} failed"

exit_code=0
[[ "$run_examples" == false ]] || [[ $run_fail -eq 0 ]] || exit_code=1
[[ "$run_typecheck"   == false ]] || [[ $tc_fail -eq 0 ]]     || exit_code=1
exit $exit_code
