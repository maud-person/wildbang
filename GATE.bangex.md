% recipe: --gate-summary-to-bangex-md GATE --against BASELINE
% inputs: 660ff6894e29b280
% Written by wildbang --gate-summary-to-bangex-md GATE --against BASELINE, from TOOLS/census/records/GATE/.

\title{
# The gate's summary
}
\subtitle{the census GATE against BASELINE, at 1933c25, with changes not committed}
\author{wildbang, from \texttt{TOOLS/census/records/GATE}}
\date{2026-12-01}
\maketitle

\begin{abstract}
A census is everything a pass is held to, at one moment: the checks, every walk's arrows, every walk drawn. This one, GATE, holds 6 of its 6 checks, over 315 walks of 35 mazes by 9 ways of walking, against BASELINE. \textbf{The gate holds.} A baseline is not holy: a picture that moves may be a fix, and a slice that means one to says so, for maud's eye.
\end{abstract}

\section{
## The verdict
}

\begin{lemma}
The gate holds: every check holds, no walk is gone or refused, and nothing drawn moved that was not said to.
\end{lemma}

\section{
## What a pass is held to
}

Each check is a test or a reading, run on the tree as it is. What holds by construction is not held again by a check.

\begin{tabular}{lccrrr}
\hline
\textbf{check} & \textbf{held then} & \textbf{now} & \textbf{counted now} & \textbf{s then} & \textbf{s now} \\
\hline
cargo test & yes & yes & 23 tests & 32.4 & 48.8 \\
-{}-rules & yes & yes &  & 0.2 & 0.3 \\
-{}-edges & yes & yes & 22 operations by chip & 1.8 & 1.8 \\
-{}-rules refuses BAG/wrong.bang & yes & yes &  & 0.2 & 0.2 \\
look.bang on both chips & yes & yes &  & 0.2 & 0.2 \\
-{}-window-check & yes & yes & 315 of 315 frames & 5.9 & 11.4 \\
\hline
\end{tabular}

\section{
## The walks, and what moved
}

Every maze by every way of walking: its arrows as written, unrolled and folded as the 5800 is given them, and looped, as the card is; its rays' steps; and what moved, by four digests: the three arrows as said (a slice may move them and draw the same), the drawn arrow (what the 5800 is given; it moving is a change of meaning), what is written for each chip at the default tuning (the 5800's bytes, the 3080's WGSL), and the pictures, the card's and the reference's.

\begin{tabular}{lrrr}
\hline
\textbf{} & \textbf{then} & \textbf{now} & \textbf{change} \\
\hline
walks & 182 & 315 & +133 (+73.1\%) \\
operations in all, unrolled & 11,431,736 & 21,488,444 & +10,056,708 (+88.0\%) \\
once folded & 11,289,910 & 21,252,226 & +9,962,316 (+88.2\%) \\
looped & 99,341 & 197,775 & +98,434 (+99.1\%) \\
looped and folded, as the card is given & 92,347 & 184,925 & +92,578 (+100.3\%) \\
a ray's steps, on average over the walks & 14.81 & 12.71 & $-$2.10 ($-$14.2\%) \\
turns a warp pays a step, rows of 32 & 1.15 & 1.13 & $-$0.02 ($-$1.9\%) \\
in tiles of 8 by 4 & 1.06 & 1.05 & $-$0.01 ($-$1.2\%) \\
a 5800 group, runs of 8 & 1.05 & 1.04 & $-$0.01 ($-$0.8\%) \\
pictures drawn, both columns & 182 & 315 & +133 (+73.1\%) \\
pictures where the card gave the reference's bytes & 25 & 36 & +11 (+44.0\%) \\
three arrows moved &  & 0 &  \\
drawn arrows moved &  & 0 &  \\
kernels moved, either chip's &  & 0 &  \\
pictures moved &  & 0 &  \\
\hline
\end{tabular}

The BAG programs' kernels, each chip's, moved for none.

\section{
## The chips, raced
}

Five walks, each run every way it can be: \textbf{interpreted}, its text evaluated a point at a time with no arrow written, every turn of every ray taken; by the \textbf{reference}, the arrow run in f32 eight points at a time, a lane each, each ray kept at its end; and on each chip, its kernel made from the looped arrow and run over a picture of 256 by 256. \emph{made} is how long the path took to make (the arrows written; for a chip, the arrow folded and its kernel compiled); \emph{a point} is the time of the run, the kernel's own part on a chip, over its points; \emph{moving} is the time numbers took to reach the chip and come back. The interpreter and the reference run over fewer points, spread over the picture.

\begin{tabular}{llrrrrr}
\hline
\textbf{walk} & \textbf{path} & \textbf{made} & \textbf{a point} & \textbf{then} & \textbf{change} & \textbf{moving} \\
\hline
\textbf{inside a cube} & interpreted &  & 3.01 ms & 2.92 ms & --- &  \\
 & reference & 14.2 ms & 481.7 ns & 447.2 ns & 1.08 times slower &  \\
 & 5800 & 1.8 ms & 0.9 ns & 0.8 ns & 1.12 times slower & 0.02 ms \\
 & 3080 & 27.9 ms & 0.1 ns & 0.1 ns & --- & 0.31 ms \\
\textbf{a ball in a 3-torus} & interpreted &  & 66.62 ms & 65.30 ms & --- &  \\
 & reference & 25.4 ms & 8.9 µs & 9.0 µs & --- &  \\
 & 5800 & 2.2 ms & 9.4 ns & 9.7 ns & --- & 0.02 ms \\
 & 3080 & 52.3 ms & 0.7 ns & 0.7 ns & --- & 0.23 ms \\
