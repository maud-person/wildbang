# wildbang

A maze of non-Euclidean rooms you can fly through, and the small compiler stack that draws it. Written by maud
and Claude in November 2026, for one machine. It is an alpha.

**Start here:** [the book, as a PDF, with maud's notes in the margins](Bangeology---PREPRINT---maud-annotated.pdf).
If GitHub will not show it in the page, use the download button.

## Quickstart

```sh
cargo run --release
```

1. A window opens on the book. Press `§` (the key under `Esc`) until the page is gone and you are inside a maze.
2. Press `>` to change maze.
3. Fly with `W` `A` `S` `D`; click in the window to look around with the mouse. `Esc` quits.

**Sorry in advance.** This has only ever run on our one rig, a Ryzen 7 5800X and an RTX 3080, and parts of it are
fitted to that rig more tightly than they should be. If it does not build or run for you, that is our fault, not
yours: ask your coding agent to bang on whatever is too specific to our machine (`src/device/` is where most of it
lives).

## Making sense of it

Nobody is likely to make sense of the source by reading it cold. The prose is terse and odd on purpose, and the
tree was built with a coding agent, for reading with one. Open it with a coding agent (Claude Code, say), point it
at `BOOK/D-contributing.bangex.md`, and ask it things. `cargo run --release -- --help` lists every argument, and
`cargo run --release -- --evaluate BOOK.bangex.md` writes the book out as plain text with every answer filled in.

## The gate, and a baseline for your machine

Every change is held to a recorded baseline: each walk's compiled form and each picture, to the byte
(`TOOLS/INDEX.md` says how). The baseline here is our machine's, and pictures drawn on another card may differ by
a rounding, so take your own first:

```sh
TOOLS/census/census.sh --as BASELINE --pictures    # needs Python 3, git, sha256sum, ImageMagick and
                                                   # rust-code-analysis-cli (cargo install rust-code-analysis-cli)
TOOLS/gate/gate.sh                                 # after every edit
TOOLS/gate/gate.sh --slice                         # before a commit
```

## What is not here

`references/`, the shelf of manuals, papers and scanned books the text cites (`references/NOTE.md` lists it); the
two earlier wildbangs the book talks about; and the git history before this copy.

## Licence

None yet: all rights reserved for now. `vendor/latex-rust` and `fonts/lm` are other people's work and carry
their own licences beside them.
