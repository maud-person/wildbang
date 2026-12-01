#!/usr/bin/env bash
# The gate: one command, a verdict and an exit code, at the depth a moment wants. The census is the record; the gate
# is the verdict.
#
#   TOOLS/gate/gate.sh                       --edit, the default: seconds past the build
#   TOOLS/gate/gate.sh --edit                the tests (cargo test), --rules and BAG/wrong.bang refused, look.bang on
#                                            both chips to the byte, --edges; every walk's three arrows and every BAG
#                                            program's kernels against the baseline's digests, told where they moved
#                                            (a slice may say a walk anew; moving them is told, not failed)
#   TOOLS/gate/gate.sh --slice               a census of the tree with every picture, kept as records/GATE (not in
#                                            git), held to the baseline: GATE.bangex.md written, its verdict first, and
#                                            the verdict as rows, a finding a row, in records/GATE/verdict.tsv
#   TOOLS/gate/gate.sh --pass                as --slice, every walk drawn on the 5800 too, the grinder measured by
#                                            maud's eye, and the raced walks' gems continued (nothing, where current and whole), and where it holds, the census kept as
#                                            the new BASELINE; a slice's summary says the last pass's grinder
#   ... --expect 17/5,9,all                  the walks a slice means to move (maze/weave, a whole maze, or all): a
#                                            drawn arrow or a picture of one moving is told, not failed
#   ... --against NAME                       the census held to, not BASELINE
#
# What fails: a test or a check that does not hold; BAG/wrong.bang accepted; a walk gone or refused; a drawn arrow or a
# picture that moved and was not said to. A picture that moved is laid beside the reference's, and a sentinel beside
# what it was, as PNGs in records/GATE/moved/, for maud's eye. A baseline is not holy: a moved picture may be a fix,
# and the slice that means it says so.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
tier=edit; expect=""; against=BASELINE
while [ $# -gt 0 ]; do
  case "$1" in
    --edit) tier=edit; shift ;;
    --slice) tier=slice; shift ;;
    --pass) tier=pass; shift ;;
    --expect) expect="$2"; shift 2 ;;
    --against) against="$2"; shift 2 ;;
    *) echo "gate: $1 is not an argument; the head of gate.sh lists them" >&2; exit 2 ;;
  esac
done
baseline="$root/TOOLS/census/records/$against"
[ -d "$baseline" ] || { echo "gate: no census is kept as $against (TOOLS/census/records/)" >&2; exit 2; }
ms() { echo $(( ($(date +%s%N) - $1) / 1000000 )); }
digest() { sha256sum | cut -c1-16; }

if [ "$tier" != edit ]; then
  echo "gate: --$tier, a census of the tree with every picture, against $against"
  rm -rf "$root/TOOLS/census/records/GATE"
  cpu=(); [ "$tier" = pass ] && cpu=(--cpu --grind --gems)
  "$root/TOOLS/census/census.sh" --as GATE --pictures "${cpu[@]}" --against "$against" > /dev/null
  bin=$(ls -t "$(sed -n 's/^target-dir = "\(.*\)"/\1/p' .cargo/config.toml 2>/dev/null || echo target)"/release/wildbang | head -1)
  args=(--gate-summary-to-bangex-md GATE --against "$against")
  [ -n "$expect" ] && args+=(--expect "$expect")
  if "$bin" "${args[@]}" > "$root/GATE.bangex.md" 2> /dev/null; then held=yes; else held=no; fi
  # The verdict, as a tool reads it (a finding a row), kept beside the census: what fails and what moved as said,
  # each; what is only told, counted.
  verdict="$root/TOOLS/census/records/GATE/verdict.tsv"
  "$bin" "${args[@]}" --census > "$verdict" 2> /dev/null || true
  awk -F'\t' 'NR == 1 { next }
    $1 != "told" { printf "  %-8s %-14s %s%s\n", $1, $2, ($3 == "" ? "" : $3 "/" $4), ($5 == "" ? "" : "  " $5); next }
    !($2 in told) { order[++n] = $2 } { told[$2]++; said[$2] = $5 }
    END { for (i = 1; i <= n; i++) { w = order[i]
            printf "  told     %-14s %s\n", w, (said[w] != "" && told[w] == 1 ? said[w] : told[w] (told[w] == 1 ? " walk" : " walks")) }
          if (NR <= 1) print "  nothing fails, nothing moved, nothing told" }' "$verdict"
  moved="$root/TOOLS/census/records/GATE/moved"
  [ -d "$moved" ] && echo "gate: the pictures that moved, side by side: $moved/"
  if [ "$held" = no ]; then
    echo "gate: DOES NOT HOLD (GATE.bangex.md says what, first)"
    exit 1
  fi
  if [ "$tier" = pass ]; then
    rm -rf "$baseline.old" && mv "$baseline" "$baseline.old"
    cp -r "$root/TOOLS/census/records/GATE" "$baseline" && rm -rf "$baseline/moved" "$baseline/verdict.tsv" "$baseline.old"
    # Its page said again as itself, not as the census it was taken as against the one it replaces.
    "$bin" --gate-summary-to-bangex-md "$against" > "$baseline/CENSUS.bangex.md" 2> /dev/null || true
    echo "gate: holds; kept as the new $against"
  else
    echo "gate: holds"
  fi
  exit 0