\textbf{a ball under a floor, through a cone's patch of it} & interpreted &  & 258.56 ms & 260.93 ms & --- &  \\
 & reference & 31.7 ms & 24.5 µs & 23.6 µs & --- &  \\
 & 5800 & 2.5 ms & 11.3 ns & 10.7 ns & 1.06 times slower & 0.02 ms \\
 & 3080 & 77.5 ms & 0.9 ns & 0.9 ns & --- & 0.26 ms \\
\textbf{the Well beside a plain room} & interpreted &  & 121.79 ms & 121.55 ms & --- &  \\
 & reference & 114.1 ms & 27.2 µs & 25.9 µs & --- &  \\
 & 5800 & 3.0 ms & 32.9 ns & 35.6 ns & 1.08 times faster & 0.02 ms \\
 & 3080 & 82.5 ms & 4.9 ns & 4.9 ns & --- & 0.22 ms \\
\textbf{the Well of Doors} & interpreted &  & 773.96 ms & 763.76 ms & --- &  \\
 & reference & 108.4 ms & 107.5 µs & 105.9 µs & --- &  \\
 & 5800 & 2.8 ms & 96.1 ns & 96.6 ns & --- & 0.02 ms \\
 & 3080 & 80.9 ms & 13.0 ns & 13.0 ns & --- & 1.37 ms \\
\hline
\end{tabular}

\section{
## The grinder, by maud's eye
}

The grinder draws without frames: each pixel's walk is kept on the card and taken a few turns further each frame, a pixel holding its last colour until its new ray has ended. It is measured as maud's eye reads it: at 60 frames a second the eye reads 8 frames as one picture, so it is enough that 75\% of the pixels are within 8/255 of the truth over any 8 frames. Two ways: the eye's step (settled, then a fiftieth of a unit on; the share by the 8th frame, and frames until 75\%), and a flight, as the eye flies in cruise (two seconds of a step forward and a turn each frame, each frame held to the walk drawn whole from its eye; the share over the flight, and over its worst 8 frames running). It holds where both keep 75\%, each frame within a sixtieth of a second. At 512 by 512, the plain look, the grinder streaming; \emph{a frame} is how long a frame of the grinder took, \emph{whole} a frame of the walk drawn whole.

This census did not measure the grinder; a pass does. These are of BASELINE, at f70f821, 2026-11-26.

\begin{tabular}{lrrrrrrrc}
\hline
\textbf{maze} & \textbf{turns} & \textbf{a frame} & \textbf{step: by the 8th} & \textbf{to 75\%} & \textbf{flight} & \textbf{worst 8} & \textbf{whole} & \textbf{holds} \\
\hline
inside a cube & 2 & 0.186 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.099 ms & yes \\
inside a cube & 8 & 0.185 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.099 ms & yes \\
inside a cube & 32 & 0.186 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.099 ms & yes \\
inside a cube & 32p & 0.678 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.099 ms & yes \\
a ball in a 3-torus & 2 & 1.149 ms & 99.4\% & 1 & 42.5\% & 33.5\% & 0.848 ms & no \\
a ball in a 3-torus & 8 & 1.118 ms & 100.0\% & 1 & 76.6\% & 72.1\% & 0.848 ms & no \\
a ball in a 3-torus & 32 & 1.163 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.848 ms & yes \\
a ball in a 3-torus & 32p & 1.361 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.848 ms & yes \\
a ball under a floor, through a cone's patch of it & 2 & 1.138 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.570 ms & yes \\
a ball under a floor, through a cone's patch of it & 8 & 1.355 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.570 ms & yes \\
a ball under a floor, through a cone's patch of it & 32 & 1.093 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.570 ms & yes \\
a ball under a floor, through a cone's patch of it & 32p & 1.107 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 0.570 ms & yes \\
the Well beside a plain room & 2 & 1.127 ms & 87.8\% & 1 & 46.0\% & 40.5\% & 4.292 ms & no \\
the Well beside a plain room & 8 & 0.654 ms & 98.9\% & 1 & 67.0\% & 62.1\% & 4.292 ms & no \\
the Well beside a plain room & 32 & 1.077 ms & 100.0\% & 1 & 90.7\% & 88.0\% & 4.292 ms & yes \\
the Well beside a plain room & 256p & 1.512 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 4.292 ms & yes \\
the Well of Doors & 2 & 0.370 ms & 54.2\% & 30 & 11.3\% & 3.5\% & 3.126 ms & no \\
the Well of Doors & 8 & 0.303 ms & 77.5\% & 8 & 24.3\% & 11.3\% & 3.126 ms & no \\
the Well of Doors & 32 & 0.661 ms & 100.0\% & 2 & 50.1\% & 30.6\% & 3.126 ms & no \\
the Well of Doors & 256p & 1.742 ms & 100.0\% & 1 & 100.0\% & 100.0\% & 3.126 ms & yes \\
\hline
\end{tabular}

Of these walks at every budget, 13 of 20 hold by maud's eye.

\section{
## The gems
}

A gem is what a search of a chip's knobs found for a walk on this machine (\emph{BAG/GEMS/}): every point tried kept with its time, each held to the default's bits, the best few timed again. A walk's pictures and races take their gem. It is found by what it depends on, the walk's arrow as the chip is given it, the chip, the machine and the threads; a knob it never tried is at its default there, so a knob added leaves it good, and \emph{--gem} continues it, the neighbourhood of its best first. One whose walk's arrow moved is stale: its walk takes the default until it is searched again, from its best. \emph{--gems} lists them; \emph{--mine} spends a budget on the stale and the partial.

\begin{tabular}{lllrlrrr}
\hline
\textbf{walk} & \textbf{chip} & \textbf{standing} & \textbf{searched} & \textbf{best} & \textbf{a point} & \textbf{gain then} & \textbf{gain now} \\
\hline
a ball in a 3-torus by leap & 3080 & current & 28 of 28 & branch=1,tiles=1,rooms=0 & 0.6 ns & 1.00 & 1.00 \\
a ball in a 3-torus by leap & 5800 & current & 1440 of 1440 & groups=1,batch=64,skip=8,tiles=1,inplace=1,rooms=1 & 8.2 ns & 1.16 & 1.16 \\
a ball under a floor, through a cone's patch of it by chord & 3080 & current & 28 of 28 & branch=8,tiles=0,rooms=1 & 0.8 ns & 1.00 & 1.00 \\
a ball under a floor, through a cone's patch of it by chord & 5800 & current & 1440 of 1440 & groups=1,batch=256,skip=8,tiles=1,inplace=1,rooms=0 & 9.0 ns & 1.06 & 1.06 \\
a crate thrown from one room into the next by leap & 3080 & current & 28 of 28 & branch=8,tiles=0,rooms=0 & 0.3 ns & 1.00 & 1.00 \\
a crate thrown from one room into the next by leap & 5800 & current & 1440 of 1440 & groups=1,batch=128,skip=8,tiles=1,inplace=1,rooms=1 & 3.0 ns & 1.20 & 1.20 \\
a crate thrown round a ring by leap & 3080 & current & 28 of 28 & branch=32,tiles=0,rooms=1 & 0.4 ns & 1.25 & 1.25 \\
a crate thrown round a ring by leap & 5800 & current & 1440 of 1440 & groups=1,batch=128,skip=8,tiles=1,inplace=2,rooms=1 & 4.5 ns & 1.09 & 1.09 \\
inside a cube by leap & 3080 & current & 28 of 28 & branch=16,tiles=0,rooms=0 & 0.1 ns & 1.00 & 1.00 \\
inside a cube by leap & 5800 & current & 1440 of 1440 & groups=1,batch=512,skip=128,tiles=1,inplace=1,rooms=1 & 0.7 ns & 1.43 & 1.43 \\
the Well beside a plain room by leap & 3080 & current & 28 of 28 & branch=8,tiles=1,rooms=0 & 4.2 ns & 1.12 & 1.12 \\
the Well beside a plain room by leap & 5800 & current & 1440 of 1440 & groups=1,batch=64,skip=32,tiles=1,inplace=1,rooms=0 & 26.5 ns & 1.11 & 1.11 \\
the Well of Doors by leap & 3080 & current & 28 of 28 & branch=8,tiles=0,rooms=1 & 11.4 ns & 1.00 & 1.00 \\
the Well of Doors by leap & 5800 & current & 1440 of 1440 & groups=1,batch=64,skip=16,tiles=1,inplace=1,rooms=1 & 95.8 ns & 1.05 & 1.05 \\
\hline
\end{tabular}

Of 14 gems, 14 are current (0 searched in part), 0 stale, 0 gone, and 0 of another machine. The gain is how much faster than the default the best is, timed best of seven.

\section{
## Singularities
}

Where a maze is proved to break, found while writing (\emph{BAG/singular.bang}, \emph{--singularities}). A wall's \emph{singular points}, where it and every slope of it are nothing, so that the way it faces is no number: each proved by Krawczyk's step on intervals, in a box that holds exactly one point where the wall's slope is nothing, and said exactly where the simplest point in that box is one, checked in fractions. And where a room's Hamiltonian may break, as boxes: a string is a curve, not a point. These are what the walk lights as danger.

And the walk's own arithmetic. A \emph{hair}, 1/4096, is a length: how far behind a ray a surface it is leaving may be and still be met, and how far back along itself a ray is asked whether it comes through a door's patch. It is enough where f32 puts the point a step comes to within a hair of where the step says, and that is proved, by Erring's bound of the point, all within 128 of the middle each way (\emph{BAG/steppers.bang}). Past 2048 the gap between neighbouring f32s is itself a hair, and it is not; between the two nothing is proved. What a step's length is off by is not in it: where a ray grazes a surface a root's error has no bound, and no hair is proved there.

\begin{tabular}{llllr}
\hline
\textbf{maze} & \textbf{room} & \textbf{singularity} & \textbf{proved} & \textbf{where} \\
\hline
5, a hyperboloid's throat & throat & sought only within this box: the room has no end & no & [-64.0000, 64.0000] × [-64.0000, 64.0000] × [-64.0000, 64.0000] \\
6, under a saddle & under & sought only within this box: the room has no end & no & [-64.0000, 64.0000] × [-64.0000, 64.0000] × [-64.0000, 64.0000] \\
15, Dirac's monopole, one choice of potential & cube & where its Hamiltonian may break & no & [-0.2500, 0.2500] × [-0.2500, 0.2500] × [-1.1250, 0.1250] \\
16, the monopole in Wu and Yang's two choices & cube & where its Hamiltonian may break & no & [-0.2500, 0.2500] × [-0.2500, 0.2500] × [-0.1250, 0.1250] \\
20, Cayley's cubic room & cubic & a singular point of its wall & yes & (-0.5, -0.5, -0.5) \\
20, Cayley's cubic room & cubic & a singular point of its wall & yes & (0.5, 0.5, -0.5) \\
20, Cayley's cubic room & cubic & a singular point of its wall & yes & (0.5, -0.5, 0.5) \\
20, Cayley's cubic room & cubic & a singular point of its wall & yes & (-0.5, 0.5, 0.5) \\
20, Cayley's cubic room & cubic & sought only within this box: the room has no end & no & [-64.0000, 64.0000] × [-64.0000, 64.0000] × [-64.0000, 64.0000] \\
27, the topologist's sine curve times a square & graph & where its Hamiltonian may break & no & [-0.0625, 0.0312] × [-0.0625, 1.0625] × [-0.0625, 1.0625] \\
\hline
\end{tabular}

Of the gallery's 35 mazes, 4 have a singularity; every other has none: no wall singular, no Hamiltonian that may break. Each is sought in its room's own box; 3 rooms have no end, and are sought within the box their row says, which is all that is said of them.

\section{
## The Rust
}

The source as rust-code-analysis measures it, summed over \emph{src/} by coalesce (\emph{TOOLS/coalesce/}): its lines, its functions and closures, their cyclomatic and cognitive complexity, and the tests among them; and the house's marks: [adhoc], a debt, which is to stay at nothing; [domain], a sibling that knows our case beside the general way; [junction], where the general way is not yet joined in (contributing's words).

