#!/usr/bin/env bash
# A census of the stack at one moment: everything a pass is held to and judged by, beside coalesce's measure of the
# Rust alone. Into TOOLS/census/records/<name>/:
#
#   machine.txt    when, the commit, the compiler, the CPU, the card and its driver
#   rust.txt       coalesce's summary of the Rust (TOOLS/coalesce/measure.sh --temp --summary)
#   bag.tsv        each file of BAG/: lines, lines said (not blank, not a remark), names said (`(set`), and its house
#                  marks in its remarks, [adhoc], [domain] and [junction]
#   bag-marks.tsv  each house mark of BAG/: its file, its line, and the sentence it begins
#   walks.tsv      each maze by each weave, as wildbang keeps it (`--census`, its columns named by it): written or
#                  refused and why, its arrows' sizes, its rays' steps, what its lanes pay running together, and a
#                  digest of what is written for each chip at the default tuning; then a digest of its three arrows as
#                  their lines (`--arrows`), and of its drawn arrow, whole and folded as a chip is given it (`--drawn`:
#                  what a change to how a walk is said must leave); every walk at once (walks.sh)
#   programs.tsv   each BAG program: a digest of its kernel for each chip (`--kernel`)
#   checks.tsv     each check: whether it held, what it counted, how long it took (not with --quick)
#   pictures.tsv   each maze by each weave, on the card and by the reference: a digest of its picture (--pictures)
#   singularities.tsv  each maze's singularities: its walls' singular points, proved by Krawczyk's step and said
#                  exactly where they can be, and the boxes where its Hamiltonian may break (`--singularities`)
#   gems.tsv       each gem kept: its standing (current, stale, gone, of another machine), how far its knobs are
#                  searched, its best and how much faster than the default (`--gems`)
#   race.tsv       five walks raced each way they can be run: interpreted, the reference, the 5800, the 3080; how
#                  long each takes to make, a point, and moving numbers (--pictures; `--maze M --weave W --race`)
#   sentinels/     the sentinels' pictures, as PNGs: the rooms maud's eye blessed (--pictures)
#   CENSUS.bangex.md  all of it, said by wildbang as the gate says its own (`--gate-summary-to-bangex-md`); and against
#                  another census, what changed
#
#   TOOLS/census/census.sh                         take a census of the working tree, kept under its date and time
#   TOOLS/census/census.sh --as BASELINE           kept under this name
#   TOOLS/census/census.sh --pictures              draw the gallery too, 64 points a side, both columns (half a minute)
#   TOOLS/census/census.sh --quick                 leave out the checks: the arrows, BAG and programs in seconds
#   TOOLS/census/census.sh --cpu                   and every walk drawn on the 5800, 64 a side, each sampled point
#                                                  held to the reference bit for bit (a minute)
#   TOOLS/census/census.sh --grind                 and the grinder measured by maud's eye (--grind-check, 512 a
#                                                  side, five mazes by leaps, 2, 8 and 32 turns a frame: the eye's
#                                                  step, and two seconds of flight) into grind.tsv, with a check
#                                                  that it settles to the walk drawn whole
#   TOOLS/census/census.sh --gems                  and the five raced walks' gems continued on both chips (--gem: a
#                                                  gem current and searched whole costs nothing; a stale one is begun
#                                                  again from its best), before the race, which takes them
#   TOOLS/census/census.sh --against BASELINE      and say what changed against a kept census
#   TOOLS/census/census.sh --temp ...              print CENSUS.bangex.md, keep nothing
#
# The pictures are drawn by the window's shader, which loops a walk's step, and by the reference, which takes the
# step until the walk has ended: every walk, both columns, in one --window-check, so nothing is inferred of what
# was not drawn. A sentinel is a room maud's eye blessed (SENTINELS): its picture is kept with the census, and where
# it moves against another census the two are laid side by side as a PNG, for her eye; a baseline is not holy, and a
# moved picture may be a fix. Records are text, and kept in git; the sentinels' PNGs are small.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
here="$root/TOOLS/census"
name=""; temp=0; pictures=0; quick=0; against=""; on_cpu=0; grind=0; gems=0
while [ $# -gt 0 ]; do
  case "$1" in
    --as) name="$2"; shift 2 ;;
    --temp) temp=1; shift ;;
    --pictures) pictures=1; shift ;;
    --quick) quick=1; shift ;;
    --cpu) on_cpu=1; shift ;;
    --grind) grind=1; shift ;;
    --gems) gems=1; shift ;;
    --against) against="$2"; shift 2 ;;
    *) echo "census: $1 is not an argument; the head of census.sh lists them" >&2; exit 2 ;;
  esac
