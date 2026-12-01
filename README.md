# wildbang

A maze of non-Euclidean rooms you can fly through, and the small compiler stack that draws it. Written by maud
and Claude in November 2026, for one machine. It is an alpha.

![flying through one of the mazes](wildbang-demo.webp)

<ins>🎀maud-edit</ins>: **🔥🔥🔥yooo 100% hands-free vibing!!! zero manual code review (((TL;DR no cap)))!!!! absolut banger guarantee!!🔥🔥🔥 83**

**Start here:** [the book, as a PDF, with maud's notes in the margins](Bangeology---PREPRINT---maud-annotated.pdf).
If GitHub will not show it in the page, use the download button.

<ins>🎀maud-edit</ins>: *Uhhh thats a 'shrunk' version and a bit pixely, dl highres pdf here: [HiGHRESOLUTiON PDF](https://github.com/maud-person/wildbang/blob/17359e09af2ed030f20525bf4f232dd44d5d4048/Bangeology---PREPRINT---maud-annotated.pdf) .. only problem with this is stale keybind note..** PS: u can tell where i stopped reading it because the annotations stop there.. zzzZZZZzzZZZzz i mean does the slop ever end???

## Quickstart

```sh
cargo run --release
```

1. A window opens inside a maze.
2. Fly with `W` `A` `S` `D`; click in the window to look around with the mouse.
3. Press `>` to change maze. `Esc` quits.

**Sorry in advance.** This has only ever run on our one rig, a Ryzen 7 5800X and an RTX 3080, and parts of it are
fitted to that rig more tightly than they should be. If it does not build or run for you, that is our fault, not
yours: ask your coding agent to bang on whatever is too specific to our machine (`src/device/` is where most of it
lives).

## MOTiVATiON 🍰

🎀TRUST🎀. legit banger of a drop. it like... uhh.. partial evaluation???? it's gigamaxx brainiac genius i swear.

i mean, i can't say i designed it... but i used big compsci words while prompting!! it's prolly genius. like, 50/50 Scheme + Rust, it's gotta be..!! i mean it's kinda hard to explain but the writer representation of symbolic expressions evaluates to a compiled register machine... hello??? WHY DIDNT I THINK OF THAT?!??!? anyways u prolly cant even run it, its so tailored to my lovely lil puter of a rig... so just ask ur clanker to bang on it until it works on ur machine if u *rly wana run it*...

## Making sense of it

Nobody is likely to make sense of the source by reading it cold. The prose is terse and odd on purpose, and the
tree was built with a coding agent, for reading with one. Open it with a coding agent (Claude Code, say), point it
at `BOOK/D-contributing.bangex.md`, and ask it things. In the window, `F1` goes round its other modes: an index of pages (`Enter` reads one, the book among
them), a REPL, and back to flying. `cargo run --release -- --help` lists every argument, and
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