\begin{tabular}{lrrr}
\hline
\textbf{stat} & \textbf{then} & \textbf{now} & \textbf{change} \\
\hline
lines & 24,065 & 25,042 & +977 (+4.1\%) \\
code & 18,648 & 19,486 & +838 (+4.5\%) \\
comments & 3,736 & 3,838 & +102 (+2.7\%) \\
functions & 1,122 & 1,142 & +20 (+1.8\%) \\
closures & 1,616 & 1,701 & +85 (+5.3\%) \\
cyclomatic & 7,065 & 7,342 & +277 (+3.9\%) \\
cognitive & 3,232 & 3,392 & +160 (+5.0\%) \\
files & 75 & 77 & +2 (+2.7\%) \\
tests' functions & 41 & 41 & --- \\
test lines & 1,060 & 1,060 & --- \\
[adhoc] & 1 & 1 & --- \\
[domain] & 0 & 0 & --- \\
[junction] & 7 & 7 & --- \\
\hline
\end{tabular}

\section{
## BAG
}

The texts the walk and the programs are said in, each by its lines said (not blank, not a remark), the names it sets, and the house's marks in its remarks.

\begin{tabular}{lrrrrrrr}
\hline
\textbf{file} & \textbf{said then} & \textbf{now} & \textbf{change} & \textbf{names} & \textbf{[adhoc]} & \textbf{[domain]} & \textbf{[junction]} \\
\hline
arithmetic.bang & 1 & 1 & --- & 0 &  &  &  \\
bends.bang & 5 & 5 & --- & 4 &  &  &  \\
binding.bang & 12 & 12 & --- & 11 &  &  &  \\
cover.bang & 92 & 92 & --- & 31 &  &  & 1 \\
danger.bang & 32 & 32 & --- & 5 &  &  &  \\
doors.bang & 87 & 87 & --- & 21 &  &  & 1 \\
erring.bang & 49 & 49 & --- & 10 &  &  &  \\
first.bang & 9 & 9 & --- & 6 &  &  &  \\
gallery.maze & 114 & 179 & +65 (+57.0\%) & 0 &  &  &  \\
geometry.bang & 135 & 135 & --- & 34 &  & 2 &  \\
gluings.bang & 148 & 148 & --- & 20 &  &  &  \\
linear.bang & 35 & 35 & --- & 9 &  &  &  \\
look.bang & 8 & 8 & --- & 4 &  &  &  \\
polynomial.bang & 62 & 62 & --- & 9 &  &  &  \\
singular.bang & 86 & 86 & --- & 15 &  & 1 &  \\
solve.bang & 4 & 4 & --- & 0 &  &  &  \\
steppers.bang & 92 & 92 & --- & 9 &  &  &  \\
sum.bang & 1 & 1 & --- & 0 &  &  &  \\
tangent.bang & 40 & 40 & --- & 6 &  &  &  \\
walk.bang & 95 & 120 & +25 (+26.3\%) & 20 &  &  & 1 \\
wall.bang & 10 & 10 & --- & 6 &  &  &  \\
weaves.bang & 15 & 21 & +6 (+40.0\%) & 17 &  &  &  \\
wrong.bang & 2 & 2 & --- & 0 &  &  &  \\
\hline
\end{tabular}

