% book: BOOK.bangex.md
% Chapter 3 of the book: terms. What is said and how, and a machine that decides. Its third section is from
% src/lang/ (eval, known, forms, repeat, held, written), BAG/tangent.bang, src/writer.rs, src/known.rs, src/solve.rs
% and BAG/solve.bang; its verbatim blocks are what wildbang said on 2026-11-22 and 2026-12-01, run from the command
% line. History is held to notes (BOOK/history-notes.md, and the earlier tree's entries).

\chapter{
# Terms
}
\label{terms}

What is said, and how; and a machine that decides. Chapter~\ref{arrows} said what an arrow is and
chapter~\ref{numbers} what it is of. This chapter is about the writing itself. The history section follows
mathematics from sentences to letters to programs that take programs apart. The log visits a room whose wall is
one polynomial. The stack says how a text becomes an arrow: what is known while it is written and what only as
it runs, a slope found by running, a loop with fuel, what can be cut before a run, and rewriting as a search.

\section{
## Writing it down
}

% bang: use std tangent

\subsection{
### From sentences to letters
}

For most of its history mathematics was written in sentences. A problem in al-Khwarizmi's algebra, in Rosen's
English of 1831, begins: ``You divide ten into two parts: multiply the one by itself''. There is no $x$ in it,
and no sign for plus. The method is general; the writing is not, and every problem is worked afresh in words.

Letters came in two steps. ``Viète introduced the first systematic algebraic notation in his book In artem
analyticam isagoge published at Tours in 1591. He used vowels for the unknowns and consonants for known
quantities.'' That second sentence is the larger step: a letter for a number one \emph{knows}. With it one can
write not a problem but every problem of a kind, and solve them all at once. Descartes, in 1637, moved the
unknowns to the end of the alphabet and wrote powers as raised numerals, and the notation has hardly changed
since (chapter~\ref{dream}).

Here is what the letters buy. Every equation of the second degree with leading coefficient one is
$x^2 + bx + c = 0$ for some known $b$ and $c$. Add $(b/2)^2 - c$ to both sides, and the left side is a square:
\[ x^2 + bx + \left(\tfrac{b}{2}\right)^2 = \left(\tfrac{b}{2}\right)^2 - c, \qquad\text{that is,}\qquad
   \left(x + \tfrac{b}{2}\right)^2 = \tfrac{b^2}{4} - c \]
so $x + b/2$ is one of the two square roots of the right side. Al-Khwarizmi did this, ``completing the square,
for which he provided geometric justifications'', in six separate cases, since he had no negative numbers to
make them one. In letters it is a line, and it is every case.

\subsection{
### A term is a tree
}

What exactly is the thing on the page when we write $2x^3 - 3x^2 + 5$? It is not a number: it has an $x$ in it.
It is not yet a function either: two different writings can be the same function. It is a \textbf{term}, and
terms have an exact definition, of a kind that will recur.

\begin{definition}
The \textbf{terms} over some operations are defined by two rules: a number, or a variable, is a term; and if
$s$ and $t$ are terms and $\circ$ is one of the operations, then $(s \circ t)$ is a term. Nothing else is one.
\end{definition}

This is an \emph{inductive} definition: it says how to build every term from smaller ones, and that there are
no others. A term is a tree, its leaves numbers and variables, each branching an operation. Two things follow
at once. A function on terms can be defined by saying what it does to a leaf and what it does at a branching,
given what it did to the branches: \emph{structural recursion}. And a statement can be proved of every term by
proving it of the leaves and proving that it passes from the branches to the tree: \emph{structural induction}.
The \emph{value} of a term, once its variables are given numbers, is defined by the first: a leaf's value is
its number, and the value of $(s \circ t)$ is the value of $s$, $\circ$, the value of $t$. Theorem~\ref{inclusion}
was proved by the second.

Different terms may have the same value for every $x$, and yet not cost the same. A polynomial of degree $n$
written out in powers takes some $2n$ multiplications. Written nested, it takes $n$:
\[ a_n x^n + \cdots + a_1 x + a_0 = (\cdots((a_n x + a_{n-1})\,x + a_{n-2})\,x + \cdots)\,x + a_0 \]

\begin{lemma}
Let $h_n = a_n$, and $h_k = h_{k+1}\,x + a_k$ for $k$ from $n - 1$ down to $0$. Then $h_0$ is the polynomial's
value at $x$.
\end{lemma}

\emph{Proof.} By induction downwards, $h_k = a_n x^{n-k} + \cdots + a_{k+1}\,x + a_k$: it is so for $k = n$, and
if it is so for $k + 1$ then multiplying by $x$ and adding $a_k$ makes it so for $k$. At $k = 0$ that is the
polynomial. $\square$

The nesting carries William Horner's name, and he was among the last to find it.\footnote{Horner published on it
in 1819. Paolo Ruffini had it in 1809. Newton had it in 1669, Sharaf al-Dīn al-Ṭūsī in the twelfth century, Jia
Xian in the eleventh. Qin Jiushao's \emph{Mathematical Treatise in Nine Sections} (1247) solves cubic and quartic
equations by what his biographer calls ``the standard Chinese method''. Qin wrote that book while in mourning; a
contemporary called him ``as violent as a tiger''. Ruffini lost his chair for refusing an oath to the Cisalpine
Republic.} It is a fold (chapter~\ref{arrows}): carry $h$, and at each coefficient multiply by $x$ and add. For
$2x^3 - 3x^2 + 5$ at $x = 2$:

