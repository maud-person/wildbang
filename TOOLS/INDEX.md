# TOOLS

Scripts and small tools that serve the project and are not part of the program.

## Contributing

- Put each script or tool under its own directory: `TOOLS/{dir-name}/`. Nothing but this index sits in the root.
- Then add its entry below, under `## Entries`:
  - a heading, `### {dir-name} :: a simple descriptive name`;
  - one short paragraph on what it does, what it needs, and what it prints;
  - a code block or a list of the common ways to call it.
- Keep the entry true: when a tool changes, change its entry in the same commit. When a tool goes, its entry goes.

## Entries

### cuda-attributes :: every device attribute the CUDA driver reports

Asks the CUDA driver about the card: its name, its total memory, and every `CU_DEVICE_ATTRIBUTE_*` that
`/opt/cuda/include/cuda.h` names (multiprocessors, warp size, registers, shared memory, L2 cache, clocks and
the rest). Needs Python 3 and `libcuda.so.1`, and nothing else. Prints a row for each attribute: its number,
its name, its value, and the header's own line about it. The model in `src/device/3080/mod.rs` was read from this.

```sh
# every attribute
python3 -I TOOLS/cuda-attributes/cuda_attributes.py

# the ones about a multiprocessor
python3 -I TOOLS/cuda-attributes/cuda_attributes.py | grep -i multiprocessor
```

### census :: everything a pass is held to and judged by, kept as a baseline

Takes a census of the working tree: when and at which commit, the compiler, the CPU, the card and its driver;
coalesce's summary of the Rust; each file of `BAG/` (lines, lines said, names); every maze of the gallery by every
weave, as wildbang keeps it (`--census`: written or refused and why, its arrows' sizes, how many steps its rays take,
what its lanes pay running together, and a digest of what is written for each chip at the default tuning), with a
digest of its three arrows as their lines, from `--arrows`, and of its drawn arrow whole and folded, from `--drawn`:
every walk at once, each lowered once, on every thread (`census/walks.sh`, `--maze all`), each digest byte for byte
what a lone `--maze M --weave W` says; each BAG program's kernel for each chip, as a
digest; and the checks (`cargo test`, `--rules`, `--edges`, `--window-check`), whether each held and how long it
took. With `--pictures` it draws the gallery too, 64 points a side on the card and by the reference, and keeps each
picture's digest: every walk, the window's frame on the card and the reference, from one `--window-check
--frames` (half a minute); and the sentinels, the rooms maud's eye blessed (`census/SENTINELS`), kept as PNGs, laid
side by side where they move. It writes `CENSUS.bangex.md` beside its tables in `census/records/<name>/`, kept
in git, said by wildbang as the gate's own page is (`--gate-summary-to-bangex-md`); against another census it says
what changed: which walks' arrows, which pictures, the kernels, the Rust,
the checks, and whether anything that turns an arrow into a picture changed between the two commits. Where nothing
did, a walk whose arrows' digest is the same draws the same picture, and the gate need draw only the walks that
moved. Nothing of it is read back from wildbang's prose: what it keeps of a walk and of each check is what wildbang gives
as the census keeps it (`--census`), its names first, and the census counts rows by their columns' names. `BASELINE` is the first in that form, taken 2026-11-24. Needs Python 3 (BAG's counting), `git`,
`sha256sum`, `magick`, and coalesce.

```sh
# a quick census of the work in hand against the baseline: the arrows, BAG and the kernels, in seconds
TOOLS/census/census.sh --temp --quick --against BASELINE

# the whole, kept under a name, pictures and all
TOOLS/census/census.sh --as BASELINE --pictures
```

### gate :: one command, a verdict and an exit code, at the depth a moment wants