Each mark where it stands, and the sentence it begins:

\begin{itemize}
\item \textbf{[junction]} \emph{BAG/cover.bang}, line 103: A room with no end is sought only to cover-reach.
\item \textbf{[junction]} \emph{BAG/doors.bang}, line 123: A quadric's alone.
\item \textbf{[domain]} \emph{BAG/geometry.bang}, line 152: Where a quadratic is nothing between lo and hi, in order, by its formula.
\item \textbf{[domain]} \emph{BAG/geometry.bang}, line 210: Where a ray first rises through a quadric's surface, out of the atom.
\item \textbf{[domain]} \emph{BAG/singular.bang}, line 89: The simplest fraction in [lo, hi].
\item \textbf{[junction]} \emph{BAG/walk.bang}, line 44: A room that bends light is marched, a table step at a time, every turn a ray takes there.
\end{itemize}

\section{
## The gallery, said in mathematics
}

A room is a sentence of atoms, each a polynomial kept normalized, so it is said here as the set it is. A gluing joins a patch of one room's surface to another's by a chart; a Hamiltonian, where a room says one, is how light bends there.

\subsection{
### the open set
}

\begin{itemize}
\item \textbf{open}: $\{\, x : everywhere \,\}$
\end{itemize}

Walked by leaps, a step is 17 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a half-space
}

\begin{itemize}
\item \textbf{above}: $\{\, x : z  \ge  0 \,\}$
\end{itemize}

Walked by leaps, a step is 41 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### inside a ball
}

\begin{itemize}
\item \textbf{ball}: $\{\, x : x^2 + y^2 + z^2  \le  4 \,\}$
\end{itemize}

Walked by leaps, a step is 80 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### inside a cube
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

Walked by leaps, a step is 152 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a hyperboloid's throat
}

\begin{itemize}
\item \textbf{throat}: $\{\, x : x^2 + y^2 - z^2  \le  1 \,\}$
\end{itemize}

Walked by leaps, a step is 82 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### under a saddle
}

\begin{itemize}
\item \textbf{under}: $\{\, x : x^2 - y^2 - z  \ge  0 \,\}$
\end{itemize}

Walked by leaps, a step is 78 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a ball in a ball
}

\begin{itemize}
\item \textbf{shell}: $\{\, x : x^2 + y^2 + z^2  \le  9,\  x^2 + y^2 + z^2  \ge  1 \,\}$
\end{itemize}

Walked by leaps, a step is 139 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### inside a tube
}

\begin{itemize}
\item \textbf{tube}: $\{\, x : x^2 + y^2  \le  1,\  z  \ge  -3,\  z  \le  3 \,\}$
\end{itemize}

Walked by leaps, a step is 119 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a ball in a 3-torus
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2  \ge  1/9 \,\}$
\end{itemize}