\begin{bang}
(let ((x 2)) (fold (lambda (h a) (+ (* h x) a)) 0 (list 2 -3 0 5)))
\end{bang}

So there are three things where school has one: the \emph{text}, marks on a page; the \emph{term}, the tree
the text is a writing of; and the \emph{value}. wildbang keeps them apart on purpose (section~\ref{stack-terms}).
Cost belongs to the term. Truth belongs to the value. And a text is only ever one way of writing a term down.

\subsection{
### The calculus, as rules on terms
}

The calculus was found twice, and both times it was found as a set of rules for pushing symbols.
\footnote{Newton called a rate of change a fluxion. The plague closed Cambridge in the summer of 1665, and at
home in Lincolnshire ``he laid the foundations for differential and integral calculus''. He wrote it out in 1671,
``failed to get it published'', and it was not printed until 1736, nine years after his death. Leibniz's ``Nova
methodus pro maximis et minimis'' came out in the Acta Eruditorum in October 1684, in seven pages; ``most of the
notation in modern calculus is from Leibniz''.} The \emph{derivative} of a term is another term, the rate at
which the first one's value changes as $x$ does, and it is defined by structural recursion:
\[ D(c) = 0, \qquad D(x) = 1, \qquad D(s + t) = D(s) + D(t), \qquad D(s \times t) = D(s) \times t + s \times D(t) \]
Nobody needs to understand a limit to apply these. That is much of why the calculus could be taught: by 1748
there was a textbook of it for the young, Maria Gaetana Agnesi's, in Italian, and Émilie du Châtelet was putting
Newton into French.\footnote{Agnesi's \emph{Instituzioni analitiche ad
uso della gioventù italiana} was ``published in 1748'', written ``in Italian as a teaching text''. She was invited
to the chair of mathematics at Bologna; ``she never went to Bologna'', though her name stayed on its rolls ``for
forty-five years''. Du Châtelet ``began work on the translation in 1745'' and died in September 1749; ``The
complete work appeared in 1759.'' Euler's \emph{Introductio in analysin
infinitorum} is of the same year as Agnesi's book; in its seventh chapter he puts, ``for brevity'', the letter $e$
for the number 2.718281828459\ldots}

The rules connect to chapter~\ref{numbers} exactly. There, a number with a slope beside it was a dual number
$a + b\varepsilon$, and multiplying two of them gave $ac + (ad + bc)\,\varepsilon$.

\begin{theorem}
\label{derivative-by-running}
Let $t$ be a term in $x$ built with $+$ and $\times$. Its value on the dual number $x + \varepsilon$ is its
value at $x$, plus the value of $D(t)$ at $x$, times $\varepsilon$.
\end{theorem}

\emph{Proof.} By structural induction. A number $c$ has value $c + 0\,\varepsilon$, and $D(c) = 0$. The variable
has value $x + 1\,\varepsilon$, and $D(x) = 1$. For a sum, add the two values the branches have by induction; the
parts beside $\varepsilon$ add, as $D(s) + D(t)$ says. For a product, multiply them: the part beside
$\varepsilon$ is the value of $D(s)$ times the value of $t$, plus the value of $s$ times the value of $D(t)$, by
the rule for multiplying dual numbers; and that is the value of $D(s \times t)$. $\square$

So there are two ways to a derivative, and they agree: rewrite the term by Leibniz's rules and then run it; or
leave the term alone and run it on pairs. wildbang does the second, everywhere. A slope is never written in any
text of this book.

