% book: BOOK.bangex.md
% Appendix D: contribution guidelines. Thin on purpose: what a session needs to begin, and the few rules that hold.

\chapter{
# Contribution guidelines
}
\label{contributing}

For whoever works on the stack next, a person or an agent. Kept thin: what is here is what holds, and what was is in
git.

\section{
## Beginning
}

Read this book. Then \texttt{git log --oneline}: each message says what changed and why, and the history is a history
of verdicts. Then the head comment of any file you touch, which says what the file is for. Nothing else is kept beside
the code: no notes, handovers or plans, which drift from what they describe. Git remembers what was; the tree keeps
only what is. The one file of notes is the book's own, \texttt{BOOK/history-notes.md}: what its history rests on.

\section{
## Running
}

\begin{verbatim}
wildbang                              the window, flying; F1 to the index, Enter reads a page
wildbang --window --read BOOK.bangex.md   the window, reading this book
wildbang < BAG/first.bang             a program, run and held
wildbang --picture l.ppm < BAG/look.bang
wildbang --maze list                  the gallery, and its weavings
wildbang --maze 17 --weave 1 --device 3080 --picture w.ppm
wildbang --maze 24 --moment 3/2 --picture b.ppm    a maze that says t, at a moment
wildbang --window --maze 9            fly; F1 cycles index, read, REPL, fly
wildbang --read BOOK.bangex.md        a page said back as rows
wildbang --evaluate BOOK.bangex.md    the book written out as text, every answer under its form
wildbang --help                       every argument
\end{verbatim}

\section{
## Holding a change
}

A change is held before it is kept: \texttt{cargo test}, \texttt{cargo clippy --all-targets} and \texttt{cargo fmt}
(140 wide, never by hand). Then the gate, \texttt{TOOLS/gate/gate.sh}: \texttt{--edit} in seconds, \texttt{--slice}
with every walk drawn on both chips and held to the baseline byte for byte, \texttt{--pass} for a new baseline. Every
commit carries the gate's summary, \texttt{GATE.bangex.md}, written by the gate, so each commit holds its own verdict.
A baseline is not holy: a picture that moves may be a fix, and the commit that means it says so. Commit at points that
are held, in small slices, each leaving something that runs and can be seen. The harness's own folder,
\texttt{.claude/}, is never committed.

\section{
## Principles
}

\begin{itemize}
\item \textbf{Said once.} Everything else is a representation of it: the arrow is the primitive, and every way of
holding a number is a functor out of it (chapter~\ref{arrows}).
\item \textbf{Make it impossible to say the wrong thing.} A maze, a gluing, a door is had only by reading and proving it;
what cannot be is refused, and says why.
\item \textbf{What holds by construction is not tested again}; what is tested is what could fail. Where a thing can
be made to hold by how the code is made, it is made so, and said in prose where it is made. A test is a battery, a
property of all there is of something (every maze, every page, every turn a lane can end on), or two siblings held
together; never a few points tried.
\item \textbf{A name earns its place by deleting a case.} A new kind is one more model or functor, never a branch on
kinds.
\item \textbf{Facts about the chips come from the chips}, or from the makers' documents on the shelf, cited (the
references); never from memory.
\item \textbf{Ideas from the legacy, never its code}: \texttt{references/wildbang-legacy}, its master, is mined for what
it learned, by name, when a chapter asks.
\end{itemize}

\section{
## Writing the book
}

Every chapter has three sections, and each is written to be read without the other two.

\begin{itemize}
\item \textbf{History and mathematics.} Ideas first: what the problem was, what was found, and the thing itself,
with its definition and a proof or two from the axioms, done slowly, in ordinary mathematical English. It ends
with \emph{What we took}: one line for each idea, saying what it became in the tree. Lives, quotations and
anecdotes go in footnotes.
\item \textbf{The bangeology log.} Two to four entries, each a subsection. maud writes lowercase and fast; Lumi
is calm and exact; lines in italic are nobody's, and only say what happened. An entry is in a maze of the gallery,
named by its number, and may draw it in ink. It may reason about a little bangscript, and need not. Nothing in it
is false of the maze: what maud sees is what the walk draws.
\item \textbf{The stack.} wildbang as a manual says a machine: what is said, what runs, and the rung between. Its
bangscript runs; a block that provides a library is that library.
\end{itemize}