\begin{verbatim}
glue cube x ≤ 1 ~ cube x ≥ −1 by shift (−2, 0, 0)
glue cube y ≤ 1 ~ cube y ≥ −1 by shift (0, −2, 0)
glue cube z ≤ 1 ~ cube z ≥ −1 by shift (0, 0, −2)
\end{verbatim}

Walked by leaps, a step is 460 operations, and a ray takes 10.69 on average, 21 at most, of 1024 rays spread over the picture.

\subsection{
### a ball between mirrors
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2  \ge  1/9 \,\}$
\end{itemize}

\begin{verbatim}
glue cube x ≤ 1 ~ cube x ≤ 1 by shift (0, 0, 0)
glue cube x ≥ −1 ~ cube x ≥ −1 by shift (0, 0, 0)
\end{verbatim}

Walked by leaps, a step is 298 operations, and a ray takes 1.72 on average, 13 at most, of 1024 rays spread over the picture.

\subsection{
### a corridor with a quarter turn
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - x - y  \ge  -0.46 \,\}$
\end{itemize}

\begin{verbatim}
glue cube z ≤ 1 ~ cube z ≥ −1 by map (−y, x, z − 2)
\end{verbatim}

Walked by leaps, a step is 314 operations, and a ray takes 1.69 on average, 12 at most, of 1024 rays spread over the picture.

\subsection{
### two rooms in a ring
}

\begin{itemize}
\item \textbf{sand}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{sea}: $\{\, x : x  \ge  2,\  x  \le  4,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

\begin{verbatim}
glue sand x ≤ 1 ~ sea x ≥ 2 by shift (1, 0, 0)
glue sea x ≤ 4 ~ sand x ≥ −1 by shift (−5, 0, 0)
\end{verbatim}

Walked by leaps, a step is 321 operations, and a ray takes 2.05 on average, 13 at most, of 1024 rays spread over the picture.

\subsection{
### a ball glued to a tube by its end
}

\begin{itemize}
\item \textbf{ball}: $\{\, x : x^2 + y^2 + z^2  \le  4 \,\}$
\item \textbf{tube}: $\{\, x : x^2 + y^2  \le  1,\  z  \ge  3,\  z  \le  9 \,\}$
\end{itemize}

\begin{verbatim}
glue ball x² + y² + z² ≤ 4 within x² + y² ≤ 2, z ≥ 0 about (0, 0, 2) ~ tube z ≥ 3 about (0, 0, 3) by shift (0, 0, 1)
\end{verbatim}

Walked by leaps, a step is 563 operations, and a ray takes 1.05 on average, 2 at most, of 1024 rays spread over the picture.

\subsection{
### a ball under a floor, through a cone's patch of it
}

\begin{itemize}
\item \textbf{above}: $\{\, x : z  \ge  0 \,\}$
\item \textbf{ball}: $\{\, x : x^2 + y^2 + z^2  \le  4 \,\}$
\end{itemize}

\begin{verbatim}
glue ball x² + y² + z² ≤ 4 within x² + y² ≤ 2, z ≥ 0 about (0, 0, 2) ~ above z ≥ 0 within cone from (0, 0, 4) to (2, 1, 0) at cos² 0.9 by shift (320/139, 160/139, −2)
\end{verbatim}

Walked by leaps, a step is 619 operations, and a ray takes 1.24 on average, 2 at most, of 1024 rays spread over the picture.

\subsection{
### Dirac's monopole, one choice of potential
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2  \ge  0.0025 \,\}$
\end{itemize}

\textbf{cube} bends light by dirac 0.25:
\[ H = \frac{\left(p_x + u\,y\right)^{2} + \left(p_y - u\,x\right)^{2} + p_z^{2}}{2} \]
where
\[ u = \frac{1}{4\,v\,\left(v + z\right)}, \quad v = \sqrt{x^{2} + y^{2} + z^{2}} \]

Walked by leaps, a step is 817 operations, and a ray takes 15.52 on average, 22 at most, of 1024 rays spread over the picture.

\subsection{
### the monopole in Wu and Yang's two choices
}

\begin{itemize}
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2  \ge  0.0025 \,\}$
\end{itemize}

\textbf{cube} bends light by wu-yang 0.25:
\[ H_s = \frac{\left(p_x + u\,y\right)^{2} + \left(p_y - u\,x\right)^{2} + p_z^{2}}{2} \]
where
\[ s = \begin{cases} -1 & 0 > z \\ 1 & \text{else} \end{cases}, \quad u = \frac{s}{4\,v\,\left(v + s\,z\right)}, \quad v = \sqrt{x^{2} + y^{2} + z^{2}} \]

Walked by leaps, a step is 922 operations, and a ray takes 15.66 on average, 21 at most, of 1024 rays spread over the picture.

\subsection{
### the Well beside a plain room
}

\begin{itemize}
\item \textbf{plain}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  2,\  z  \le  4 \,\}$
\item \textbf{well}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

\textbf{well} bends light by bump 3:
\[ H = \frac{p_x^{2} + p_y^{2} + p_z^{2}}{2\,\left(1 + 3\,\left(1 - x^{2}\right)^{2}\,\left(1 - y^{2}\right)^{2}\,\left(1 - z^{2}\right)^{2}\right)^{2}} \]

\begin{verbatim}
glue plain z ≤ 4 ~ well z ≥ −1 by shift (0, 0, −5)
glue well z ≤ 1 ~ plain z ≥ 2 by shift (0, 0, 1)
\end{verbatim}

Walked by leaps, a step is 903 operations, and a ray takes 17.10 on average, 181 at most, of 1024 rays spread over the picture.

\subsection{
### a body's well, cut down to its support
}

\begin{itemize}
\item \textbf{space}: $\{\, x : x  \ge  -8,\  x  \le  8,\  y  \ge  -8,\  y  \le  8,\  z  \ge  -8,\  z  \le  8,\  x^2 + y^2 + z^2  \ge  9 \,\}$
\item \textbf{well}: $\{\, x : x^2 + y^2 + z^2  \le  9,\  x^2 + y^2 + z^2  \ge  0.36 \,\}$
\end{itemize}