\subsection{
### Programs that take programs
}

A program is a text too, and a term, and so one program can be given another to work on. Among the first programs
to take programs were tools for the people who wrote them. Kathleen Booth ``co-wrote the first assembly
language'', names in place of numbers for a machine's instructions. Grace Hopper went further and had a program
write the instructions: ``In 1952 she had an operational compiler.'' She said of it: ``I had a running compiler
and nobody would touch it.''\footnote{Frances Allen made a science of what a compiler may do to a program without changing what it
computes: her work ``laid the conceptual basis for systematic analysis and transformation of computer programs'',
and she ``in 2006 became the first woman to win the Turing Award.''}

A compiler translates. A subtler machine \emph{specialises}. Suppose a program takes two inputs, and one of
them is known now and the other only later. Everything in the program that depends only on the known input can
be done now, once, and what is left is a smaller program that takes only the other.

\begin{definition}
A \textbf{specialisation} of a program $p$ of two inputs to a value $a$ of the first is a program $p_a$ of one
input with $p_a(y) = p(a, y)$ for every $y$. A program that makes $p_a$ from $p$ and $a$ is a \textbf{partial
evaluator}.
\end{definition}

Take the fifth power: multiply by $x$, four times over. The count, four, is known when the program is written;
$x$ is not. In bangscript the going-round is a fold over a list that is known while writing, so it is done
while writing. This is what the card is then given, and there is no loop in it:

\begin{verbatim}
$ wildbang "(lambda (x) (fold (lambda (so-far k) (* so-far x)) x (range 4)))" --device 3080 --kernel
    let v0: f32 = given[point];
    let v1: f32 = bitcast<f32>(bitcast<u32>(v0 * v0) | shape.zero);
    let v2: f32 = bitcast<f32>(bitcast<u32>(v1 * v0) | shape.zero);
    let v3: f32 = bitcast<f32>(bitcast<u32>(v2 * v0) | shape.zero);
    let v4: f32 = bitcast<f32>(bitcast<u32>(v3 * v0) | shape.zero);
    gave[point] = v4;
\end{verbatim}

Yoshihiko Futamura saw in 1971 where this leads \cite{futamura}. An \emph{interpreter} is a program of two
inputs: a program text, and that program's own input. Specialise the interpreter to a text, and what is left
is a program that does what the text says, with the interpreting gone: the text, compiled. That is the first of
his three projections. The whole of wildbang's compiler is that sentence, done once: bangscript's interpreter
is run on a text with the numbers of the run left as unknowns, and what it writes down is the kernel.

\subsection{
### A language that always answers
}

There is a price for a language in which programs can loop as they like: it is a theorem that no program can
decide, for every program of such a language, whether it will ever stop. A page that ran its own examples
could then hang. Bangscript gives up the freedom and takes the guarantee.

\begin{theorem}
\label{every-program-ends}
Suppose every function of a program may mention only names said before it, every loop goes over a list or has
a bound that is a number known before it starts, and every operation ends. Then the program ends.
\end{theorem}

\emph{Proof.} Number the functions in the order they are said. The first mentions no function, so applying it
is finitely many operations and loops over things already known to be finite: it ends. If every function
before the $k$th ends whenever it is applied, so does the $k$th, since its body applies only those, a bounded
number of times. By induction every function ends, and the program is one more. $\square$

The proof is the one for Euclid's algorithm again: something is finite, and is used up.

\subsection{
### What we took
}

\begin{itemize}
\item \textbf{From Viète}: a letter for what is known. In bangscript the line between what is known while
writing and what is known only as the program runs is the most important line there is.
\item \textbf{From the inductive definition}: a term lives once, is built only by its rules, and is taken
apart only by structural recursion. Text, term and value are three things.
\item \textbf{From Clifford, by way of Leibniz}: a derivative is got by running on pairs
(Theorem~\ref{derivative-by-running}), never by rewriting.
\item \textbf{From Futamura}: lowering is evaluating. There is no compiler apart from the interpreter.
\item \textbf{From Euclid again}: every program ends, because every loop says its bound
(Theorem~\ref{every-program-ends}).
\end{itemize}

\section{
## Bangeology log: a wall of one polynomial
}

\subsection{
### Entry 7: four pinches
}

% bang: fresh
% bang: use std binding

\emph{Bangeoneer's log, seventh day. Maze 20, Cayley's cubic room, walked by leaps.}