History is held to notes, by the method of the earlier tree (\texttt{references/wildbang-legacy/HISTORY/}): every
sentence of history rests on a page's own words, kept under the page's address in \texttt{BOOK/history-notes.md}
or in that tree's entries. Pages are asked for by address, from sites agreed with maud (MacTutor, Wikipedia, a
publisher's own page), and nothing of maud or the project goes into a request. What no page bore out is left out,
however good the story; what is written from memory and not yet checked ends in a dagger. A date is not worked
out by subtraction, and a quotation is not trimmed to fit a sentence. The people the first notes passed over are
looked for on purpose: the record is narrower than the mathematics was.

Before a change to the book is kept, \texttt{wildbang --evaluate BOOK.bangex.md} is run and read: it must say
nothing in red but the two forms the book means to be refused.

\section{
## Maudonomics
}

\begin{itemize}
\item \textbf{maud's eye is the stage} (section~\ref{stage}): what may be approximated is what it cannot tell apart, about 4/255 to
8/255 of a colour, read over 8 frames, not one. Bits are kept for what is held to the reference.
\item \textbf{maud's eye is a judge too}, and of what is seen and felt a better one than a test: a page, a picture,
how the eye flies. Such things are looked at, not tested.
\item \textbf{The gate is a finger pointing at the moon.} It says a thing is as it was, not that it is right; a more
principled saying that moves a picture may have found the picture wrong.
\item \textbf{maud's reading speed is the speed limit.} A slice is as large as can be read.
\item \textbf{The book is maud's.} An agent may draft it; maud rewrites. A library goes into the book only where its
definitions are the lesson.
\item \textbf{Tools wait for a chapter that needs them.} A feature no page asks for is a side quest.
\end{itemize}

\section{
## Words
}

A word means one thing, as a thing is said once: where one has come to mean two, one of the two takes another word.
The reader is a layer of its own, and keeps LaTeX's words where they are LaTeX's: its rules are lines on a page.

\begin{itemize}
\item \textbf{said, run, between}: the two tracks, and the rung; \textbf{lowering, knowing}: the two ways across.
\item \textbf{arrow}: a typed function; \textbf{field}: an arrow out of a space, a \textbf{region}, a \textbf{scalar field} or a
\textbf{look} as it gives a truth, a number or a colour; \textbf{ray}: an arrow into a space from a number of its own,
how far along it: a curve.
\item \textbf{time}: the coordinate $t$, with $x$, $y$ and $z$; not a ray's own number, and not a window's frames.
\textbf{moment, slice}: a value of $t$; a space at it. \textbf{still}: not mentioning $t$. \textbf{lap}: how much
later what goes round a ring is itself again; a maze's moments are taken modulo it.
\item \textbf{chart}: a space said otherwise, losing nothing; not \emph{frame}, which is a picture drawn.
\item \textbf{representation}: a way of holding a thing that makes some of it explicit.
\item \textbf{term}: a thing as it is said, living once; \textbf{text}: a term as it is written.
\item \textbf{room, maze, gluing, door}: one region; rooms and the gluings between; not \emph{portal}; one way through a
gluing.
\item \textbf{presentation, the space}: a maze as it is said; the one space it presents, never built.
\textbf{groupoid}: a maze's rooms and the arrows its doors make; a point of the space is a class under them.
\textbf{arrow} of a door: a point by its surface, taken to where it is in the next room; with its way back.
\textbf{body}: a space set in a hole of another, neither the host.
\textbf{seam}: a glued surface, no edge of the space; a gluing \textbf{goes on} through another its seam cuts.
\item \textbf{Hamiltonian}: what a room bends light by, $H(x, p)$; not \emph{light}, which is what it bends.
\item \textbf{rule}: an equation the solver and the compiler may rewrite by, held to every model by \texttt{--rules};
\textbf{rewrite}: one taking of a rule; not \emph{law}.
\item \textbf{sibling}: another way to the same answer, with its bound; \textbf{affordance}: the one chosen.
\item \textbf{[domain]}, a tag in a remark: a sibling that knows our case (a quadric's formula, a point that is a
fraction), offered as an affordance; the general way beside it stands without it, and a test holds them together.
\textbf{[junction]}: where the general way is not yet joined in, and what is there is the only way.
\item \textbf{the stage}: what the reader can tell apart; not a step of a plan.
\item \textbf{the 5800 and the 3080}, or \textbf{the CPU and the GPU}: the chips named in pairs.
\item \textbf{test}: a check of the code, run by \texttt{cargo test}.
\end{itemize}
