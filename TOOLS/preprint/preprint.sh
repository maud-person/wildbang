#!/bin/sh
# A page, or the book, as a PDF to send: drawn by wildbang's own reader, cut into sheets where the page is bare.
#   TOOLS/preprint/preprint.sh [PAGE.bangex.md] [OUT.pdf]      (the book, to PREPRINT.pdf, unless said)
# Needs a release build, Python 3 and ImageMagick (magick).
set -eu
cd "$(dirname "$0")/../.."
page="${1:-BOOK.bangex.md}"
out="${2:-PREPRINT.pdf}"
bin="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/release/wildbang"
cargo build --release -q
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
"$bin" --read "$page" --picture "$work/page.ppm" | tail -1
sheets="$(python3 -I TOOLS/preprint/pages.py "$work/page.ppm" "$work")"
magick "$work"/sheet-*.ppm -units PixelsPerInch -density 96 -compress Zip "$out"
echo "$out: $sheets sheets"