The census is the record; the gate is the verdict. `--edit` (the default, about ten seconds past the build): the
tests, `--rules` and `BAG/wrong.bang` refused, `look.bang` on both chips to the byte, `--edges`, and every walk's three
arrows and every BAG program's kernels against the baseline's digests, told where they moved. `--slice` (about a
minute): a census of the tree with every picture, kept as `census/records/GATE` (not in git), held to the baseline,
and `GATE.bangex.md` written from it (`--gate-summary-to-bangex-md GATE --against BASELINE`): the verdict first,
and kept as rows too, a finding a row (`census/records/GATE/verdict.tsv`, `--census`), from which the gate says it;
tables, then, now and the change, of the checks, the walks and what moved, the Rust and BAG; the gallery in
mathematics; and two appendices, the commit the tree stands on with its message, and the edits since it, file by
file and the diff. `--pass`: as `--slice`, and where it holds, the census kept as the new `BASELINE`. What fails: a
test or a check; `wrong.bang` accepted; a walk gone or refused; a drawn arrow or a picture that moved and was not said
to. A slice that means pictures to move says so, `--expect 17/5,9` (maze/weave, a maze, or `all`), and they are told
instead; every picture that moved is kept as a PNG beside the reference's, a sentinel beside what it was, in
`census/records/GATE/moved/`.

```sh
# every edit
TOOLS/gate/gate.sh
# a slice's verified point, saying the walks it means to move
TOOLS/gate/gate.sh --slice --expect 17/5
# a pass: the census kept as the new BASELINE
TOOLS/gate/gate.sh --pass
```

### coalesce :: the source measured, and how far it has come

Measures `src/` at one moment with `rust-code-analysis-cli` (in `~/.cargo/bin`), and writes beside the run two
files: `OVERVIEW.md`, the largest and most tangled files and functions, the tests (functions in a `#[cfg(test)]`
module) apart; and `SUMMARY.md`, the main stats (lines, code, comments, functions, closures, cyclomatic and
cognitive complexity, files, the tests' functions and lines, the house marks `[adhoc]`, `[domain]`, `[junction]`)
beside another run's and the change. Against `BASELINE` (kept, measured at `b52a95c`, after the finishing pass) it
says how far the source has come; against a commit, what a step did. A run keeps its two files, its marks, where
its tests lie, and the commit it measured; the analyser's per-file reports are left out of git and measured again
from that commit when wanted. Needs Python 3 and `git`. Ported from the last tree's `COALESCE/` at maud's asking,
for a tree with directories under `src/`.

```sh
# what the uncommitted change does, nothing kept
TOOLS/coalesce/measure.sh --temp --against HEAD

# how far we have come since the baseline, the run kept
TOOLS/coalesce/measure.sh --summary

# the trouble makers now
TOOLS/coalesce/measure.sh --temp --overview

# a new baseline, after a stretch of work maud calls stable
TOOLS/coalesce/measure.sh --as BASELINE
```

### disassemble :: a kernel as its chip runs it

Shows the instructions a program's kernel comes to on the 5800: the ones our compiler wrote, read back from its
bytes by `objdump`. Needs `cargo`, `xxd` and `objdump`. Takes the device and then anything `wildbang` takes.
The card's kernel is WGSL now, compiled by its driver through wgpu, and what the driver makes of it is not to be
had that way; `wildbang --kernel --device 3080` prints the WGSL. (Until 2026-11-21 the card's kernel was PTX,
and this tool showed what `ptxas` made of it, with the registers live at each instruction.)

```sh
# the 5800's instructions for a program
TOOLS/disassemble/disassemble.sh 5800 "(lambda (a b c) (+ (* a b) c))"

# after the solver has been at it
TOOLS/disassemble/disassemble.sh 5800 "(lambda (a b c) (+ (* a b) c))" --minimize instructions

# a program from a file
TOOLS/disassemble/disassemble.sh 5800 < BAG/first.bang
```

### preprint :: the book as a PDF to send

Draws a page, the book unless another is said, by wildbang's own reader (`--read PAGE --picture`), one tall picture
800 points across, and cuts it into sheets of an A4's shape, each ended at a row that is bare paper all the way
across so that no line or picture is cut (`pages.py`); the sheets are gathered into a PDF. What a friend with no
window is sent. Needs a release build, Python 3 and ImageMagick. Prints where the PDF is and how many sheets. The
PDF is not kept in git. For reading as text instead, `wildbang --evaluate BOOK.bangex.md`.

```sh
# the book, to PREPRINT.pdf
TOOLS/preprint/preprint.sh

# one chapter, somewhere else
TOOLS/preprint/preprint.sh BOOK/4-spaces.bangex.md /tmp/spaces.pdf
```