\textbf{well} bends light by body 1 3:
\[ H = \frac{p_x^{2} + p_y^{2} + p_z^{2}}{2\,\left(1 + \frac{\max(1 - \frac{u^{4}}{81}, 0)^{3}}{2\,u}\right)^{4}} \]
where
\[ u = \sqrt{x^{2} + y^{2} + z^{2}} \]

\begin{verbatim}
glue space x² + y² + z² ≥ 9 ~ well x² + y² + z² ≤ 9 within x ≥ −8, x ≤ 8, y ≥ −8, y ≤ 8, z ≥ −8, z ≤ 8 by shift (0, 0, 0)
\end{verbatim}

Walked by leaps, a step is 1,152 operations, and a ray takes 21.16 on average, 99 at most, of 1024 rays spread over the picture.

\subsection{
### the Well of Doors
}

\begin{itemize}
\item \textbf{well}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

\textbf{well} bends light by bump 3:
\[ H = \frac{p_x^{2} + p_y^{2} + p_z^{2}}{2\,\left(1 + 3\,\left(1 - x^{2}\right)^{2}\,\left(1 - y^{2}\right)^{2}\,\left(1 - z^{2}\right)^{2}\right)^{2}} \]

\begin{verbatim}
glue well x ≤ 1 ~ well x ≥ −1 by shift (−2, 0, 0)
glue well y ≤ 1 ~ well y ≥ −1 by shift (0, −2, 0)
\end{verbatim}

Walked by leaps, a step is 837 operations, and a ray takes 55.92 on average, 198 at most, of 1024 rays spread over the picture.

\subsection{
### Cayley's cubic room
}

\begin{itemize}
\item \textbf{cubic}: $\{\, x : xyz + 0.25x^2 + 0.25y^2 + 0.25z^2  \le  0.0625 \,\}$
\end{itemize}

Walked by leaps, a step is 1,029 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a floor running out to where f32 does
}

\begin{itemize}
\item \textbf{above}: $\{\, x : z  \ge  0 \,\}$
\end{itemize}

Walked by leaps, a step is 41 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a peanut
}

\begin{itemize}
\item \textbf{peanut}: $\{\, x : x^2 + y^2 + z^2 + 1.5x  \le  0.4375\ \text{or}\ x^2 + y^2 + z^2 - 1.5x  \le  0.4375 \,\}$
\end{itemize}

Walked by leaps, a step is 266 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a cube through a peanut's top
}

\begin{itemize}
\item \textbf{peanut}: $\{\, x : x^2 + y^2 + z^2 + 1.5x  \le  0.4375\ \text{or}\ x^2 + y^2 + z^2 - 1.5x  \le  0.4375 \,\}$
\item \textbf{cube}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

\begin{verbatim}
glue peanut x² + y² + z² − 1.5x ≤ 0.4375 within cone from (0.75, 0, 0) to (0.75, 0, 1) at cos² 0.8 about (0.75, 0, 1) ~ cube z ≥ −1 about (0, 0, −1) by shift (−0.75, 0, −2)
\end{verbatim}

Walked by leaps, a step is 873 operations, and a ray takes 1.10 on average, 2 at most, of 1024 rays spread over the picture.

\subsection{
### a ball thrown across a room
}

\begin{itemize}
\item \textbf{hall}: $\{\, x : x  \ge  -2,\  x  \le  2,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 - xt + y^2 - (1/3)yt + z^2 - (1/6)zt + (41/144)t^2 + x + 0.5z - (13/24)t  \ge  -29/144 \,\}$
\end{itemize}

Walked by leaps, a step is 251 operations, and a ray takes 1.00 on average, 1 at most, of 1024 rays spread over the picture.

\subsection{
### a crate thrown from one room into the next
}

\begin{itemize}
\item \textbf{sand}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 - xt + y^2 + z^2 + 0.25t^2  \ge  0.25 \,\}$
\item \textbf{sea}: $\{\, x : x  \ge  2,\  x  \le  4,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 - xt + y^2 + z^2 + 0.25t^2 - 2x + t  \ge  -0.75 \,\}$
\item \textbf{crate}: $\{\, x : x^2 + y^2 + z^2  \le  0.25,\  x^2 + y^2 + z^2  \ge  0.04 \,\}$
\end{itemize}

\begin{verbatim}
glue sand x ≤ 1 ~ sea x ≥ 2 by shift (1, 0, 0)
glue sand x² − xt + y² + z² + 0.25t² ≥ 0.25 ~ crate x² + y² + z² ≤ 0.25 within sand by map (x − 0.5t, y, z)
glue sea x² − xt + y² + z² + 0.25t² − 2x + t ≥ −0.75 ~ crate x² + y² + z² ≤ 0.25 within sea by map (x − 0.5t − 1, y, z)
\end{verbatim}

Walked by leaps, a step is 739 operations, and a ray takes 2.15 on average, 4 at most, of 1024 rays spread over the picture.

\subsection{
### a crate thrown round a ring
}

\begin{itemize}
\item \textbf{sand}: $\{\, x : x  \ge  -1,\  x  \le  1,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 - xt + y^2 + z^2 + 0.25t^2  \ge  0.25 \,\}$
\item \textbf{sea}: $\{\, x : x  \ge  2,\  x  \le  4,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 - xt + y^2 + z^2 + 0.25t^2 - 2x + t  \ge  -0.75,\  x^2 - xt + y^2 + z^2 + 0.25t^2 - 10x + 5t  \ge  -24.75 \,\}$
\item \textbf{crate}: $\{\, x : x^2 + y^2 + z^2  \le  0.25,\  x^2 + y^2 + z^2  \ge  0.04 \,\}$
\end{itemize}

