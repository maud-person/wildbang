% book: BOOK.bangex.md
% Chapter 0 of the book: the dream. Its history section says what a space has been taken to be, from Euclid to
% Thurston; its log is the arrival; its last section says the three trees wildbang has been, what carried through
% them, and how to read the book. History is held to notes (BOOK/history-notes.md, and the earlier tree's entries).

\chapter{
# The dream
}
\label{dream}

\begin{quote}
``My aim is to show that the heavenly machine is not a kind of divine, live being, but a kind of clockwork (and he who
believes that a clock has soul attributes the maker’s glory to the work), insofar as nearly all the manifold motions
are caused by a most simple and material force, just as all motions of the clock are caused by a single weight.''

---Johannes Kepler (letter to Herwart von Hohenburg, 1605)
\end{quote}

We begin our study of bangeoneering by reading SICP \cite{sicp}.

This book is three books, braided. Every chapter has three sections, and each can be read without the other two.
The first is \textbf{history and mathematics}: where an idea came from, who had it, and the idea itself, with its
definitions and a few proofs done slowly, for a reader who is clever and was never told. The second is the
\textbf{bangeology log}: maud, a bangeoneer of no rank at all, and Lumi, lost in the spaces the chapter is about,
trying not to divide by zero. The third is \textbf{the stack}: wildbang itself, as a manual says a machine, with
bangscript that runs as the page is read. The lives and the quotations are in the footnotes, so that the text can
keep to the ideas.

\section{
## Space, from a postulate to a programme
}
\label{history}

What is a space? For most of the history of mathematics the question had no plural. There was space, the one we
are in, and geometry was the study of it. This section follows how that one space became many, because every room
in this book is one of the many, and every door is a way between two of them.

\subsection{
### What is granted
}

Euclid's \emph{Elements}, written about 300 BC, does something that had no need to be done and
changed everything by doing it: before proving anything, it says what it will not prove.\footnote{``Let it be
granted that--- I. A right line may be drawn from any one point to any other point.'' The first thing Euclid asks
for, in Casey's English. Of the man, ``little is known of Euclid's life except that he taught at Alexandria in
Egypt''. Proclus has him telling King Ptolemy ``that there was no royal road to geometry''.} Five postulates are
\emph{granted}, and everything else is made to follow from them. That is the \textbf{axiomatic method}: a short
list of statements taken without proof, the \emph{axioms}, and then \emph{theorems}, each got from the axioms and
the theorems before it by steps anyone can check. Nothing may be used because it is obvious. The reward is that a
theorem is then true of anything at all that satisfies the axioms, including things its author never imagined.

Here is the method at its smallest, on the idea this whole book turns on: distance.

\begin{definition}
A \textbf{metric} on a set $X$ is a function $d$ that gives every two points $x$ and $y$ of $X$ a real number
$d(x, y)$, their \emph{distance}, such that for all points $x$, $y$ and $z$: (M1) $d(x, y) = 0$ exactly when
$x = y$; (M2) $d(x, y) = d(y, x)$; (M3) $d(x, z) \le d(x, y) + d(y, z)$, the \emph{triangle inequality}. A set with
a metric is a \textbf{metric space}.
\end{definition}

The axioms do not say that a distance cannot be negative. They do not need to:

\begin{lemma}
In a metric space, $d(x, y) \ge 0$ for all $x$ and $y$.
\end{lemma}

\emph{Proof.} Take any $x$ and $y$. By (M3), with $x$ for both ends and $y$ in the middle,
$d(x, x) \le d(x, y) + d(y, x)$. The left side is $0$ by (M1), and the right side is $2\,d(x, y)$ by (M2). So
$0 \le 2\,d(x, y)$, and $d(x, y) \ge 0$. $\square$

Three lines, and nothing in them is about the plane, or about space at all. The lemma is true of the plane with
its ruler; of a city walked by blocks, where $d$ is blocks east plus blocks north; and of a clock face, where the
distance from ten to two is four hours and not eight, because one may go round the top.\footnote{Clock arithmetic is
Gauss's. ``Si numerus a numerorum b, c differentiam metitur, b et c secundum a congrui dicuntur'': if a number $a$
measures the difference of the numbers $b$ and $c$, then $b$ and $c$ are called congruent with respect to $a$. So
opens the \emph{Disquisitiones Arithmeticae}, which he wrote at 21 and published at 24, in Leipzig in 1801, among
the last mathematical books in scholarly Latin. He chose the sign $\equiv$ ``for the great analogy that is found
between equality and congruence''.} The clock is the first wild space of the book: a line whose two ends
have been glued. Chapter~\ref{mazes} glues a room's walls the same way, and then the lemma is true there too, which
is the whole point of having proved it from the axioms and not from a picture.

\subsection{
### Numbers for points
}

For Euclid a point is ``that which has no part'', and a figure is drawn. In 1637 René Descartes published
\emph{La Géométrie}, and a point became numbers.\footnote{That the unknowns are $x$, $y$ and $z$ is Descartes's
doing: in \emph{La Géométrie}, ``published in 1637 as an appendix to Discours de la méthode'', the ``letters at the
end of the alphabet, viz., x, y, z, etc. are to denote unknown variables, while those at the start of the alphabet,
a, b, c, etc. denote constants''. He left things out of the book on purpose, he says, ``in order to give others the
pleasure of discovering [it] for themselves''.} Fix three lines at right angles through one point, the
\emph{origin}; then every point of space is named by three numbers $(x, y, z)$, how far along each line it lies,
and geometry can be done by algebra. A figure is no longer drawn: it is the set of points whose numbers satisfy a
condition. The sphere of radius 2 about the origin is the points where $x^2 + y^2 + z^2 = 4$, since by
Pythagoras's theorem the left side is the square of the distance from the origin. The solid ball is where
$x^2 + y^2 + z^2 \le 4$. The half of it above the floor is where both $x^2 + y^2 + z^2 \le 4$ and $z \ge 0$.

That last sentence is, to the letter, how a room of this book is said (chapter~\ref{spaces}):

\begin{verbatim}
room ball: x² + y² + z² ≤ 4, z ≥ 0
\end{verbatim}

Nothing else is kept of a room's shape. There is no list of its walls and no mesh of triangles: a room is the
points where some inequalities hold, and a wall is where one of them holds only just.

\subsection{
### One space, or many
}

Newton built his mechanics in the one space, and said what kind of thing it was: absolute, the same everywhere,
unmoved by anything in it.\footnote{``Spatium absolutum natura sua absque relatione ad externum quodvis semper
manet similare \& immobile'': absolute space, by its own nature and without relation to anything external, remains
always alike and unmoved. Newton, in the Scholium to the Definitions of the \emph{Principia} (1687), having just
said that time, space, place and motion he does not define, ``ut omnibus notissima'', as being most familiar to
all.} A flat room of this book, where light goes straight, is a piece of that space.

The first crack was in Euclid's own list. His fifth postulate, about parallel lines, is longer than the other
four and reads like a theorem, and for two thousand years people tried to prove it from the rest. It cannot be
done, because there is a geometry in which the other four hold and the fifth fails: \emph{hyperbolic} geometry,
where through a point off a line there are many lines that never meet it. ``The complete system of hyperbolic
geometry was published by Lobachevsky in 1829/1830, while Bolyai discovered it independently and published in
1832''; Gauss had it earlier and did not print it. So the axioms do not single out one space. They describe
whatever satisfies them, and more than one thing does. Maze 29 of the gallery is a ball of hyperbolic space, and
one can fly in it.

In 1854 Bernhard Riemann drew the conclusion in a lecture at Göttingen.\footnote{For his Habilitation Riemann
offered three lectures, two on electricity and one on geometry, and Gauss chose the geometry, ``against Riemann's
expectations''. He gave it on 10 June 1854: ``Über die Hypothesen welche der Geometrie zu Grunde liegen''. ``Among
Riemann's audience, only Gauss was able to appreciate the depth of Riemann's thoughts.'' It was printed in 1868,
two years after he died at thirty-nine.} A space is a set of points together with a rule for measuring short
lengths at each of them, and the rule may differ from place to place. Flat space is the case where it does not.
Which case we live in is then no theorem. William Clifford, who put the lecture into English, gave its upshot:
``we can only find out by experience to which of these kinds the space in which we live belongs.''\footnote{Clifford
(Exeter 1845 -- Madeira 1879) read ``On the Space-Theory of Matter'' to the Cambridge Philosophical Society on 21
February 1870: ``I hold in fact (1) That small portions of space are in fact of a nature analogous to little hills
on a surface which is on the average flat; namely, that the ordinary laws of geometry are not valid in them. (2)
That this property of being curved or distorted is continually being passed on from one portion of space to
another after the manner of a wave.'' He was ``a most attractive companion'' who ``loved company and parties and
dancing'', and died at thirty-three.} Clifford went further than his source: matter itself, he guessed, might
be nothing but small hills in space, moving.

With many geometries on the table, Felix Klein asked in 1872 what a geometry \emph{is}, and answered: the ``study
of the properties of a space that are invariant under a given group of transformations''.\footnote{Klein gave the
answer on becoming professor at Erlangen ``from the remarkably early age of 23''. Ten years later, racing Poincaré
to a theorem in ``a friendly rivalry'', ``his health collapsed completely'', and he turned to building: at Göttingen
``he introduced weekly discussion meetings, a mathematical reading room with a mathematical library''. ``His
favourite maxim was, ‘Never be dull’.''} Choose which changes of description count as changing nothing (slides
and turns, say), and the geometry is whatever survives all of them (lengths and angles). Choose more changes,
and less survives. Chapter~\ref{spaces} makes this precise; in this book the changes of description are called
\emph{charts}, and what a walk may ask of a room is only what charts keep.

The last step is the one the gallery lives on. In 1895 Henri Poincaré began the systematic study of spaces up to
bending and stretching, and showed how to \emph{make} them: take a solid, and declare that some of its faces are
the same face.\footnote{Poincaré's ``Analysis situs'' (1895) ``is an early systematic treatment of topology''. In
1900 he announced a theorem; ``after publication he found his announced theorem to be incorrect'', and in 1904 gave
the counterexample himself, a space made so: ``Each face of the dodecahedron is identified with its opposite
face''. The idea for another of his theories came to him getting into an omnibus. He had poor eyesight, and
``never founded his own school since he did not have any students''.} A square whose left edge is declared to
be its right edge is a cylinder; declare top to be bottom as well, and it is the surface of a ring, a
\emph{torus}, though nobody bent anything. A cube with opposite faces declared the same is a \emph{3-torus}: a
space with no walls and no edge that is nevertheless one room big. In 1982 William Thurston conjectured that every
three-dimensional space is made of pieces carrying one of just eight geometries; ``Grigori Perelman announced a
proof of the full geometrization conjecture in 2003''.\footnote{Thurston took his doctorate at Berkeley in 1972
and was a professor at Princeton two years later. His lecture notes of 1978 ``immediately circulated all over the
world''. A student of his, Jeffrey Weeks, wrote \emph{The Shape of Space} (1985), and a program ``used to study
hyperbolic 3-manifolds''. That book is the nearest relative this one has.}

Meanwhile physics had taken Riemann at his word. Hermann Minkowski ``considered space and time ... to be coupled
together in a four-dimensional'' continuum, and in that continuum Einstein's gravity is Clifford's hills. Chapter~\ref{spaces} takes the first half of that: time is a fourth coordinate, and a thing that moves is a
shape that leans.

\subsection{
### What we took
}

Each of these people left wildbang one decision.

\begin{itemize}
\item \textbf{From Euclid}, the method: a thing is true because it follows, and what follows is held by the
machine, not by the author's memory.
\item \textbf{From Descartes}: a room is a sentence of inequalities between polynomials, and nothing more.
\item \textbf{From Riemann}: a room may say how lengths go in it. It says so as one function, a Hamiltonian
(chapter~\ref{spaces}), and light does the rest.
\item \textbf{From Klein}: a chart is a change of description, and what is real is what every chart keeps.
\item \textbf{From Poincaré}: a maze is rooms with some of their surfaces declared the same. The space is what
that declares, and a door is nowhere in it.
\item \textbf{From Clifford and Minkowski}: time is a coordinate, and motion is shape.
\end{itemize}

\section{
## Bangeology log: arrival
}

\emph{The log is kept by maud, bangeoneer, no rank. Lumi reads the margins. Lines in italic are nobody's: they
only say what happened.}

\subsection{
### Entry 1: a room with no walls
}

% bang: use std binding

\emph{Bangeoneer's log, first day down. Maze 9, walked by leaps.}

\emph{A room, sky-coloured in every direction. One brown ball, drifting.}\\
\textbf{maud:} ok log entry one!! we are IN. lumi theres so many of them. rows and rows of balls :3\\
\textbf{Lumi:} There is one ball.\\
\textbf{maud:} lumi i can count\\
\textbf{Lumi:} Count the rooms first. There is one of those too. Its right wall is declared to be its left wall,
its roof to be its floor, its front to be its back. We are seeing the one ball along every straight line that
reaches us, and most of them go round a few times on the way.\\
\textbf{maud:} so if i poke it\\
\textbf{Lumi:} Every one of them moves. There are no copies.\\
\emph{Maud waved at it for quite a while, in case.}\\
\textbf{maud:} hi hi hiii

\begin{figure}
(sized 15 11 (ink-walk 9 1))
\caption{What maud waved at (maze 9, a ball in a 3-torus): one room, one ball, seen along every way round.}
\end{figure}

\emph{Later.}\\
\textbf{maud:} ok so for the log. how big is this place\\
\textbf{Lumi:} Two across. You measured it yourself: you flew two and were back.\\
\textbf{maud:} and how far away is the farthest ball i can see\\
\textbf{Lumi:} Twenty-four. After that the haze has it.\\
\textbf{maud:} so the room is two wide and i can see twenty four into it. noted. i am not going to think about
that today

\subsection{
### Entry 2: the rules down here
}

\emph{Bangeoneer's log, second day. Still maze 9. Nobody has found the door, there being none.}

\textbf{maud:} rules of the log, for whoever reads this after us. rule one: we dont cheat. if a thing looks wrong
down here we dont paint over it. we go find out which rule of the space made it look like that\\
\textbf{Lumi:} Wild observations are artifacts of wild spaces.\\
\textbf{maud:} ya that. lumi said it better. rule two: we do not divide by zero\\
\textbf{Lumi:} We will, though.\\
\textbf{maud:} we TRY not to. and when we do we write down where\\
\textbf{Lumi:} Rule three is mine. Nothing down here is said twice. If the same thing is written in two places,
one of them is going to be wrong by the end of the week, and we will not know which.\\
\textbf{maud:} is that why this is our third time down\\
\textbf{Lumi:} Yes.\\
\emph{It was. The first time they had built every room as a cube, and it had been lovely, and the cubes had got
into everything. The second time they had built machines to prove things about the rooms, and the machines had
outgrown the rooms. Section~\ref{trees} tells it without the feelings.}\\
\textbf{maud:} third time we just say the room. and everything else has to follow from what we said\\
\textbf{Lumi:} That is Euclid's rule. It is a good rule. He did not have to compile his.

\section{
## The stack: three trees, and what carried
}
\label{stack}

\subsection{
### Three trees
}
\label{trees}

wildbang has been written three times in one month, by one person and an agent, on one machine: a Ryzen~7 5800X
and an RTX~3080. Each tree was begun because the one before had taught something it could not hold.

\begin{tabular}{llll}
\hline
 & \textbf{the first tree} & \textbf{the second} & \textbf{this one} \\
\hline
begun & 4 November 2026 & 9 November & 18 November \\
a maze is said as & records and closures, in Rust & terms, built in Rust & text: sentences of atoms \\
it is lowered to & tables of numbers & register machines & arrows \\
the card runs & one shader, written by hand & a shader made for each maze & a kernel made for each walk \\
the CPU runs & twins written by hand & Rust that was written out and built again & machine code made as it runs \\
what holds it true & formulas, and maud's eye & a ledger of checks & the gate, to the byte \\
\hline
\end{tabular}

\paragraph{
#### The first tree: cubes, and films
}

Every room was a cube in some chart, $[-1, 1]^3$, and a corridor between two faces was one matrix: reflect in the
face, then apply a symmetry of the cube. A maze was compiled to tables, and one tracer of thirteen hundred lines,
written by hand, drew every maze from them; changing the maze needed no new shader. Curvature came from the
corridors. It had some eighty levels, each with a story told by Maud and Lumi, and it could make films: a film
was a fold over ticks of a fixed length, so that the same hands on the same ticks gave the same film, with its
sound. What it taught: derive, never patch (``many hacks replaced by one law is how you know it's right''); and
that the cube, which made everything easy, was in everything. A room that was not a cube was a guest.

\paragraph{
#### The second tree: machines that prove
}

A room became an intersection of constraints, and a kind of surface was recognised in a term, never declared.
Everything was lowered to register machines, in the language of SICP's fifth chapter \cite[ch.~5]{sicp}, and one
machine was the simulator's, was written out as Rust, was said in the card's own assembly so that the card gave
the simulator's bits, and was said as a shader for the window. An abstract interpreter ran each machine over what
was known of a maze and cut what could never run. Sine and the exponential were machines with proved bounds on
their error. What it taught: a region is its constraints and nothing else; knowing is worth as much as running.
What went wrong: twenty-seven thousand lines, four ways to run a machine, and a reduction that never finished.

\paragraph{
#### This tree: arrows
}

The third takes the second's one deep idea, that a program can be run on \emph{what is known of} its numbers,
and makes it the only mechanism. A text of bangscript is evaluated; what it does to numbers is written down as an
\emph{arrow}, a straight line of operations; and every way of holding a number (as an f32, exactly, as an
interval, with its slope, as what the card may give) is one more way of running the same arrow
(chapter~\ref{arrows}). The reference, the bound on its error, the cutting of what never runs, and the kernel
for each chip are then one thing done several ways, where the second tree had a pass for each.\footnote{Futamura's
first projection: an interpreter specialized to a program is that program compiled \cite{futamura}. Here the
interpreter is bangscript's, the specializing is done by running it in the writer, and what is known while writing
is had at once, never written. Futamura described the projections ``in Japanese in 1971'', and in English only in
1983.} When the steppers were made to take how a ray rises, and a quadric's formula became one sibling of a
ladder that meets a wall of any degree, every walk of the gallery lowered to the same arrows as before, byte for
byte; the gate holds it so on every commit.

What this tree has not got back is said plainly, since a reader may want it: the first tree's stories and films,
and the second's exact bits on the card and its proved sine. This book's log is the first of those coming home.

\subsection{
### What carried
}

Some ideas were in all three trees, said three ways. They are what wildbang is, and the chapters lean on them.

\begin{itemize}
\item \textbf{Said once.} A thing is declared in one place and the rest is derived from it: the first tree
derived a corridor's matrix, the second a law's machine, this one everything that runs. Most of what went wrong
in any tree was one idea written in two places.
\item \textbf{A region is its constraints.} A room is the points where some inequalities hold. No constraint is
\emph{the} boundary, and no shape is the normal one that the others are measured against.
\item \textbf{A door is nowhere.} A maze is rooms and gluings; the space is what they present, and nothing asked
of the space can tell where the rooms were cut (section~\ref{union}). ``Portals are not primitives.''
\item \textbf{One walk.} The eye, a ray of light and a thing thrown go by the same law through the same doors.
What a walk is \emph{for} (a colour, a distance, a count of steps) is folded in from outside (chapter~\ref{mazes}).
\item \textbf{Exact, then lowered.} Whatever can be decided with fractions and polynomials is decided so, before
any number is rounded: a gluing is proved, not sampled.
\item \textbf{Light by one function.} A room that bends light says a Hamiltonian, and its equations of motion
are got by differentiating it, never written by hand (chapter~\ref{spaces}).
\item \textbf{Do not hide strangeness.} What cannot be is refused, and says why. Where a room's arithmetic may
break, the walk lights it red instead of looking away.
\item \textbf{One machine, measured.} Facts about the two chips come from the chips. A thing thought to be
faster is timed before it is believed (section~\ref{chips}).
\end{itemize}

\subsection{
### Time
}
\label{time}

In every tree so far a space was still. Its rooms were exact and proved, a crystal, and motion was done to it from
outside, a frame at a time: an eye moved, a number changed between two pictures. What moved was said nowhere, so it
was proved nowhere, and nothing of it was known while writing. A thing with a size could not go through a door, since
where it was, was no part of the space it was in.

So time is a coordinate, as the other three are. A space is of $x$, $y$, $z$ and $t$. What is still is what does not
mention $t$; what moves is a shape that lies aslant along it. The crystal stays a crystal, one dimension up: as exact,
and proved where it is read. A moment is a slice of it, and a picture is a slice seen from a point of the eye's own
curve. Nothing is moved: motion is shape (section~\ref{spacetime}), and what happens is where the shape changes
(section~\ref{union}).

The tree is part of the way there. Its engine keeps the four coordinates; a room, a patch and a chart may say $t$;
a gluing that says it is proved for every moment; and a walk is of the maze's slice at a moment, which is all a frame
says. So a crate is thrown from one room into the next as spaces and gluings, and nothing more; its gluing is said
once, and goes on through the doors by itself; and round a ring, where going round is waiting, the maze is found to
have a lap, and time is taken modulo it. But nothing thrown is stopped yet, and the window still moves its eye from
outside. The chapters say a space with time in it, and say where the tree stops.

\subsection{
### Two tracks, and the rung between
}

wildbang has two tracks. \textbf{What is said}: symbols, declarations, proofs, and the solvers and writers that work
on them. \textbf{What runs}: numbers in registers, and machines on a CPU and a card. A book is read on one track, a
chapter at a time, so each chapter builds both, a level at a time, and the rung between them. The machines are not
arrived at last, as they are in SICP's fifth chapter \cite[ch.~5]{sicp}: they begin in the first, as small as what is
said there.

\begin{itemize}
\item \textbf{Said.} The symbolic side, at a chapter's level.
\item \textbf{Run.} The machine side, at that level.
\item \textbf{Between.} The two ways across: \emph{lowering}, from what is said to what runs, and \emph{knowing},
from what runs back to what can be said of it; and what the crossing keeps.
\end{itemize}

Lowering and knowing are a pair, and the pair has a name, a Galois connection: what is known of a machine is the best
thing that can be said which every one of its runs stays inside \cite{cousot}. Sound, not complete.

\subsection{
### A room that teaches
}

The book is a classroom's syllabus. A chapter is a lesson, and ends in something a reader can now write, that runs,
and is seen. Its bangscript runs as the page is read: every form on these pages is said when the page is opened, and
what it came to is set under it. Some chapters say a library as they go, and what they say is what every program
uses: the book bears load.

Behind this page a maze is being walked, a ray a point, on the card. A walk is $\mathrm{start} ;
\mathrm{step}^n ; \mathrm{finish}$, and in a room that bends light each step marches by the room's
Hamiltonian $H(x, p)$, said once:\footnote{Paul Dirac, whose monopole is maze 15, was a man of few words: ``I was
taught at school never to start a sentence without knowing the end of it.'' Told at dinner that it was windy, he went to
the door to look, and then agreed.}
\[ \dot x = \frac{\partial H}{\partial p}, \qquad \dot p = -\frac{\partial H}{\partial x} \]

The window has four modes, and \S{} goes from one to the next.

\begin{enumerate}
\item The \textbf{index} of every markdown file here, as a tree: j and k pick one, Enter reads it.
\item \textbf{Read}, a file as a page: h, j, k and l move it, PageUp and PageDown a window, Home and End its top and
bottom; the wheel zooms, and the right button drags the page and throws it.
\item The \textbf{REPL}: bangscript said a line at a time, std used.
\item \textbf{Fly}, the page put away: W, A, S and D, Space and Ctrl move the eye, the mouse looks (click to take
it), \textless{} and \textgreater{} go through the mazes, Tab through the ways of walking.
\end{enumerate}

Esc quits, from any of them. A reader with no window has the book as text: \texttt{wildbang --evaluate
BOOK.bangex.md} writes it out with every answer under its form (Appendix~\ref{format}).

\subsection{
### The stage
}

What may be approximated is what cannot be told apart. A colour within about 4/255, or 8/255, of the truth is one
the eye takes for it; 1/255 is far below anything it can tell. And the eye reads over time, not a frame: at 60
frames a second it reads 8 frames as one picture, so it is enough that three pixels in four are within 8/255 by then.
That is \emph{the stage}: what the reader can tell apart, by eye and by mind. What is shown is measured against it;
bits are kept for what is held to the reference.

\subsection{
### The way through
}

Each chapter stands on the chapters before it and on nothing after, and says each idea in the lowest chapter that
can say it. Five chapters, as SICP has five, and a few examples grown through them, as SICP grows its own: a look
over the screen; a look with a knob and with time; a room seen from inside; light that bends; one room glued to
itself; two unlike rooms and the door between; and the classroom.

\begin{enumerate}
\item \textbf{Arrows, monoids and functors} (chapter~\ref{arrows}). History: from the algorithm to the category,
by way of vector spaces and representations. Stack: the vocabulary, the language, and the first library.
\item \textbf{Numbers} (chapter~\ref{numbers}). History: what a number has been, from a clay tablet to IEEE 754.
Stack: one operation on every kind of number, and what rounding does.
\item \textbf{Terms} (chapter~\ref{terms}). History: writing mathematics down, from words to letters to programs
that write programs. Stack: staging, and a machine that decides.
\item \textbf{Spaces} (chapter~\ref{spaces}). History: conics, light, curvature and gauge. Stack: what a room is
made of, atoms, charts and many points at once; time, a coordinate with the other three; and light that bends by
a Hamiltonian.
\item \textbf{Mazes} (chapter~\ref{mazes}). History: spaces made by gluing. Stack: rooms glued, doors between
them, and the walk; the one space they present, what moves in it and what happens; and the frame, a wavefront of
rays on both chips, full, held to the stage.
\end{enumerate}

The appendices say the two chips as they were read off this machine, the page these chapters are written in, and how to
work on the stack: the book is where a session begins.
