#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

scratch=$(mktemp)
trap 'rm -f "$scratch"' EXIT

git ls-files -z '*.rs' '*.md' | while IFS= read -r -d '' file; do
    xrune-fmt "$file" --check

    # Mirui processes @(...) before xrune sees the widget tree. xrune-fmt
    # 1.10.1 silently skips the whole ui! block on this syntax. Check the
    # same tree with reactive blocks in a scratch copy, preserving the body.
    if grep -qF '@(' "$file"; then
        sed -E 's/@\([^{}]*\)[[:blank:]]*\{/${/g' "$file" > "$scratch"
        xrune-fmt "$scratch" --check || {
            echo "$file: check formatting inside ui! with layout bindings" >&2
            exit 1
        }
    fi
done
