#!/usr/bin/env bash
# Every house mark in src/, one per line, tab-separated:
#   file  line  mark            (file by its path under src/; mark is adhoc, domain or junction)
# A mark counts in a comment (after `//`). Run from the repository root, or give the directory that holds src/
# (measure.sh does). overview.py counts them per file and places each in the function that holds it, or the one it
# stands above.
set -euo pipefail
cd "${1:-$(dirname "$0")/../..}"
printf 'file\tline\tmark\n'
find src -name '*.rs' | sort | while read -r f; do
  awk -v f="${f#src/}" '{
    i = index($0, "//")
    if (!i) next
    c = substr($0, i)
    while (match(c, /\[(adhoc|domain|junction)\]/)) {
      print f "\t" NR "\t" substr(c, RSTART + 1, RLENGTH - 2)
      c = substr(c, RSTART + RLENGTH)
    }
  }' "$f"
done
