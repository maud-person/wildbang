#!/usr/bin/env bash
# A measurement of the source, all taken at one moment: rust-code-analysis on src/ into
# TOOLS/coalesce/metrics/<date-time>/src/, the house marks with their lines into <run>/marks.tsv, where the tests
# (each `#[cfg(test)]` module) lie into <run>/tests.tsv, the commit measured into <run>/commit, then the run's
# OVERVIEW.md and SUMMARY.md (overview.py). Run from anywhere; it works from the repository root.
#
#   TOOLS/coalesce/measure.sh                        keep the run; print where its two files are
#   TOOLS/coalesce/measure.sh --summary              keep the run; print SUMMARY.md
#   TOOLS/coalesce/measure.sh --overview             keep the run; print OVERVIEW.md
#   TOOLS/coalesce/measure.sh --temp [--summary]     measure, print SUMMARY.md, delete the run
#   TOOLS/coalesce/measure.sh --temp --overview      measure, print OVERVIEW.md, delete the run
#   ... --against <what>                             SUMMARY.md's change measured against <what>, not BASELINE:
#                                                    a kept run's name under metrics/ (e.g. BASELINE), or a git
#                                                    ref (HEAD, master, a commit), measured from that commit's src/
#   TOOLS/coalesce/measure.sh --as <name>            keep the run under this name, not the date and time
#
#   TOOLS/coalesce/measure.sh --temp --against HEAD  what the uncommitted change does, then nothing left behind
#
# Two uses (maud): against BASELINE is the running "this is how far we've come :3"; against a commit is for checking
# steps, from the last stable commit to the work in hand.
#
# A kept run's per-file reports (<run>/src/) are not in git; its OVERVIEW.md, SUMMARY.md, marks.tsv, tests.tsv and
# commit are. Where a run asked for has no reports, they are measured again from its commit.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
here="$root/TOOLS/coalesce"
temp=0; show=""; against=""; name=""
while [ $# -gt 0 ]; do
  case "$1" in
    --temp) temp=1 ;;
    --summary) show=SUMMARY.md ;;
    --overview) show=OVERVIEW.md ;;
    --against) shift; against="${1:?--against needs a run or a git ref}" ;;
    --as) shift; name="${1:?--as needs a name}" ;;
    *) echo "measure.sh: unknown argument $1 (use --temp, --summary, --overview, --against <run|ref>, --as <name>)" >&2; exit 2 ;;
  esac
  shift
done
[ "$temp" = 1 ] && [ -z "$show" ] && show=SUMMARY.md
cli=$(command -v rust-code-analysis-cli || echo "$HOME/.cargo/bin/rust-code-analysis-cli")
measure() { # measure <dir holding src/> <run dir> <what was measured>
  mkdir -p "$2"
  (cd "$1" && "$cli" -m -p ./src -O json --pr -o "$2/")
  "$here/marks.sh" "$1" > "$2/marks.tsv"
  python3 -I "$here/overview.py" --tests "$1" > "$2/tests.tsv"
  echo "$3" > "$2/commit"
}
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
# The reports of a commit's src/, measured into a run.
from_commit() { # from_commit <ref> <run dir>
  local tree="$scratch/$(git rev-parse --short "$1")"
  mkdir -p "$tree"
  git archive "$1" src | tar -x -C "$tree"
  measure "$tree" "$2" "$(git rev-parse --short "$1")"
}
state=$(git describe --always --dirty)
run="$here/metrics/${name:-$(date +%Y-%m-%d_%H-%M-%S)}"
rm -rf "$run/src"
measure "$root" "$run" "$state"
base="$here/metrics/BASELINE"
if [ -n "$against" ] && [ -d "$here/metrics/$against" ]; then
  base="$here/metrics/$against"
elif [ -n "$against" ]; then
  git rev-parse --verify --quiet "$against^{commit}" > /dev/null || { echo "measure.sh: $against is neither a run nor a commit" >&2; exit 2; }
  base="$scratch/run"
  from_commit "$against" "$base"
fi
# A kept run without its reports: measured again from the commit it says.
if [ -d "$base" ] && [ ! -d "$base/src" ] && [ -f "$base/commit" ] && [ "$base" != "$run" ]; then
  commit=$(cut -d- -f1 < "$base/commit")
  kept="$scratch/kept"
  from_commit "$commit" "$kept"
  cp -r "$kept/src" "$base/src"
fi
python3 -I "$here/overview.py" "$run" "$base"
if [ -n "$show" ]; then cat "$run/$show"; else echo "$run/OVERVIEW.md"; echo "$run/SUMMARY.md"; fi
[ "$temp" = 1 ] && rm -rf "$run"
exit 0