\emph{A room like the inside of a rounded tetrahedron. Its wall is one smooth sheet, and in four places the
sheet comes to a point.}\\
\textbf{maud:} how many walls does this room have\\
\textbf{Lumi:} One. Read the sentence.\\
\emph{The room's sentence was $4(x^2 + y^2 + z^2) + 16xyz \le 1$. That was all of it.}\\
\textbf{maud:} one inequality. one wall. but it has CORNERS\\
\textbf{Lumi:} It has four points where the wall faces no way at all. Fly up to one.\\
\emph{She did. The tiles drew together toward the point, and past it the wall opened out again into a horn, and
the point itself was lit red.}\\
\textbf{maud:} its red. is it dangerous\\
\textbf{Lumi:} It is where I cannot tell you which way the wall faces, because at that one point the slope of
the polynomial is nothing in every direction. So I do not pretend. I light it.\\
\textbf{maud:} and how do u know theres four. did u fly around and count\\
\textbf{Lumi:} I solved for them, in intervals, before you opened the door: every box that could hold such a
point was halved until it held exactly one or provably none. Then I asked what the simplest point in each box
was. They are at a half, a half, a half, with an odd number of the signs turned.\\
\textbf{maud:} u did all that before i came in\\
\textbf{Lumi:} The room is a term. Everything that can be known from a term, I know before anything runs.

\begin{figure}
(sized 15 11 (ink-walk 20 1))
\caption{Cayley's cubic room (maze 20), looking into one of its four pinches. The whole room is the one
inequality $4(x^2 + y^2 + z^2) + 16xyz \le 1$.}
\end{figure}

\subsection{
### Entry 8: where did the loop go
}

\emph{Bangeoneer's log, eighth day. Maze 20 still. Maud is writing in the margin.}

\textbf{maud:} i wrote a thing and i think i broke the rules and nothing told me off

\begin{bang}
(set power (lambda (n x) (fold (lambda (so-far k) (* so-far x)) 1 (range n))))
(power 5 2)
(power 0 2)
\end{bang}

\textbf{Lumi:} Which rule?\\
\textbf{maud:} the no going round forever rule. power goes round n times and i never said how big n is\\
\textbf{Lumi:} You said it when you called it. Five. By the time anything runs, the going-round is over: I did
it while reading you. What runs is five multiplications in a row.\\
\textbf{maud:} but what if n is something i only find out later. like how far a ray went\\
\textbf{Lumi:} Then \emph{range} cannot make its list, and I refuse, and say why. A list has to have a length
when I write it down, because the thing I am writing is a straight line, and a line has a length.\\
\textbf{maud:} so theres two kinds of knowing. stuff u know when u write, and stuff the ray knows when it runs\\
\textbf{Lumi:} And two words for choosing, one for each. \emph{if} chooses while I write. \emph{choose} is
written down, and the ray chooses.\\
\textbf{maud:} what happens if i give if a thing only the ray knows\\
\textbf{Lumi:} Try it in section~\ref{stack-terms}. It is one of the two things in this book that are
\emph{meant} to be refused.

\section{
## The stack: from a text to an arrow
}
\label{stack-terms}

This section says how a text becomes an arrow: a term and its text, the one abstraction the language has, what
is known while a text is written and what only as it runs, lowering as evaluation in the writer, a slope found
by running, a loop with fuel, what can be cut before a run, and rewriting as a search whose steps are data.

% bang: fresh
% bang: use std tangent

\subsection{
### Terms, and their text
}
\paragraph{
#### A term, and its text
}

A \textbf{term} is a thing as it is said, and it lives once: equal things are equal, and its properties are in how it is
made, not checked after. A \textbf{text} is a term as it is written. The stack has several languages, and each is
read into terms and said back as one way of writing them: read again, it is the same term. An atom of a room is a
polynomial kept with its leading coefficient one, so a positive multiple of it is the same atom, made so as it is
read:

\begin{verbatim}
$ wildbang --atom "2x² + 2y² + 2z² ≤ 8, z ≥ 0"
x² + y² + z² ≤ 4, z ≥ 0

x² + y² + z² ≤ 4
  kept as  x² + y² + z² − 4 ≤ 0, of degree 2: a quadric
  slope    (2x, 2y, 2z)
\end{verbatim}

That every text said and read again is the same term is one property, and it holds a whole grammar. It is how the
languages of the stack kept their shape across sessions: bangscript, the sentences of atoms, the maze language, the
solver's rules. What was typed round them, and never said back, did not keep its shape.

A word means one thing. In an earlier tree the maze language's \emph{by} meant two, and that was its one bug.

\paragraph{
#### One abstraction
}

Bangscript has one abstraction, \emph{lambda}: a function of names, applied by putting it first in a list. A
definition is a naming, \emph{set} for the rest of a text and \emph{let} for one expression; a \emph{record} names
values by key. A family is a function of its parameters, and a member its application.

\begin{bang}
(let ((x 3) (y 4)) (sqrt (+ (square x) (square y))))
(get (record (at (list 0 0 1)) (room 2)) room)
\end{bang}

A function does not see itself. There is no recursion and no fixed point: what would recur is a fold over something
known, or an iteration with a bound. So every text ends, and the language is total. What is lost is little, since a
bound can always be said; what is gained is that every loop has one, by construction, and that a page can say its
bangscript as it is read.

\subsection{
### Staging
}
\paragraph{
#### Known while writing, and the run
}

Some of what a text says is known while it is written, whatever the run is given: a number said, a list, how long a
list is, whether a term is nothing. That is had at once and never written. The rest is only known as the text runs:
a number or a truth of the run. The language is \textbf{staged} by that line, and two forms stand on either side of
it: \emph{if} chooses as the text is written, by a truth known then; \emph{choose} chooses as it runs, and is written.

\begin{bang}
(if (empty? (list)) 1 2)
(exactly (fold + 0 (range 101)))
(iterate 4 (lambda (x) (* x x)) 2)
(if (above 2 1) 1 2)
\end{bang}

The last is refused, and the language says why: a truth of the run cannot choose what is written. That is chapter
1's lesson of the filter again, at its root. It is SICP's analysis and execution \cite[§4.1.7]{sicp} drawn as a line through
the language itself: what is analysed once is everything known while writing, and what is executed is the arrow.

\paragraph{
#### Lowering is evaluating in the writer
}

The \textbf{writer} is a representation whose numbers are the values of an arrow being written, so that to say an
operation on them is to write it. A text is lowered to an arrow by evaluating it in the writer: its names are
evaluated away, a function applied is its body with its names standing for what it was given, every choice while
writing is made, and what is left is a line of operations on numbers.

\begin{lemma}
Lowering keeps what was said: a text evaluated in the writer, and the arrow it writes then run on Float32, gives the
bits the text gives evaluated on Float32 directly.
\end{lemma}

The writer simplifies nothing. It does not write $x \times 0$ as $0$, since that is not so where $x$ is infinite, nor
NaN. Leanness comes from never writing a term that is nothing as said, which the text decides from what is known:
a slope's term that is nothing is not written, and nothing made of it is. An operation said twice is made once, so
the line says what is computed, not how often it was written. A product and a sum, lowered and compiled for the 5800:

\begin{verbatim}
$ wildbang "(lambda (a b c) (+ c (* a b)))" --at a=2,b=3,c=4
kernel     20 instructions
registers  2 of the 16 ymm, held at once
value      10, in each of 8 lanes
reference  10: every lane agrees, bit for bit
error      nothing: nothing in the numbers as f32 holds them, nothing from the arithmetic
ready      after 6 cycles, by the longest chain of its operations' latencies
\end{verbatim}

\subsection{
### Running a text
}
\paragraph{
#### A slope, by running
}

A slope is never said in a text. The tangent functor runs a function on pairs, a value beside how it moves, and so to
sample is to differentiate. The functor is said in the language (BAG/tangent.bang), a record of what each operation
does to a pair, and \emph{pushed} takes a function through it: the function written into an arrow of its own, that
arrow run in the tangent at a point along a way.

\begin{bang}
(pushed square 3 1)
(pushed (lambda (p) (dot p p)) (list 1 2) (list 1 0))
\end{bang}

The square at three is nine and moves six as three moves one; the length squared of $(1, 2)$ moves two along the
first axis. The chain rule is composition (Lemma~\ref{chain-rule}), so nothing more is needed for a function of functions. A room
that bends light (chapter~\ref{spaces}) says a Hamiltonian and nothing else: its rates, Hamilton's equations, are this.

\paragraph{
#### A loop with fuel
}

A \textbf{repeat} takes a state through a step at most $n$ times, $n$ known while writing; each lane ends where a
test holds of the state a turn is given, and keeps that state through the turns after. It is SICP's controller
\cite[§5.1]{sicp}: a test, a branch, and a loop, here with fuel.

\begin{bang}
(repeat 10 (lambda (s) (* s 2)) (lambda (s) (above s 10)) 1)
(repeat 3 (lambda (s) (* s 2)) (lambda (s) (above s 10)) 1)
\end{bang}

With fuel enough it ends at sixteen, the first state past ten; with three turns it runs out at eight, not ended.
Newton's square root (SICP 1.1.7) is such a loop: a guess, a step that improves it, and a test that it is good enough.

\begin{bang}
(set improve (lambda (g) (/ (+ g (/ 2 g)) 2)))
(set good-enough? (lambda (g) (above 1/1000000 (abs (- (square g) 2)))))
(repeat 20 improve good-enough? 1)
(repeat 2 improve good-enough? 1)
\end{bang}

With fuel enough it is the root of two, as near as f32 holds it; with two turns it is still on its way. What
a repeat means is its unrolling: each turn the step, and every number kept where the end held. A representation may
hold it its own way (the reference stops a lane at its end, the chips loop) and answer to the unrolling.

\begin{lemma}
Where every lane has ended within $k$ turns, $n \ge k$ turns give what $k$ give: $\mathrm{step}^n = \mathrm{step}^k$.
So the reference may stop at a walk's end, and draw the same bits.
\end{lemma}

A walk is such a loop: $\mathrm{start} ; \mathrm{step}^n ; \mathrm{finish}$, the step's keep being Maybe's bind, the
step its Kleisli arrow. Chapter~\ref{mazes} walks it.

\subsection{
### Before a run
}
\paragraph{
#### What can never run, cut
}

To say where an arrow's inputs lie before it runs is to narrow it, and what can never run is cut (chapter~\ref{numbers},
Narrowed). A
choice whose truth is known is the number chosen, and the comparison that made it is not written. Told that $x$ lies
between two and three, a choice between a root and a negation keeps only the root:

\begin{verbatim}
$ wildbang "(lambda (x) (choose (above x 1) (sqrt x) (- 0 x)))" --within "x=2..3" --at x=2.5
within     x=2..3: 1 operations, of 4, are left
value      1.5811388, in each of 8 lanes
reference  1.5811388: every lane agrees, bit for bit
\end{verbatim}

That is partial evaluation. An interpreter specialised to its program is the program compiled: Futamura's first
projection \cite{futamura, jones-gomard-sestoft}. A walk's text, interpreted, its step said again at every turn a ray takes, takes seconds a point; evaluated once into arrows, and
those cut by what is known, it is a kernel that takes nanoseconds. And what is kept of a kernel is kept by its arrow,
not its text: the knobs the 5800 runs a walk best by are found once and kept under the digest of the walk's arrow,
whatever text wrote it.

\paragraph{
#### Derivations as data
}

An \textbf{affordance} is an offer with a promise. Here it is a rule, and a rule is data: two expressions, read by the
same parser as any program, saying that whatever fills their holes they come to the same number. An expression of the
first shape may be rewritten to the second.

\begin{verbatim}
(rule commute-sum (+ a b) (+ b a))
(rule regroup-sum (+ (+ a b) c) (+ a (+ b c)) bits-may-differ)
(rule fuse-multiply-add (+ (* a b) c) (fma a b c) bits-may-differ)
\end{verbatim}

A rule is held to every way of taking it: as numbers, as f32, on each chip. One that rounds differently says so,
\emph{bits-may-differ}, and is taken only where that is allowed. What a form costs is not read off its text: the form
is lowered to an arrow, where a value two things want is made once, and counted there.

The solver searches. A rewrite that saves nothing may open the way to one that does, so it does not take the first
that helps: it looks out from the cheapest form it has met, one rewrite at a time, keeps the best, and has fuel, so it
ends. A greedy solver gets stuck; this one goes on past forms that cost no less. Its way is kept, and said:

\begin{verbatim}
$ wildbang "(lambda (a b c d) (+ (* a b) (+ (* a c) d)))" --minimize instructions --at a=2,b=3,c=4,d=5
minimize instructions: 4 to 2, in 2 steps. 26 forms met; every form the rules reach
  fuse-multiply-add: (+ (* a b) (+ (* a c) d)) to (fma a b (+ (* a c) d))
    which leaves 3 instructions
  fuse-multiply-add: (+ (* a c) d) to (fma a c d)
    which leaves 2 instructions
\end{verbatim}

A derivation is data, with its steps: a wall of the classroom can show it.