\begin{verbatim}
glue sand x ≤ 1 ~ sea x ≥ 2 by shift (1, 0, 0)
glue sea x ≤ 4 ~ sand x ≥ −1 by shift (−5, 0, 0)
glue sand x² − xt + y² + z² + 0.25t² ≥ 0.25 ~ crate x² + y² + z² ≤ 0.25 within sand by map (x − 0.5t, y, z)
glue sea x² − xt + y² + z² + 0.25t² − 2x + t ≥ −0.75 ~ crate x² + y² + z² ≤ 0.25 within sea by map (x − 0.5t − 1, y, z)
glue sea x² − xt + y² + z² + 0.25t² − 10x + 5t ≥ −24.75 ~ crate x² + y² + z² ≤ 0.25 within sea by map (x − 0.5t − 5, y, z)
\end{verbatim}

Walked by leaps, a step is 931 operations, and a ray takes 2.56 on average, 17 at most, of 1024 rays spread over the picture.

\subsection{
### the topologist's sine curve times a square
}

\begin{itemize}
\item \textbf{graph}: $\{\, x : x  \ge  0,\  x  \le  1,\  y  \ge  0,\  y  \le  1,\  z  \ge  0,\  z  \le  1 \,\}$
\end{itemize}

\textbf{graph} bends light by zigzag 1:
\[ H = \frac{\frac{p_x^{2}}{1 + \left(4\,\begin{cases} u & v - \lfloor v \rfloor - \tfrac{1}{2} > 0 \\ -u & \text{else} \end{cases}\right)^{2}} + p_y^{2} + p_z^{2}}{2} \]
where
\[ u = \frac{\frac{-\frac{1}{x}}{x}}{4}, \quad v = \frac{\frac{1}{x} + 1}{4} \]

Walked by leaps, a step is 530 operations, and a ray takes 7.35 on average, 13 at most, of 1024 rays spread over the picture.

\subsection{
### five cubes round an edge
}

\begin{itemize}
\item \textbf{one}: $\{\, x : x  \ge  0,\  x  \le  2,\  y  \ge  0,\  y  \le  2,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{two}: $\{\, x : x  \ge  0,\  x  \le  2,\  y  \ge  0,\  y  \le  2,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{three}: $\{\, x : x  \ge  0,\  x  \le  2,\  y  \ge  0,\  y  \le  2,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - x - y  \ge  -0.4375 \,\}$
\item \textbf{four}: $\{\, x : x  \ge  0,\  x  \le  2,\  y  \ge  0,\  y  \le  2,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{five}: $\{\, x : x  \ge  0,\  x  \le  2,\  y  \ge  0,\  y  \le  2,\  z  \ge  -1,\  z  \le  1 \,\}$
\end{itemize}

\begin{verbatim}
glue one y ≥ 0 ~ two x ≥ 0 by map (−y, x, z)
glue two y ≥ 0 ~ three x ≥ 0 by map (−y, x, z)
glue three y ≥ 0 ~ four x ≥ 0 by map (−y, x, z)
glue four y ≥ 0 ~ five x ≥ 0 by map (−y, x, z)
glue five y ≥ 0 ~ one x ≥ 0 by map (−y, x, z)
\end{verbatim}

Walked by leaps, a step is 548 operations, and a ray takes 1.94 on average, 3 at most, of 1024 rays spread over the picture.

\subsection{
### a ball of hyperbolic space over a plane
}

\begin{itemize}
\item \textbf{ball}: $\{\, x : x^2 + y^2 + z^2  \le  3,\  z  \ge  0,\  x^2 + y^2 + z^2 - 2x - z  \ge  -1.21,\  x^2 + y^2 + z^2 + 2x - z  \ge  -1.21,\  x^2 + y^2 + z^2 - 2y - z  \ge  -1.21 \,\}$
\end{itemize}

\textbf{ball} bends light by hyperbolic 2:
\[ H = \frac{\left(p_x^{2} + p_y^{2} + p_z^{2}\right)\,\left(4 - \left(x^{2} + y^{2} + z^{2}\right)\right)^{2}}{32} \]

Walked by leaps, a step is 603 operations, and a ray takes 14.14 on average, 23 at most, of 1024 rays spread over the picture.

\subsection{
### the cone over the projective plane
}

\begin{itemize}
\item \textbf{cone}: $\{\, x : x^2 + y^2 + z^2  \le  4,\  z  \ge  0,\  x^2 + y^2 + z^2 - 2x - y - z  \ge  -1.4375 \,\}$
\end{itemize}

\begin{verbatim}
glue cone z ≥ 0 ~ cone z ≥ 0 by map (−x, −y, −z)
\end{verbatim}

Walked by leaps, a step is 218 operations, and a ray takes 1.76 on average, 2 at most, of 1024 rays spread over the picture.

\subsection{
### the double cone over the projective plane
}

\begin{itemize}
\item \textbf{sand}: $\{\, x : x^2 + y^2 + z^2  \le  4,\  z  \ge  0,\  x^2 + y^2 + z^2 - 2x - y - z  \ge  -1.4375 \,\}$
\item \textbf{sea}: $\{\, x : x^2 + y^2 + z^2  \le  4,\  z  \ge  0,\  x^2 + y^2 + z^2 + x + 2y - 2z  \ge  -77/36 \,\}$
\end{itemize}

\begin{verbatim}
glue sand z ≥ 0 ~ sand z ≥ 0 by map (−x, −y, −z)
glue sea z ≥ 0 ~ sea z ≥ 0 by map (−x, −y, −z)
glue sand x² + y² + z² ≤ 4 within z ≥ 0 ~ sea x² + y² + z² ≤ 4 within z ≥ 0 by shift (0, 0, 0)
\end{verbatim}

Walked by leaps, a step is 355 operations, and a ray takes 10.64 on average, 13 at most, of 1024 rays spread over the picture.

\subsection{
### the hyperbolic plane times an interval
}

\begin{itemize}
\item \textbf{slab}: $\{\, x : x^2 + y^2  \le  3,\  z  \ge  0,\  z  \le  1,\  x^2 + y^2 + z^2 - 2x - z  \ge  -1.21,\  x^2 + y^2 + z^2 + 2x - z  \ge  -1.21,\  x^2 + y^2 + z^2 - 2y - z  \ge  -1.21 \,\}$
\end{itemize}

\textbf{slab} bends light by hyperbolic-plane 2:
\[ H = \frac{\frac{\left(p_x^{2} + p_y^{2}\right)\,\left(4 - \left(x^{2} + y^{2}\right)\right)^{2}}{16} + p_z^{2}}{2} \]

Walked by leaps, a step is 579 operations, and a ray takes 14.34 on average, 23 at most, of 1024 rays spread over the picture.

\subsection{
### a channel of wind
}

\begin{itemize}
\item \textbf{channel}: $\{\, x : x  \ge  -4,\  x  \le  4,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - 4x  \ge  -35/9,\  x^2 + y^2 + z^2 + 4x  \ge  -35/9 \,\}$
\end{itemize}

\textbf{channel} bends light by channel 1/3:
\[ H = \frac{p_x^{2} + p_y^{2} + p_z^{2}}{2} + \tfrac{1}{3}\,\left(1 - y^{2}\right)\,\left(1 - z^{2}\right)\,p_x \]

Walked by leaps, a step is 546 operations, and a ray takes 15.37 on average, 35 at most, of 1024 rays spread over the picture.

\subsection{
### three half-spaces along one plane
}

\begin{itemize}
\item \textbf{one}: $\{\, x : x  \ge  -2,\  x  \le  2,\  y  \ge  0,\  y  \le  3,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{two}: $\{\, x : x  \ge  -2,\  x  \le  2,\  y  \ge  0,\  y  \le  3,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - x - 2y  \ge  -41/36 \,\}$
\item \textbf{three}: $\{\, x : x  \ge  -2,\  x  \le  2,\  y  \ge  0,\  y  \le  3,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 + x - 3y + 0.5z  \ge  -353/144 \,\}$
\end{itemize}

\begin{verbatim}
glue one y ≥ 0 ~ two y ≥ 0 by map (x, −y, z)
glue two y ≥ 0 ~ three y ≥ 0 by map (x, −y, z)
glue three y ≥ 0 ~ one y ≥ 0 by map (x, −y, z)
\end{verbatim}

Walked by leaps, a step is 440 operations, and a ray takes 1.56 on average, 2 at most, of 1024 rays spread over the picture.

\subsection{
### a tree of corridors, forking twice
}

\begin{itemize}
\item \textbf{trunk}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{left}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{right}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1 \,\}$
\item \textbf{left-first}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - 3x - y  \ge  -43/18 \,\}$
\item \textbf{left-last}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - 3x + y  \ge  -43/18 \,\}$
\item \textbf{right-first}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - 3x - z  \ge  -43/18 \,\}$
\item \textbf{right-last}: $\{\, x : x  \ge  0,\  x  \le  3,\  y  \ge  -1,\  y  \le  1,\  z  \ge  -1,\  z  \le  1,\  x^2 + y^2 + z^2 - 3x + z  \ge  -43/18 \,\}$
\end{itemize}

