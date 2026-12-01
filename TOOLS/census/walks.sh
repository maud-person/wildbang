#!/usr/bin/env bash
# Every walk at once, as the census keeps it: wildbang asked of all of them in one run (`--maze all`: the gallery read
# and proved once, each walk lowered once, the walks shared among the machine's threads), and a table made of what
# it says, a row a walk in order, its maze and weave by their places from 1. Asked for census, the census's own columns
# (`--census`); for arrows, `digest`, the digest of its three arrows' graphs, and for drawn, `drawn`, of its drawn
# arrow's (`Arrow::graph`: what is computed, whatever order its line says it in), each the first line of what a lone
# `--maze M --weave W --arrows` (or --drawn) says. A walk refused has
# `refused` for its digest. What the census keeps and the gate holds to.
#
#   TOOLS/census/walks.sh BIN census arrows drawn
#   TOOLS/census/walks.sh BIN arrows
set -euo pipefail
bin=$1; shift; asked=("$@")
split=$(mktemp -d); trap 'rm -rf "$split"' EXIT
# The census's names into a file, and each thing asked of each walk into its own, named by maze, weave and what.
"$bin" --maze all "${asked[@]/#/--}" | awk -v d="$split" -F'\t' '
  /^head\t/ { sub(/^head\t/, ""); print > (d "/head"); close(d "/head"); next }
  /^walk\t/ { if (f) close(f); f = d "/" $2 "-" $3 "-" $4; printf "" > f; next }
  { print > f }'
head=(maze weave)
for what in "${asked[@]}"; do
  case "$what" in census) head+=("$(cat "$split/head")") ;; arrows) head+=(digest) ;; drawn) head+=(drawn) ;; esac
done
(IFS=$'\t'; echo "${head[*]}")
for walk in $(ls "$split" | sed -n 's/^\([0-9]*-[0-9]*\)-.*/\1/p' | sort -u | sort -t- -k1,1n -k2,2n); do
  row=("${walk%-*}" "${walk#*-}")
  for what in "${asked[@]}"; do
    f="$split/$walk-$what"
    case "$what" in
      census) row+=("$(cat "$f")") ;;
      *) if head -c 8 "$f" | grep -q $'^refused\t'; then row+=(refused); else row+=("$(sed -n '1s/^graph //p' "$f")"); fi ;;
    esac
  done
  (IFS=$'\t'; echo "${row[*]}")
done