fi

# --edit: the checks that take seconds, each said as it holds or not.
bin=$(cargo build --release --offline --message-format=json 2>/dev/null \
  | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable"): print(m["executable"])' | tail -1)
[ -x "$bin" ] || { echo "gate: the release build did not give a binary" >&2; exit 1; }
failed=0
said() { # what, held (yes or no), and what it counted or why
  printf '  %-34s %s%s\n' "$1" "$([ "$2" = yes ] && echo holds || echo 'DOES NOT HOLD')" "${3:+, $3}"
  [ "$2" = yes ] || failed=1
}
t=$(date +%s%N); tests=$(cargo test --release --offline 2>&1 || true)
passed=$(echo "$tests" | sed -n 's/^test result: \(ok\|FAILED\)\. \([0-9]*\) passed.*/\2/p' | head -1)
echo "$tests" | grep -q '^test result: ok' && held=yes || held=no
said "cargo test" "$held" "${passed:-0} tests, $(ms "$t") ms"
t=$(date +%s%N); "$bin" --rules < /dev/null > /dev/null 2>&1 && held=yes || held=no; said "--rules" "$held" "$(ms "$t") ms"
"$bin" --rules < "$root/BAG/wrong.bang" > /dev/null 2>&1 && held=no || held=yes; said "--rules refuses BAG/wrong.bang" "$held"
looks=$(mktemp -d)
"$bin" --device 5800 --picture "$looks/cpu.ppm" --size 64 < "$root/BAG/look.bang" > /dev/null 2>&1 || true
"$bin" --device 3080 --picture "$looks/card.ppm" --size 64 < "$root/BAG/look.bang" > /dev/null 2>&1 || true
cmp -s "$looks/cpu.ppm" "$looks/card.ppm" && held=yes || held=no; rm -rf "$looks"; said "look.bang on both chips" "$held"
t=$(date +%s%N); "$bin" --edges > /dev/null 2>&1 && held=yes || held=no; said "--edges" "$held" "$(ms "$t") ms"
# The walks' three arrows, and the BAG programs' kernels, against the baseline's digests: told, not failed. Every walk
# at once (TOOLS/census/walks.sh); a walk of the baseline refused now, or not written at all, is refused.
t=$(date +%s%N); moved=(); refused=()
column() { head -1 "$1" | tr '\t' '\n' | grep -nx "$2" | cut -d: -f1; } # a column of a census's table, by its name
if now=$("$root/TOOLS/census/walks.sh" "$bin" arrows); then
  while IFS=$'\t' read -r m w state; do
    [ "$state" = moved ] && moved+=("$m/$w") || refused+=("$m/$w")
  done < <(awk -F'\t' -v c="$(column "$baseline/walks.tsv" digest)" '
    FILENAME == ARGV[1] { if (FNR > 1) now[$1 FS $2] = $3; next }
    FNR > 1 { k = $1 FS $2; if (!(k in now) || now[k] == "refused") print $1 "\t" $2 "\trefused"; else if (now[k] != $c) print $1 "\t" $2 "\tmoved" }
  ' <(echo "$now") "$baseline/walks.tsv")
else
  refused=("every walk, the battery did not run")
fi
said "every walk written" "$([ ${#refused[@]} = 0 ] && echo yes || echo no)" "${refused[*]:+refused now: ${refused[*]}}"
echo "  the three arrows moved for ${#moved[@]} walks${moved[*]:+: ${moved[*]}} ($(ms "$t") ms; told, not failed)"
kernels=()
while IFS=$'\t' read -r p card cpu; do
  [ "$p" = program ] && continue
  c=$("$bin" --kernel --device 3080 < "$root/BAG/$p" 2>&1 | digest); r=$("$bin" --kernel --device 5800 < "$root/BAG/$p" 2>&1 | digest)
  [ "$c/$r" = "$card/$cpu" ] || kernels+=("$p")
done < "$baseline/programs.tsv"
echo "  the BAG programs' kernels moved for ${#kernels[@]}${kernels[*]:+: ${kernels[*]}} (told, not failed)"
# The gems, as they stand: nothing mined here (--pass continues the raced walks'; --mine spends a budget on the rest).
echo "  gems: $("$bin" --gems 2>&1 | tail -1 | sed 's/^# //') (told, not failed)"
if [ "$failed" = 1 ]; then
  echo "gate: --edit DOES NOT HOLD"
  exit 1
fi
echo "gate: --edit holds; --slice draws every walk against $against"