done
[ -n "$name" ] || name=$(date +%Y-%m-%d_%H-%M-%S)
# A census kept for a moment is still kept under records/, where a page may name it, and gone when this is.
[ "$temp" = 1 ] && name=".temp-$$"
out="$here/records/$name"
[ "$temp" = 1 ] && trap 'rm -rf "$out"' EXIT
mkdir -p "$out"

# The binary, built once, as a release.
bin=$(cargo build --release --offline --message-format=json 2>/dev/null \
  | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable"): print(m["executable"])' | tail -1)
[ -x "$bin" ] || { echo "census: the release build did not give a binary" >&2; exit 1; }
ms() { echo $(( ($(date +%s%N) - $1) / 1000000 )); }
digest() { sha256sum | cut -c1-16; }
# Of rows wildbang gives as the census keeps them (`--census`), its names first: those whose column, by its name,
# matches a pattern, the names kept first (`keep`); and how many there are (`where`).
keep() { awk -F'\t' -v c="$1" -v p="$2" 'NR == 1 { print; for (i = 1; i <= NF; i++) if ($i == c) k = i; next } k && $k ~ p'; }
where() { keep "$1" "$2" | tail -n +2 | wc -l; }

# The machine and the commit.
{
  echo "date       $(date -Iseconds)"
  commit=$(git rev-parse --short HEAD)
  git diff --quiet HEAD -- . ':(exclude)TOOLS/census/records' && echo "commit     $commit" || echo "commit     $commit, with changes not committed"
  echo "rustc      $(rustc --version)"
  echo "cpu        $(LC_ALL=C lscpu | sed -n 's/^Model name: *//p' | head -1)"
  echo "card       $(nvidia-smi --query-gpu=name,driver_version --format=csv,noheader 2>/dev/null | head -1 || echo unknown)"
} > "$out/machine.txt"

# The Rust, as coalesce measures it.
"$root/TOOLS/coalesce/measure.sh" --temp --summary > "$out/rust.txt" 2>&1 || echo "coalesce did not measure" >> "$out/rust.txt"

# BAG.
python3 -I "$here/census.py" bag "$root/BAG" > "$out/bag.tsv"
python3 -I "$here/census.py" bag-marks "$root/BAG" > "$out/bag-marks.tsv"

# The walks: every maze by every weave, all at once, each lowered once, on every thread (walks.sh): what wildbang keeps
# of each, and digests of its three arrows and its drawn arrow.
gallery=$("$bin" --maze list --census)
mazes=$(echo "$gallery" | where kind '^maze$'); weaves=$(echo "$gallery" | where kind '^weave$')
named() { echo "$gallery" | awk -F'\t' -v m="$1" '$1 == "maze" && $2 == m { print $3 }'; } # a maze's name, by its place
"$here/walks.sh" "$bin" census arrows drawn > "$out/walks.tsv"

# The BAG programs: what each chip is given for each.
printf 'program\t3080\t5800\n' > "$out/programs.tsv"
for p in "$root"/BAG/*.bang; do
  card=$("$bin" --kernel --device 3080 < "$p" 2>&1 || true)
  case "$card" in wildbang:*) continue ;; esac
  cpu=$("$bin" --kernel --device 5800 < "$p" 2>&1 || true)
  printf '%s\t%s\t%s\n' "$(basename "$p")" "$(echo "$card" | digest)" "$(echo "$cpu" | digest)" >> "$out/programs.tsv"
done

# The checks.
if [ "$quick" = 0 ]; then
  printf 'check\theld\tcounted\tms\n' > "$out/checks.tsv"
  t=$(date +%s%N); tests=$(cargo test --release --offline 2>&1 || true); took=$(ms "$t")
  passed=$(echo "$tests" | sed -n 's/^test result: \(ok\|FAILED\)\. \([0-9]*\) passed.*/\2/p' | head -1)
  echo "$tests" | grep -q '^test result: ok' && held=yes || held=no
  printf 'cargo test\t%s\t%s tests\t%s\n' "$held" "${passed:-0}" "$took" >> "$out/checks.tsv"
  t=$(date +%s%N); "$bin" --rules < /dev/null > /dev/null 2>&1 && held=yes || held=no
  printf -- '--rules\t%s\t\t%s\n' "$held" "$(ms "$t")" >> "$out/checks.tsv"
  t=$(date +%s%N); edges=$("$bin" --edges --census 2> /dev/null) && held=yes || held=no; took=$(ms "$t")
  printf -- '--edges\t%s\t%s operations by chip\t%s\n' "$held" "$(echo "$edges" | where held '^yes$')" "$took" >> "$out/checks.tsv"
  if [ "$pictures" = 0 ]; then
    t=$(date +%s%N); frames=$("$bin" --window-check --size 48 --census 2> /dev/null) && drew=yes || drew=no; took=$(ms "$t")
    all=$(echo "$frames" | where maze '^[0-9]+$'); good=$(echo "$frames" | keep maze '^[0-9]+$' | where held '^yes$')
    [ "$drew" = yes ] && [ "$all" -gt 0 ] && held=yes || held=no
    printf -- '--window-check\t%s\t%s of %s frames\t%s\n' "$held" "$good" "$all" "$took" >> "$out/checks.tsv"
  fi
  # Every walk on the 5800, bit for bit with the reference.
  if [ "$on_cpu" = 1 ]; then
    t=$(date +%s%N); good=0; drawn=$(mktemp -d)
    for m in $(seq 1 "$mazes"); do
      for w in $(seq 1 "$weaves"); do
        [ "$("$bin" --maze "$m" --weave "$w" --picture "$drawn/p.ppm" --size 64 --device 5800 --census 2> /dev/null | where 'bit for bit' '^yes$')" = 1 ] && good=$((good + 1))
      done
    done
    rm -rf "$drawn"; all=$((mazes * weaves)); [ "$good" = "$all" ] && held=yes || held=no
    printf 'the gallery on the 5800\t%s\t%s of %s walks bit for bit\t%s\n' "$held" "$good" "$all" "$(ms "$t")" >> "$out/checks.tsv"
  fi
  # The grinder by maud's eye: what it shows after the eye's step, by the 8th frame at 60 a second.
  if [ "$grind" = 1 ]; then
    t=$(date +%s%N); "$bin" --grind-check --size 512 --weave leap --census > "$out/grind.tsv" 2> /dev/null || true; took=$(ms "$t")
    rows=$(where settles '^yes$' < "$out/grind.tsv"); apart=$(where settles '^no$' < "$out/grind.tsv")
    [ "$rows" -gt 0 ] && [ "$apart" = 0 ] && held=yes || held=no
    printf 'the grinder settles to the walk drawn whole\t%s\t%s walks by budget measured\t%s\n' "$held" "$rows" "$took" >> "$out/checks.tsv"
  fi
  # A rule that does not stand is to be found not to stand.
  t=$(date +%s%N); "$bin" --rules < "$root/BAG/wrong.bang" > /dev/null 2>&1 && held=no || held=yes
  printf -- '--rules refuses BAG/wrong.bang\t%s\t\t%s\n' "$held" "$(ms "$t")" >> "$out/checks.tsv"
  # The book's first picture, on both chips, to the byte.
  looks=$(mktemp -d); t=$(date +%s%N)
  "$bin" --device 5800 --picture "$looks/cpu.ppm" --size 64 < "$root/BAG/look.bang" > /dev/null 2>&1 || true
  "$bin" --device 3080 --picture "$looks/card.ppm" --size 64 < "$root/BAG/look.bang" > /dev/null 2>&1 || true
  [ -f "$looks/cpu.ppm" ] && [ -f "$looks/card.ppm" ] && cmp -s "$looks/cpu.ppm" "$looks/card.ppm" && held=yes || held=no
  printf 'look.bang on both chips\t%s\t\t%s\n' "$held" "$(ms "$t")" >> "$out/checks.tsv"; rm -rf "$looks"
fi

# The gems: the five walks raced, their gems continued on both chips, so the race runs each as its gem says.
if [ "$gems" = 1 ]; then
  for mw in 4/1 9/1 14/3 17/1 19/1; do
    for device in 5800 3080; do
      "$bin" --maze "${mw%/*}" --weave "${mw#*/}" --gem --device "$device" > /dev/null 2>&1 || echo "census: no gem for $mw on the $device" >&2
    done
  done
fi

# The gallery's singularities, found while writing: each wall's singular points proved, each room's breaks boxed.
"$bin" --singularities > "$out/singularities.tsv" 2>/dev/null || true

# The gems as they stand, after any were continued: each its standing, how far searched, its best.
"$bin" --gems 2>/dev/null | grep -v '^#' > "$out/gems.tsv" || true

# The race: five walks, a cube, the 3-torus, a ball under a floor by chords, the Well, the Well of Doors, run each
# way they can be.
if [ "$pictures" = 1 ]; then
  printf 'maze\tweave\tpath\tmake ms\tpoints\trun ms\tkernel ms\tns a point\tmoving ms\n' > "$out/race.tsv"
  for mw in 4/1 9/1 14/3 17/1 19/1; do
    "$bin" --maze "${mw%/*}" --weave "${mw#*/}" --race 2>/dev/null | tail -n +2 | sed "s|^|${mw%/*}\t${mw#*/}\t|" >> "$out/race.tsv" || true
  done
fi

# The pictures: every walk on the card and by the reference, from one --window-check.
if [ "$pictures" = 1 ]; then
  frames=$(mktemp -d)
  t=$(date +%s%N); drawn=$("$bin" --window-check --size 64 --frames "$frames" --census 2> /dev/null) && drew=yes || drew=no; took=$(ms "$t")
  printf 'maze\tweave\tcard\treference\n' > "$out/pictures.tsv"
  for m in $(seq 1 "$mazes"); do
    for w in $(seq 1 "$weaves"); do
      card="$frames/$m-$w-card.ppm"; ref="$frames/$m-$w-reference.ppm"
      c=$([ -f "$card" ] && digest < "$card" || echo "not drawn"); r=$([ -f "$ref" ] && digest < "$ref" || echo "not drawn")
      printf '%s\t%s\t%s\t%s\n' "$m" "$w" "$c" "$r" >> "$out/pictures.tsv"
    done
  done
  # Against another census, every picture that moved and is not a sentinel (laid beside what it was, below): the
  # card's frame beside the reference's, as a PNG in moved/, for the eye. Then is kept as a digest only.
  if [ -n "$against" ] && [ -f "$here/records/$against/pictures.tsv" ]; then
    awk -F'\t' 'NR==FNR { then[$1"/"$2] = $3"/"$4; next } FNR > 1 && ($1"/"$2) in then && then[$1"/"$2] != $3"/"$4 { print $1, $2 }' \
      "$here/records/$against/pictures.tsv" "$out/pictures.tsv" | while read -r m w; do
      title=$(named "$m")
      grep -qxF "$title" "$here/SENTINELS" && [ "$w" = 1 ] && continue
      mkdir -p "$out/moved"
      magick "$frames/$m-$w-card.ppm" "$frames/$m-$w-reference.ppm" +append -scale 300% -strip \
        -define png:exclude-chunks=date,time "$out/moved/$m-$w-card-and-reference.png" 2>/dev/null || true
    done
  fi
  mkdir -p "$out/sentinels"
  echo "$gallery" | awk -F'\t' '$1 == "maze" { print $2 "\t" $3 }' | while IFS=$'\t' read -r m title; do
    if grep -qxF "$title" "$here/SENTINELS"; then
      slug=$(echo "$title" | tr 'A-Z ' 'a-z-' | tr -cd 'a-z0-9-')
      [ -f "$frames/$m-1-card.ppm" ] && magick "$frames/$m-1-card.ppm" -strip -define png:exclude-chunks=date,time "$out/sentinels/$slug.png"
    fi
  done
  # Against another census, every sentinel that moved, laid beside what it was (then, now), in moved/, for her eye.
  if [ -n "$against" ] && [ -d "$here/records/$against/sentinels" ]; then
    for now in "$out"/sentinels/*.png; do
      then="$here/records/$against/sentinels/$(basename "$now")"
      [ -f "$then" ] && ! cmp -s "$then" "$now" || continue
      mkdir -p "$out/moved"
      magick "$then" "$now" +append -scale 300% "$out/moved/$(basename "$now")" 2>/dev/null || true
    done
  fi
  if [ "$quick" = 0 ]; then
    all=$(echo "$drawn" | where maze '^[0-9]+$'); good=$(echo "$drawn" | keep maze '^[0-9]+$' | where held '^yes$')
    [ "$drew" = yes ] && [ "$all" -gt 0 ] && held=yes || held=no
    printf -- '--window-check\t%s\t%s of %s frames\t%s\n' "$held" "$good" "$all" "$took" >> "$out/checks.tsv"
  fi
  rm -rf "$frames"
fi

# Said, and compared, as the gate says its own.
said=(--gate-summary-to-bangex-md "$name")
if [ -n "$against" ]; then
  [ -d "$here/records/$against" ] || { echo "census: no census is kept as $against (TOOLS/census/records/)" >&2; exit 1; }
  said+=(--against "$against")
fi
"$bin" "${said[@]}" > "$out/CENSUS.bangex.md" 2>/dev/null || true
if [ "$temp" = 1 ]; then
  cat "$out/CENSUS.bangex.md"
  if [ -d "$out/moved" ]; then
    kept=$(mktemp -d); mv "$out/moved" "$kept/"; echo; echo "The moved sentinels, side by side: $kept/moved/"
  fi
  rm -rf "$out"
else
  echo "$out/CENSUS.bangex.md"
fi
