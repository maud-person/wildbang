% book: BOOK.bangex.md
% Chapter 2 of the book: numbers. What an arrow is of: one operation on every kind of number, and what rounding
% does. Its third section is from src/represent/, src/known.rs, and what --edges measured. History is held to notes
% (BOOK/history-notes.md, and the earlier tree's entries).

\chapter{
# Numbers
}
\label{numbers}

What an arrow is of. The arrows of chapter~\ref{arrows} are made of nine operations, and nothing in them says what
a number is. The history section is the nearly four thousand years it took to say; the log is two numbers going wrong;
and the stack says the kinds of number wildbang holds, each a functor out of the arrows, and what each tells about
the others.

\section{
## What a number is
}

% bang: use std tangent

\subsection{
### A tablet, and a proof
}

A clay tablet small enough to hold in one hand carries four numbers in base sixty: 1, 24, 51, 10. Read as $1 + 24/60 + 51/60^2 + 10/60^3$ they are the
length of the diagonal of a square of side one, right to about six decimal places.\footnote{The tablet is YBC
7289, written ``sometime between 1800 BC and 1600 BC''. Its value is ``off by less than one part in 2 million'',
``the greatest known computational accuracy obtained anywhere in the ancient world''. It is ``believed to be the
work of a student in southern Mesopotamia'': ``a `hand tablet' of a type typically used for rough work by a
student''. We do not know the student's name.} That length is the number whose square is 2, and the fraction on
the tablet is not it. No fraction is, and the proof is short enough to carry about.

\begin{theorem}
No fraction has square 2.
\end{theorem}

\emph{Proof.} Suppose one did. Write it as $p/q$ with $p$ and $q$ whole numbers that are not both even (if both
are, halve both, until one is odd). Then $p^2 = 2q^2$, so $p^2$ is even. An odd number squared is odd, so $p$
itself is even: $p = 2r$. Then $4r^2 = 2q^2$, so $q^2 = 2r^2$ is even, and $q$ is even too. Both are even, and we
said they were not. So there was no such fraction. $\square$

This is a \emph{proof by contradiction}: suppose the thing, follow where it leads, arrive somewhere impossible.
What it shows is strange. The diagonal of a square is certainly a length. If lengths are numbers, there are
numbers that are not fractions, and it took until 1872 to say what they are.

\subsection{
### Nothing, and less than nothing
}

Before the gaps between the fractions, two other absences had to become numbers: zero, and the numbers below
it. The rules for both were written down in India in 628, by Brahmagupta, in the language of money: a positive
number is a fortune and a negative one a debt.\footnote{Brahmagupta wrote the \emph{Brahmasphutasiddhanta} ``in
628'', ``at Bhillamala which today is the city of Bhinmal''. ``When zero is added to a number or subtracted from a
number, the number remains unchanged''. ``A debt minus zero is a debt.'' ``The product or quotient of two debts is
one fortune.''} A debt times a debt is a fortune: minus times minus is plus. For a long time that was a rule
one learned. It can be a theorem instead, and the way it becomes one is the way all of school arithmetic
becomes one: write down the few laws that are being used, and derive the rest.

\begin{definition}
A \textbf{field} is a set $F$ with two operations, $+$ and $\times$, and two different elements, $0$ and $1$,
such that: $F$ is a group under $+$ with unit $0$, and $a + b = b + a$; the elements other than $0$ are a group
under $\times$ with unit $1$, and $ab = ba$; and $a(b + c) = ab + ac$. The inverse of $a$ under $+$ is written
$-a$, and under $\times$, for $a$ other than $0$, it is written $1/a$.
\end{definition}

The fractions are a field. So are the real numbers, when we have them. The whole numbers are not: 2 has no
inverse under $\times$ among them. Three theorems, each from the laws alone:

\begin{lemma}
\label{times-zero}
In a field, $a \times 0 = 0$ for every $a$.
\end{lemma}

\emph{Proof.} $a \times 0 = a \times (0 + 0) = a \times 0 + a \times 0$. Add $-(a \times 0)$ to both sides:
$0 = a \times 0$. $\square$

\begin{lemma}
In a field, $(-a)(-b) = ab$: a debt times a debt is a fortune.
\end{lemma}

\emph{Proof.} First, $(-a)b + ab = ((-a) + a)\,b = 0 \times b = 0$ by Lemma~\ref{times-zero}, so $(-a)b$ is the
inverse of $ab$ under $+$: $(-a)b = -(ab)$. Using that twice, $(-a)(-b) = -(a(-b)) = -(-(ab))$. And the inverse
of the inverse of anything is the thing itself. $\square$

\begin{lemma}
\label{no-dividing-by-zero}
In a field, $0$ has no inverse under $\times$: there is no dividing by zero.
\end{lemma}

\emph{Proof.} Suppose $z$ were one: $0 \times z = 1$. By Lemma~\ref{times-zero} the left side is $0$. So $0 = 1$,
and a field's $0$ and $1$ are different. $\square$

So the oldest warning in arithmetic is not a convention that a bolder mathematician could lift. In anything
that obeys the laws of arithmetic, a quotient by zero cannot exist. A machine that gives one an answer anyway,
as every chip in this book does, has therefore left the laws of arithmetic, and section~\ref{exact-rounded}
says exactly where.

\subsection{
### Closing the gaps
}

What, then, is the diagonal of the square? The practical answer is very old: trap it. Archimedes did not say
what the circle's number is; he said what it lies between, and proved both sides.\footnote{``Archimedes
calculated lower and upper bounds 223/71 $<$ $\pi$ $<$ 22/7 in the 3rd century BC.'' In China, Liu Hui's
commentary of about 263 on the \emph{Nine Chapters} took a polygon of 96 sides for 3.14 and went on, by a rule
that reaches 3.141592514 at 6144 sides. He wrote: ``I read the Nine Chapters as a boy, and studied it in full
detail when I was older''; and of a problem he left open: ``Let us leave the problem to whoever can tell the truth.''} Two fractions with the unknown number between them are an \textbf{interval}, and an interval can be
made as narrow as patience allows.

The exact answer needed a new idea of what a number is. Augustin-Louis Cauchy, in 1821, said what it means for
a sequence of numbers to close in on something.\footnote{``When the values successively given to one variable
approach a fixed value indefinitely, so as to end by differing from it as little as one wishes, this last is
called the limit of all the others.'' Cauchy, \emph{Cours d'analyse de l'École royale polytechnique}, 1821. His
first example is an irrational number as the limit of the fractions that approach it.} But a limit has to
already be there to be approached, and among the fractions the limit of 1, 1.4, 1.41, 1.414, \ldots{} is not
there. Richard Dedekind filled the hole with the hole itself. Cut the fractions in two: on the left every
fraction that is negative or whose square is less than 2, on the right the rest. Nothing is at the cut. So
\emph{let the cut be the number}: ``we create a new, irrational number'', he wrote, ``which we regard as
completely defined by this cut''.\footnote{Dedekind ``published this in Stetigkeit und Irrationale Zahlen in
1872'', and ``recounts that the idea came to him on 24 November 1858''. A cut is a pair
of sets, and the idea needed sets to be things one may freely make. Georg Cantor said what a set is in 1895: ``any
gathering into a whole, M, of definite, well-distinguished objects m of our intuition or our thought''.} The
\textbf{real numbers} are all such cuts. They are a field, they are ordered, and they have no gaps: every
collection of them that is bounded above has a least bound. That last property is what makes calculus work, and
no machine has it.

\subsection{
### Numbers a machine can hold
}

A register holds a fixed number of bits, so it holds one of finitely many numbers. The scheme every chip now
uses is scientific notation in base two: a sign, 24 binary digits, and a power of two to scale them by. Konrad
Zuse's Z3, ``completed in Berlin in 1941'', already computed so: ``Binary floating-point, 22-bit, add, subtract,
multiply, divide, square root.'' The format both chips of this book hold was fixed later: ``The first IEEE
standard for floating-point arithmetic, IEEE 754-1985, was published in 1985'', and its 32-bit format, the
\textbf{f32}, is what both chips of this book hold \cite{ieee754}.

When the true answer of an operation is not one of the numbers a register can hold, the chip gives the nearest
that is. That is rounding, and it costs a law. The f32s are not a field:

\begin{bang}
(- (+ 16777216 1) 16777216)
(+ 16777216 (- 1 16777216))
\end{bang}

The same three numbers, added in two groupings, are 0 and 1. Addition of f32s is not associative: $2^{24} + 1$
is not an f32, the first grouping rounds it away, and nothing done afterwards brings it back. So a fact proved
of real numbers is not thereby a fact about what a chip computes, and the gap between the two is not noise to
be waved at. It is arithmetic, with its own theorems, and the rest of this section is three ways of doing that
arithmetic exactly.

\subsection{
### Arithmetic on what is known
}

\textbf{Intervals.} Archimedes's trap can be calculated with. If all that is known of $x$ is that it lies in
$[a, b]$, and of $y$ that it lies in $[c, d]$, then
\[ [a, b] + [c, d] = [a + c,\ b + d], \qquad [a, b] - [c, d] = [a - d,\ b - c] \]
and $[a, b] \times [c, d]$ runs from the least to the greatest of the four products $ac$, $ad$, $bc$, $bd$. The
rules were printed in 1931, by Rosalind Cicely Young, and were found again several times before Ramon
Moore's book of 1966 made a subject of them \cite{moore}.\footnote{Rules for calculating with intervals ``were
published in a 1931 work by Rosalind Cicely Young''. ``Independently in 1956, Mieczyslaw Warmus suggested formulae
for calculations with intervals'', and in 1958 Teruo Sunaga published a ``comprehensive paper on interval algebra
in numerical analysis''. Moore ``had the idea in spring 1958''. Young was ``the eldest daughter of the
mathematicians Grace and William Young''; her mother had taken a doctorate at Göttingen under Klein in 1895.}

\begin{theorem}
\label{inclusion}
Let an expression be built from numbers $x_1, \ldots, x_n$ by $+$, $-$ and $\times$. If each $x_i$ lies in an
interval $X_i$, the expression's value lies in the interval got by doing the same operations to the $X_i$.
\end{theorem}

\emph{Proof.} By induction on how many operations the expression has. With none, it is one of the $x_i$, which
lies in $X_i$. Otherwise it is $u \circ v$ for an operation $\circ$ and two smaller expressions, whose values
by induction lie in intervals $U$ and $V$. For $+$: if $a \le u \le b$ and $c \le v \le d$ then
$a + c \le u + v \le b + d$. The other two are checked the same way. $\square$

Look at the shape of that proof: a fact is checked for each operation, once, and then holds for every
expression. An interval is \emph{sound}: the truth is always inside. It is not \emph{tight}. For $x$ in
$[0, 1]$ the rules give $x - x$ the interval $[-1, 1]$, though the answer is always 0, because the rule for
$-$ does not know its two operands are the same number.

\textbf{Three truths.} Is $x$ above $\tfrac12$, when all that is known is that $x$ lies in $[0, 1]$? Not yes,
and not no. Arithmetic on what is known needs a third truth value, \emph{neither}, and a logic for it:
Kleene's \cite{kleene}.

\textbf{Numbers with a slope.} In 1873 William Clifford introduced numbers of the form $a + b\varepsilon$,
where $\varepsilon$ is a new thing whose square is 0. They add item by item, and multiply as brackets do:
\[ (a + b\varepsilon)(c + d\varepsilon) = ac + (ad + bc)\,\varepsilon + bd\,\varepsilon^2 = ac + (ad + bc)\,\varepsilon \]
These are the \textbf{dual numbers}. The part beside $\varepsilon$ in that product is the product rule of
calculus, and nobody took a limit.

\begin{lemma}
\label{dual-power}
For every whole number $n \ge 1$, $(x + \varepsilon)^n = x^n + n\,x^{n-1}\,\varepsilon$.
\end{lemma}

\emph{Proof.} By induction. For $n = 1$ both sides are $x + \varepsilon$. If it holds for $n$, then
$(x + \varepsilon)^{n+1} = (x^n + n\,x^{n-1}\varepsilon)(x + \varepsilon) = x^{n+1} + (x^n + n\,x^n)\,\varepsilon
= x^{n+1} + (n + 1)\,x^n\,\varepsilon$. $\square$

So putting $x + \varepsilon$ into a polynomial gives back the polynomial's value at $x$ and, beside
$\varepsilon$, its slope there. Carrying the pair through a whole program, one operation at a time, ``was
introduced by R. E. Wengert in 1964''. It is how every derivative in this book is got. The cube of 2 is 8, and
it moves at $3 \times 2^2 = 12$:

\begin{bang}
(pushed (lambda (x) (* x (* x x))) 2 1)
\end{bang}

\textbf{Programs run on what is known.} Run a program on intervals in place of numbers, and it says where its
answer lies for every input in a whole box at once. This is \emph{abstract interpretation}, ``formalized by the
French computer scientists Patrick Cousot and Radhia Cousot in the late 1970s'' \cite{cousot}.\footnote{``Together
with her husband Patrick, Radhia Cousot is the originator of abstract interpretation.'' She was born in 1947 ``in
Sakiet Sidi Youssef in the French protectorate of Tunisia'', and died in New York in 2014.} A program run so can
be found to have a branch no input ever takes; that branch can then be cut before the program runs.

\subsection{
### What we took
}

\begin{itemize}
\item \textbf{From the tablet}: a number said is exact. $1/3$ is a fraction until an operation of a chip takes
it, and what is known while a program is being written is reckoned in fractions.
\item \textbf{From the field's laws}: the f32s keep some and break others, so no law is assumed of them. A rule
that regroups a sum says that its bits may differ.
\item \textbf{From Archimedes and Young}: an interval, sound and not tight, is a way of holding a number; and
the theorem about it is proved an operation at a time.
\item \textbf{From Clifford}: a number beside its slope is a way of holding a number. Nothing is differentiated
by hand anywhere in the tree.
\item \textbf{From the Cousots}: what can be known of a program before it runs is found by running it, in a
representation that holds what is known.
\item \textbf{From all of them at once}: these are one mechanism. Each is a model of the same nine operations
(chapter~\ref{arrows}), and Theorem~\ref{inclusion}'s proof, one operation at a time, is the proof for each.
\end{itemize}

\section{
## Bangeology log: where the numbers stop
}

\subsection{
### Entry 5: the floor that ran out
}

% bang: fresh
% bang: use std binding

\emph{Bangeoneer's log, fifth day. Maze 21, a floor running out to where f32 does. Walked by the weave that
looks for the edge.}

\emph{A tiled floor under an empty sky, out to a horizon. Maud had been flying along it for some time.}\\
\textbf{maud:} lumi the tiles are getting bad\\
\textbf{Lumi:} Bad how?\\
\textbf{maud:} theyre not square anymore. some are fat. some are missing. and the horizon is going purple\\
\textbf{Lumi:} How far out are we?\\
\textbf{maud:} two thousand and a bit\\
\textbf{Lumi:} Two thousand and forty-eight. That is where I would have guessed.\\
\textbf{maud:} u GUESSED the floor would break\\
\textbf{Lumi:} The floor is fine. The floor is the points where $z \le 0$, out to for ever, and it is exact. What
is running out is the numbers we are standing on. Near 1 the f32s are a ten-millionth apart. Near two thousand
they are a four-thousandth apart, and we call a ray \emph{on} a surface when it is within a four-thousandth of
it. Out here a ray cannot step a hair without stepping a whole number.\\
\textbf{maud:} so the purple is\\
\textbf{Lumi:} The walk telling you it can no longer tell. It could have drawn you nice square tiles and been
wrong.\\
\textbf{maud:} rule one\\
\textbf{Lumi:} Rule one.

\begin{figure}
(sized 15 11 (ink-walk 21 7))
\caption{The floor that ran out (maze 21, walked by the weave \emph{f32-edge}): toward the horizon the walk
tints what it can no longer tell apart.}
\end{figure}

\subsection{
### Entry 6: we divided by zero
}

\emph{Bangeoneer's log, sixth day. Still maze 21. Rule two, broken on purpose, and written down where.}

\textbf{maud:} ok im doing it. for science\\
\textbf{Lumi:} Write it in the log first.\\
\emph{She did:}

\begin{bang}
(/ 1 0)
(/ 1 (/ 1 0))
(* 0 (/ 1 0))
\end{bang}

\textbf{maud:} one over zero is infinity!! and one over THAT is zero again. thats fine?? thats kind of nice
actually\\
\textbf{Lumi:} Look at the third.\\
\textbf{maud:} zero times infinity is... NaN. whats a NaN\\
\textbf{Lumi:} Not a number. It is what the chip says when there is no answer it could defend. You proved
this morning that zero times anything is zero. The chip has just told you that it is not always.\\
\textbf{maud:} so the proof is wrong\\
\textbf{Lumi:} The proof is about fields. This stopped being a field when you made the infinity. Ask it
something.

\begin{bang}
(above (* 0 (/ 1 0)) 0)
(above 0 (* 0 (/ 1 0)))
\end{bang}

\textbf{maud:} its not above zero. and zero isnt above it. so its zero\\
\textbf{Lumi:} It is not zero either. It is not above anything and nothing is above it. Every question you ask
it, it answers no.\\
\textbf{maud:} thats the saddest number ive ever met\\
\textbf{Lumi:} It is the most honest one. And it is why I check every comparison down here twice: a ray that
has gone NaN will tell you it has not hit the wall, and has not missed it, for as long as you care to ask.\\
\emph{They put the infinity back where they had found it.}

\section{
## The stack: every kind of number
}

This section says the kinds of number the stack holds, each a functor out of the arrows, and what each tells
about the others: the number as it was said, exactly; the f32 a chip holds, and what rounding does to it; where
a number lies; how wrong it may be; and what a device may give for it. Then what is known of an arrow before it
runs, which is one more kind of number; and the lanes a chip holds its numbers in.

% bang: fresh
% bang: use std

\subsection{
### Exact, and rounded
}
\label{exact-rounded}
\paragraph{
#### Said exactly
}

A number is said exactly: $-12$, $0.25$, $1/3$. It is a fraction, and the language keeps it as it was said, until an
operation takes it. What is known while writing is reckoned exactly, and \emph{exactly} reckons a whole expression
so, writing nothing:

\begin{bang}
1/10
(exactly (+ 1/10 2/10))
(exactly (+ 16777216 1))
(exactly (* 1/3 3))
\end{bang}

Exact arithmetic is the CPU's: big integers, fractions, proofs. Only results go to the card. A number said is the
truth the rest of this chapter measures against.

\paragraph{
#### What rounding does
}

A chip holds a number as an f32, IEEE 754's binary32 \cite{ieee754}: a sign, an exponent, and 24 bits of
significand. Between one
power of two and the next there are $2^{23}$ of them, evenly spaced, so the gap between neighbours grows with the
number: past $2^{24}$ it is 2, and not every whole number is an f32.

\begin{definition}
To round is to give the f32 nearest the true result, a tie to the even one. For an operation $\circ$ on f32s whose
result is neither too large nor too small to be held in full, $\mathrm{fl}(x \circ y) = (x \circ y)(1 + \delta)$ with
$|\delta| \le u = 2^{-24}$, the unit roundoff.
\end{definition}

The reference is f32 an operation at a time, as IEEE says each one rounds. So a number said becomes the f32 nearest
it when an operation takes it, and every operation rounds once:

\begin{bang}
(+ 16777216 1)
(- (* (sqrt 2) (sqrt 2)) 2)
(- (+ 100000000 1) 100000000)
\end{bang}

The first sum lands halfway between two f32s and goes to the even one; the root of two is the nearest f32 to it, and
its square is not two; the last sum loses the one entirely, which no rearranging after can bring back. So how a sum
of three is grouped is something: each grouping rounds a different pair first, and $(a + b) + c$ may lose what
$a + (b + c)$ keeps, which is why the solver's rule that regroups a sum says its bits may differ (chapter~\ref{terms})
\cite{goldberg}. Some answers
are no number at all: a quotient by nothing is infinite, and infinity less infinity is \emph{NaN}, which is above
nothing and below nothing.

\begin{bang}
(/ 1 0)
(- (/ 1 0) (/ 1 0))
(above (sqrt -1) 0)
(above 0 (sqrt -1))
\end{bang}

The error is often in the constants, not the arithmetic. One third is no f32: the nearest is a little more. Times
three, that rounds to one again, and the error is hidden; a fused multiply-add rounds once, at the end, and shows it:

\begin{bang}
(- (* 1/3 3) 1)
(fma 1/3 3 -1)
\end{bang}

Exact can ask this of a whole arrow: run as given, every number said is first lowered to the f32 a chip is given, and
the arithmetic from there is exact. Between that and the arrow run exactly as said lies what the constants cost,
before any arithmetic was done.

\subsection{
### One operation, on every kind of number
}

A representation says what a number is held as, what a truth is held as, and what each operation does to them:
a constant; $+$, $-$, $\times$, $/$; sqrt and floor; fma, a product and a sum with no rounding between; \emph{above},
giving a truth of the representation's own kind; \emph{choose}, a number by a truth; and a truth's own choice, from
which its logic is made. And a repeat of a bounded number of turns. Code said once over any representation is then
every one of these at once:

\begin{tabular}{lll}
\hline
\textbf{representation} & \textbf{a number is held as} & \textbf{a truth is held as} \\
\hline
Float32 & an f32, as IEEE rounds it & yes or no \\
Exact & a fraction, while one can be kept & yes or no, while known \\
Enclosure & an interval it surely lies in & yes, no or neither \\
Centred & over a box: at its middle, over it, and by its slope there, met & yes, no or neither \\
Erring & where it lies, and how far it was moved & yes, no or neither \\
Tolerant & the spread of what a device may give & yes, no or neither \\
Tangent & a value, and how it moves & as its values' kind \\
Ready & when it is ready on the 5800 & when it is ready \\
the writer & a value of the arrow being written & a value of it \\
\hline
\end{tabular}

\begin{theorem}
For any representation $R$, running an arrow in $R$ is a functor: what two arrows composed give in $R$ is what the
second gives of what the first gave. What two representations agree on for each operation, they agree on for every
arrow made of them.
\end{theorem}

So a fact about numbers is proved once, an operation at a time, and holds of every arrow. That is why a chip is held
to the reference an operation at a time, at the edges of f32, and every walk of the gallery is then held by what those
operations add up to. And a method needs no machinery of its own where a representation holds it: Krawczyk's step,
which proves where a wall pinches, is Newton's map $x - Y F(x)$ said once in bangscript and run in Centred, whose
meeting of a number's interval with its middle plus its slope times the box's reach is Krawczyk's operator
(BAG/singular.bang).

\subsection{
### What can be known of a number
}
\paragraph{
#### Where a number lies
}

An \textbf{enclosure} is an interval that a number surely lies in \cite{moore}. Over a box of inputs, each an interval, every
operation gives the interval of every result it could have, with nothing rounded; so an arrow run on enclosures says
where its answer lies for every point of the box at once.

\begin{theorem}
An enclosure is sound: if each input lies in its interval, the arrow's true answer lies in the interval it comes to.
\end{theorem}

It is not tight. The interval of $x - x$, where $x$ lies in $[0, 1]$, is $[-1, 1]$, though the answer is always
nothing: an interval forgets that both sides are the same number. The narrower the box, the less it forgets, which is
why a bound over a box is tightened by splitting it. How a thing is said matters too: over the same box, $x(1 - x)$
encloses $[0, 1]$, but said as $\tfrac14 - (x - \tfrac12)^2$, the one $x$ said once, it encloses $[0, \tfrac14]$, which
is where it lies. Equal as numbers, they are not equal as enclosures.

A truth over a box is of three kinds: \emph{yes} where it holds at every point, \emph{no} where at none, and
\emph{neither} where it holds at some. That is Kleene's logic of three values \cite{kleene}. A choice by neither may be either
number, and its enclosure is the hull of both. An interval that may hold no number says so, and nothing is decided by
comparing it:

\begin{theorem}
Where an enclosure may be no number, every comparison with it is neither.
\end{theorem}

\paragraph{
#### How wrong f32 can be
}

\textbf{Erring} holds a number as two things: the interval its true value lies in, and how far rounding may have
carried the f32 from it. Each operation carries the error its operands came with through itself, and rounds once
more. So an arrow comes to a bound on its error over a whole box of inputs, proved from the arithmetic, not sampled.
A product with nothing carries nothing through and rounds nothing: its bound is nothing, with no rule to say so.

\begin{definition}
A number said or given anywhere in an interval $[a, b]$, lowered to f32, is off by at most $u \cdot \max(|a|, |b|)$
and a hair for what is too small to be held in full; an operation's result by what its operands carry through it,
plus as much again for its own rounding, of its largest magnitude. Where that magnitude may lie past f32's greatest
number the result is an infinity, and has no bound.
\end{definition}

Erring is said in the language, and nowhere else (BAG/erring.bang): a record of what each operation does to a number
held beside its bound, the tangent's rules with nothing let to cancel and one rounding more. Each rule, lowered once
and run on intervals, is what the stack knows of an arrow before it runs. And a function run in the record, written,
is an arrow from a point to its bounds, and that arrow enclosed over a box is how far f32 may be anywhere in it: two
functors composed. A ball's atom, $x^2 + y^2 + z^2 - 9$, over the cube from $-8$ to $8$ each way, is no farther from
what f32 has for it than this, a bound said exactly, about seven parts in a hundred thousand:

\begin{bang}
(use erring)
(first (off-over (lambda (p) (- (dot p p) 9)) (list (list (list -8 -8 -8) (list 8 8 8)))))
\end{bang}

Erring is what the stack knows of the reference before running it: how far it can be from the truth.

\paragraph{
#### What a device may give
}

The 5800 runs f32 as IEEE says, bit for bit with the reference. The 3080 does not quite: WGSL promises less \cite{wgsl}, and
what this 3080 does was measured, an operation at a time, at the edges of f32 (Appendix~\ref{3080}). Its sums, products, fma
and floor are IEEE's; a square root may be one f32 off, a quotient two.

\begin{definition}
A \textbf{tolerance} says how many f32s each operation of a device may be from IEEE's answer, counted along the line
of f32s.
\end{definition}

A tolerance on each operation is not one on an answer: it adds up, and it turns choices. A comparison near its edge
may come out either way, and then the device may take the other arm of a choose. So the card is held by
\textbf{Tolerant}, which runs the arrow on the spread of answers each operation may give, and where a comparison's
spread straddles its edge, takes both arms. A picture drawn on the card is held to it: every colour an answer the
device could have given.

\paragraph{
#### An arrow narrowed, before it runs
}

\textbf{Narrowed} is one more representation: an arrow narrowed to where its inputs lie. It holds a number as the value
it will be in the arrow that is left, with
what is known of it: where it lies, and how far the chip may have it. As an arrow is taken through it, it writes the
arrow that is left: a comparison whose answer is known is not written, and a choice by a known truth is the number
chosen. That is partial evaluation, and here it is one more way of holding a number.

\begin{theorem}
Partial evaluation never cuts an arrow to another answer: a truth counts as known only where the chip's own
comparison must come out that way, however far off its numbers are.
\end{theorem}

That theorem was once false. An interval that might be no number was taken as the hull of its numbers, the NaN
dropped, and a comparison with it decided: a program could be cut to a different answer. Mended, an interval says
when it may be no number, and the theorem that every comparison with such an interval is neither is what makes this
one true.

Lowering and knowing are a pair. Lowering takes what is said to what runs; knowing takes what runs back to what can
be said of it, the best thing that every one of its runs stays inside. That pair is a Galois connection, and knowing
is abstract interpretation: sound, never complete \cite{cousot}.

\subsection{
### On the chips
}
\paragraph{
#### Fused, or not
}

A fused multiply-add rounds once where a product and a sum round twice, so its bits are not theirs. Above, the fused
one was nearer the truth; it is not always as near the reference. Each device has to choose: the same bits as the
reference, or fewer operations. The card's driver fuses a product with the sum after it unless it is kept from it,
so the stack passes every product through a zero the card cannot know is nothing. Contraction into fma would make
both chips faster and move every picture slightly: a choice of the stage's, not of the arithmetic's.

\paragraph{
#### Many numbers at once
}

A chip does not hold one number. The 5800's AVX2 registers hold eight f32s each, a \textbf{lane} apiece, and one
instruction does its operation to all eight; the 3080 runs a warp of 32 threads in step. An arrow run on a chip is run
on every lane at once, a point of a picture to each. A truth on a chip is a mask, a lane's bits all ones or all
nothing, and a choice is a blend of two registers by it: both arms are computed, and each lane keeps its own. (The
3080 may instead branch, where a value is wanted only under a truth: a warp whose lanes all agree runs only its arm.) So
every kind of number above has its run: a lane holds an f32, and a register is a list of them.