\begin{verbatim}
glue trunk x ≤ 3 ~ left x ≥ 0 by shift (−3, 0, 0)
glue trunk x ≤ 3 ~ right x ≥ 0 by shift (−3, 0, 0)
glue left x ≥ 0 ~ right x ≥ 0 by map (−x, y, z)
glue left x ≤ 3 ~ left-first x ≥ 0 by shift (−3, 0, 0)
glue left x ≤ 3 ~ left-last x ≥ 0 by shift (−3, 0, 0)
glue left-first x ≥ 0 ~ left-last x ≥ 0 by map (−x, y, z)
glue right x ≤ 3 ~ right-first x ≥ 0 by shift (−3, 0, 0)
glue right x ≤ 3 ~ right-last x ≥ 0 by shift (−3, 0, 0)
glue right-first x ≥ 0 ~ right-last x ≥ 0 by map (−x, y, z)
\end{verbatim}

Walked by leaps, a step is 812 operations, and a ray takes 1.38 on average, 3 at most, of 1024 rays spread over the picture.

\section{
## Appendix: the edits since the last commit
}

Each file edited since the last commit, but the gate's own page and the census's records, which the gate writes: lines added and taken away. A file new to git is counted whole.

\begin{tabular}{lrr}
\hline
\textbf{file} & \textbf{added} & \textbf{taken} \\
\hline
\emph{.gitignore} & +6 & $-$0 \\
\emph{BOOK.bangex.md} & +6 & $-$4 \\
\emph{BOOK/0-dream.bangex.md} & +356 & $-$45 \\
\emph{BOOK/1-arrows.bangex.md} & +422 & $-$28 \\
\emph{BOOK/2-numbers.bangex.md} & +339 & $-$29 \\
\emph{BOOK/3-terms.bangex.md} & +307 & $-$29 \\
\emph{BOOK/4-spaces.bangex.md} & +452 & $-$58 \\
\emph{BOOK/5-mazes.bangex.md} & +343 & $-$65 \\
\emph{BOOK/C-bangex.bangex.md} & +28 & $-$2 \\
\emph{BOOK/D-contributing.bangex.md} & +32 & $-$1 \\
\emph{TOOLS/INDEX.md} & +16 & $-$0 \\
\emph{src/main.rs} & +13 & $-$0 \\
\emph{src/read/bangex/mod.rs} & +18 & $-$9 \\
\emph{src/read/bangex/setter.rs} & +9 & $-$4 \\
\emph{src/read/mod.rs} & +18 & $-$0 \\
\emph{BOOK/history-notes.md}, new & +273 & $-$0 \\
\emph{TOOLS/preprint/pages.py}, new & +38 & $-$0 \\
\emph{TOOLS/preprint/preprint.sh}, new & +16 & $-$0 \\
\emph{TORCH.md}, new & +134 & $-$0 \\
\emph{src/read/bangex/evaluated.rs}, new & +309 & $-$0 \\
\textbf{in all} & +3135 & $-$274 \\
\hline
\end{tabular}

In all, 20 files edited since the last commit: 3135 lines added and 274 taken away. The edits themselves are git's to keep (\emph{git diff HEAD}).
