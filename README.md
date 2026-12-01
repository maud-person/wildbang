# wildbang

A maze of non-Euclidean rooms you can fly through, and the small compiler stack that draws it. A room is a
sentence of polynomial inequalities; rooms are glued into mazes by charts that are proved before they are walked;
light goes straight or bends by a Hamiltonian said once. Everything is written in a tiny Lisp, bangscript, and
compiled as it is read into machine code for the CPU and a shader for the card.

Written by maud and Claude in November 2026, for one machine: a Ryzen 7 5800X and an RTX 3080. It is an alpha.

**Be warned.** Nobody is likely to make sense of this by reading the source cold. The prose is terse and odd on
purpose, and the tree was built with a coding agent, for reading with one. The way in is: open it with a coding
agent (Claude Code, say), point it at `BOOK/D-contributing.bangex.md`, and ask it things.

## Run it

Needs Rust (1.100 or newer), an x86-64 CPU with AVX2 and FMA, and a card with Vulkan. Other machines are untested.

**Sorry in advance.** This was only ever run on our one rig, and some of it is fitted to that rig more tightly
than it should be: the CPU's kernels are hand-encoded AVX, the two device models are named for a 5800X and a
3080, the card's rounding was measured on that card, and thread counts and timings assume it. If it does not
build or run for you, that is our fault and not yours. Ask your agent to bang on whatever is too specific to our
machine (`src/device/` is where most of it lives), and tell us what it found.

```sh
cargo run --release                 # the window, reading the book
cargo run --release -- --window --maze 9      # straight into a maze (1 to 35)
cargo run --release -- --maze list            # the gallery, and the ways of walking it
cargo run --release -- --help                 # everything else
```

In the window, `§` cycles four modes; `Esc` quits.

| mode | keys |
|---|---|
| index | `j` `k` pick a page, `Enter` reads it |
| read | `h` `j` `k` `l` move, `PageUp` `PageDown`, `Home` `End`, wheel zooms, right button drags |
| REPL | type bangscript, a line at a time |
| fly | `W` `A` `S` `D`, `Space` up, `Ctrl` down, click to look with the mouse, `<` `>` change maze, `Tab` changes the way of walking |

## Read the book without the window

```sh
cargo run --release -- --evaluate BOOK.bangex.md   # writes EVALUATED-BOOK.bangex.md: plain text, every answer filled in
TOOLS/preprint/preprint.sh                         # writes PREPRINT.pdf (needs Python 3 and ImageMagick)
```

Each chapter is told three ways: the history of its mathematics, a log from inside the spaces, and the stack.

`Bangeology---PREPRINT---maud-annotated.pdf` is the alpha preprint as drawn on 1 December 2026, with maud's
notes on it: the quickest way to see what the book looks like before building anything.

## The gate, and a baseline for your machine

Every change is held to a recorded baseline: each walk's compiled form and each picture, to the byte
(`TOOLS/INDEX.md` says how). The baseline in this repository is the author's machine's. Pictures drawn on another
card may differ by a rounding, so take your own first:

```sh
TOOLS/census/census.sh --as BASELINE --pictures    # a few minutes; needs Python 3, git, sha256sum, ImageMagick,
                                                   # and rust-code-analysis-cli (cargo install rust-code-analysis-cli)
TOOLS/gate/gate.sh                                 # then, after every edit: tests and digests, about a minute
TOOLS/gate/gate.sh --slice                         # before a commit: every walk drawn and compared
```

## What is not here

`references/`, the shelf of manuals, papers and scanned books the text cites, is not published
(`references/NOTE.md` lists it). Nor are the two earlier wildbangs the book talks about, nor the git history.

## Licence

None yet: all rights reserved for now. `vendor/latex-rust` and `fonts/lm` are other people's work and carry
their own licences beside them.
