% book: BOOK.bangex.md
% Chapter 1 of the book: arrows, the language, and the first library. Its bang blocks marked [provides std] are std
% itself: lang::library reads them from here, in order, and BAG/std.bang is no more. The first of them, map, is said
% in the log (entry 4); the rest in the chapter's third section. History is held to notes (BOOK/history-notes.md,
% and the earlier tree's entries).

\chapter{
# Arrows, monoids and functors
}
\label{arrows}

The vocabulary, and the smallest machine. The history section goes from the oldest recipe still in use to the
idea that a recipe can be \emph{held} many ways, which took until 1963 to say. The log is a quarter turn and a
first definition. The stack says what an arrow is, what a representation of one is, what the language knows
before anything is said in it, and then the first library, std, in the language itself, as SICP's first chapter
builds its procedures \cite[ch.~1]{sicp}.

\section{
## From the algorithm to the arrow
}

% bang: use std

\subsection{
### Recipes
}

Mathematics had recipes long before it had a word for them. The one that has been in use the longest is in
Euclid, for the greatest number that
divides two given numbers: replace the larger by what is left of it after taking the smaller away as often as it
will go, and repeat until nothing is left.\footnote{Knuth called this ``the granddaddy of all algorithms''. ``It
appears in Euclid's Elements (c. 300 BC), specifically in Book 7 (Propositions 1--2) and Book 10 (Propositions
2--3)'': once for whole numbers and once for lengths. He is unlikely to have found it himself: it ``was probably
known by Eudoxus of Cnidus (about 375 BC)''. Stobaeus tells of a student who asked what he would get by learning
these things. Euclid called his slave: ``Give him threepence since he must make gain out of what he learns''.}
The word for such a recipe came much later, from a man's name.\footnote{Al-Khwarizmi worked at the
House of Wisdom in Baghdad around 820. His book ``al-Kitāb al-mukhtaṣar fī ḥisāb al-jabr wal-muqābala'', the
compendious book on calculation by completion and balancing, gave us \emph{algebra}, from al-jabr. His name,
``latinized as Algoritmi'', gave us \emph{algorithm}. He used no symbols: ``Even numbers were written out in words
rather than symbols!''}

An \textbf{algorithm} is a recipe that is finite, whose every step is definite, and that ends. The third is the
hard one, and Euclid's proof of it is worth having: each remainder is a whole number smaller than the last and
not below zero, and there are only so many of those. A quantity that must shrink and cannot shrink for ever is
the usual reason an algorithm ends; in bangscript it is the \emph{only} reason allowed, and has to be said as a
number. Here is Euclid's recipe. A step replaces the pair $(a, b)$ by $(b, r)$, where $r$ is the remainder of
$a$ by $b$; twelve steps are more than these numbers need:

\begin{bang}
(set remainder (lambda (a b) (exactly (- a (* b (floor (/ a b)))))))
(set euclid-step (lambda (pair)
  (if (exactly (above (nth pair 1) 0))
    (list (nth pair 1) (remainder (nth pair 0) (nth pair 1)))
    pair)))
(iterate 12 euclid-step (list 1071 462))
\end{bang}

The greatest number dividing both 1071 and 462 is 21. Nothing in the recipe is about what a number \emph{is},
only about what can be done with two of them. That observation, made about one recipe after another for two
thousand years, is where the rest of this section goes.

\subsection{
### What addition and gluing have in common
}

Adding numbers, multiplying them, joining two lists end to end, doing one turn of a cube after another: these
are different things done to different things, and the same few facts are true of all of them. Abstract algebra
is the decision to study the facts and forget the things.

\begin{definition}
A \textbf{monoid} is a set $M$ with an operation that takes two elements $a$ and $b$ of $M$ to an element
$a \cdot b$ of $M$, and a chosen element $e$ of $M$, the \emph{unit}, such that for all $a$, $b$ and $c$ in $M$:
$(a \cdot b) \cdot c = a \cdot (b \cdot c)$, the operation is \emph{associative}; and $e \cdot a = a = a \cdot e$.
\end{definition}

\begin{tabular}{lll}
\hline
\textbf{the set} & \textbf{the operation} & \textbf{the unit} \\
\hline
whole numbers from 0 & $+$ & 0 \\
whole numbers from 0 & $\times$ & 1 \\
truths & and & yes \\
lists of anything & joining end to end & the empty list \\
ways of turning a cube onto itself & one, then the other & leaving it be \\
\hline
\end{tabular}

The definition asks for \emph{a} unit. It does not say there is only one, and it does not have to.

\begin{lemma}
A monoid has exactly one unit.
\end{lemma}

\emph{Proof.} Suppose $e$ and $e'$ both satisfy the unit's law. Then $e \cdot e' = e'$, since $e$ is a unit; and
$e \cdot e' = e$, since $e'$ is a unit. So $e = e'$. $\square$

A \textbf{group} is a monoid in which everything can be undone: every $a$ has an \emph{inverse} $a^{-1}$ with
$a \cdot a^{-1} = e = a^{-1} \cdot a$. The turns of a cube are a group; the whole numbers under addition are not,
until the negative ones are let in. Groups were found first, by a man who did not live to explain
them.\footnote{Évariste Galois was born on 25 October 1811 and died on 31 May 1832, the day after he ``fought a
duel with Perscheux d'Herbinville''. The Academy had sent his memoir back; Poisson reported: ``His argument is
neither sufficiently clear nor sufficiently developed to allow us to judge its rigour.'' In the margin of the
manuscript he wrote: ``There is something to complete in this demonstration. I do not have the time.'' That
the memoir is where groups begin is said here from memory.~\dag} That
structure is the subject, and not the numbers or the equations that happen to have it, is the view Emmy Noether
taught at Göttingen, and it is the view of this book.\footnote{Noether's
``Idealtheorie in Ringbereichen (1921) was of fundamental importance in the development of modern algebra.'' She
was a woman, so she was not at first allowed to teach: ``Hilbert had allowed Noether to lecture by advertising her
courses under his own name.'' In 1933 ``the Nazis caused her dismissal from the University of Göttingen because
she was Jewish'', and she went to Bryn Mawr College. Weyl said of her: ``Her significance for algebra cannot be
read entirely from her own papers.''}

Once there are structures, there are maps that respect them.

\begin{definition}
A \textbf{homomorphism} from a monoid $M$ to a monoid $N$ is a function $h$ from $M$ to $N$ that keeps the
operation and the unit: $h(a \cdot b) = h(a) \cdot h(b)$ for all $a$ and $b$, and $h(e_M) = e_N$.
\end{definition}

The length of a list is a homomorphism from lists under joining to numbers under addition: the length of two
lists joined is the sum of their lengths, and the empty list has length 0. Lists are special among monoids, and
the next theorem says how: a list satisfies no law but the monoid's own, so a homomorphism out of the lists may
be chosen freely on single items, and is then fixed everywhere.

\begin{theorem}
\label{free-monoid}
Let $A$ be a set, and $A^*$ the monoid of lists of elements of $A$ under joining. For every monoid $M$ and every
function $f$ from $A$ to $M$ there is exactly one homomorphism $h$ from $A^*$ to $M$ that agrees with $f$ on
lists of one item.
\end{theorem}

\emph{Proof.} There is one: let $h$ take the list of $a_1, \ldots, a_n$ to $f(a_1) \cdot \ldots \cdot f(a_n)$,
and the empty list to $e$. No brackets are needed, since $M$ is associative, and for the same reason $h$ of two
lists joined is the product of what $h$ gives each. There is only one: let $h'$ be another. On the empty list
$h'$ gives $e$, as a homomorphism must. Suppose $h'$ agrees with $h$ on lists of $n$ items, and take a list of
$n + 1$: it is a list $s$ of $n$ items joined to a list of one item $a$, so $h'$ of it is $h'(s) \cdot f(a)$,
which is $h(s) \cdot f(a)$, which is $h$ of it. So they agree on lists of every length. $\square$

The second half of that proof is an \emph{induction}: a statement about every whole number, proved by proving it
of 0 and proving that it passes from each number to the next. The first half is a program. The one $h$ the
theorem promises is called a \textbf{fold}, and it is the only way bangscript has of going over a list
(section~\ref{stack-arrows}): the theorem says no other is needed. With $f$ squaring and $M$ the numbers under
addition, and then with $f$ giving 1 for anything, which is the length:

\begin{bang}
(fold (lambda (so-far x) (+ so-far (* x x))) 0 (list 1 2 3))
(fold (lambda (so-far x) (+ so-far 1)) 0 (list 7 7 7 7))
\end{bang}

\subsection{
### Vectors, and the maps that respect them
}

A second structure runs through every later chapter. A point of a room is three numbers, and so is a direction,
and both can be added and stretched. What can be added and stretched is a vector.

\begin{definition}
A \textbf{vector space} is a set $V$ of \emph{vectors} with an addition $u + v$ and, for every real number $c$, a
\emph{scaling} $c\,v$, such that: $V$ is a group under addition, with unit written $0$, and $u + v = v + u$;
$1\,v = v$ and $(cd)\,v = c\,(d\,v)$; and scaling distributes both ways, $c\,(u + v) = c\,u + c\,v$ and
$(c + d)\,v = c\,v + d\,v$.
\end{definition}

Lists of three numbers, added and scaled item by item, are the vector space $\mathbb{R}^3$. So are lists of any
fixed length; so are the polynomials of degree at most two, added as polynomials are; so are the colours of
chapter~\ref{mazes}, three numbers apiece. The definition is Giuseppe Peano's: ``Peano was the first to give the
modern definition of vector spaces and linear maps in 1888'', after Hermann Grassmann's work of 1844.

\begin{definition}
A \textbf{linear map} from a vector space $V$ to a vector space $W$ is a function $T$ from $V$ to $W$ with
$T(u + v) = T(u) + T(v)$ and $T(c\,v) = c\,T(v)$ for all vectors $u$ and $v$ and all numbers $c$.
\end{definition}

\begin{lemma}
A linear map takes $0$ to $0$.
\end{lemma}

\emph{Proof.} $T(0) = T(0 + 0) = T(0) + T(0)$. Adding the inverse of $T(0)$ to both sides leaves $0 = T(0)$.
$\square$

A quarter turn of the plane about the origin takes the point $(x, y)$ to $(-y, x)$. It is linear, which can be
proved from the formula and can also simply be watched: turning a sum is summing the turns, and four quarter
turns are no turn.

\begin{bang}
(set turn (lambda (v) (list (neg (nth v 1)) (nth v 0))))
(turn (add (list 1 2) (list 3 5)))
(add (turn (list 1 2)) (turn (list 3 5)))
(iterate 4 turn (list 1 2))
\end{bang}

Every vector of $\mathbb{R}^n$ is a sum of scaled copies of the $n$ vectors $e_1, \ldots, e_n$ that have a single
1 and are 0 elsewhere: $(x, y) = x\,e_1 + y\,e_2$. So a linear map is known everywhere once it is known on those:
$T(x, y) = x\,T(e_1) + y\,T(e_2)$, by the two laws. Writing $T(e_1), \ldots, T(e_n)$ side by side as the columns
of a table gives the map's \textbf{matrix}. The quarter turn sends $e_1 = (1, 0)$ to $(0, 1)$ and $e_2 = (0, 1)$
to $(-1, 0)$:
\[ \begin{pmatrix} 0 & -1 \\ 1 & 0 \end{pmatrix} \]
Doing one linear map and then another is linear again, and the rule for multiplying matrices is whatever makes
the matrix of the composite come out right. That a matrix is a single thing one can calculate with is Arthur
Cayley's, in 1858.\footnote{``I obtain the remarkable theorem that any matrix whatever satisfies an algebraical
equation of its own order'': Cayley, ``A Memoir on the Theory of Matrices'', read to the Royal Society on 14
January 1858. He proved it for $2 \times 2$ matrices, verified it for $3 \times 3$, and stopped: ``I have not
thought it necessary to undertake the labour of a formal proof of the theorem in the general case''. Frobenius
gave that proof in 1878. Cayley was a lawyer at the time, and is reported to have said that ``the object of law
was to say a thing in the greatest number of words, of mathematics to say it in the fewest.''} The number that
says whether a matrix can be undone, its determinant, is older than matrices, and was found twice.\footnote{``Seki
was the first person to study determinants in 1683. Ten years later Leibniz, independently, used determinants to
solve simultaneous equations although Seki's version was the more general.''} A chart of chapter~\ref{spaces}, the map that carries a ray through a door, is a linear map and a shift.

\subsection{
### Representations
}

Now put the two structures together. The quarter turns of the plane are a group of four: no turn, a quarter, a
half, three quarters. As a group it is a small abstract thing, a table saying which two make which. As matrices
it is something one can compute with. In 1896 Frobenius, in letters to Dedekind, began to study
abstract groups by making them act as matrices; the year after ``is the year in which the representation theory
of groups was born''.

\begin{definition}
A \textbf{representation} of a group $G$ on a vector space $V$ gives every element $g$ of $G$ an invertible
linear map $\rho(g)$ from $V$ to $V$, so that doing one element and then another is doing one map and then the
other: $\rho(g \cdot h) = \rho(g) \circ \rho(h)$, and $\rho(e)$ is the map that changes nothing.
\end{definition}

A representation is a homomorphism, from the group to the invertible linear maps of $V$. The group of four
quarter turns has the representation above, on the plane, where a quarter turn is the matrix shown. It has
another on the line, where a quarter turn is multiplying by $-1$: two quarter turns are then no turn at all, so
this one forgets something. And it has a third in the gallery: maze 11 is a corridor whose door hands you back
turned a quarter, and going through it four times is going through no door. Each is a way of \emph{holding}
the same group, each makes some of it explicit, and none of them is the group.

That sentence is the design of wildbang, with one change: what is held is not a group.

\subsection{
### Categories
}

In 1945 Samuel Eilenberg and Saunders Mac Lane, needing to say precisely what made certain constructions
``natural'', found they first had to say what a construction was, and for that, what constructions go between.
``Eilenberg and Mac Lane later wrote that their goal was to understand natural transformations, which first
required the definition of functors, then categories.''\footnote{They said of categories: ``This may be regarded
as a continuation of the Klein Erlangen Programm'', the programme of chapter~\ref{dream}: a geometry is what a
group of transformations leaves alone, and a category is what is left when the transformations need not be
undoable, or even all between the same thing.}

\begin{definition}
A \textbf{category} has \emph{objects}, and for every two objects $A$ and $B$ a set of \emph{arrows} from $A$ to
$B$. An arrow $f$ from $A$ to $B$ and an arrow $g$ from $B$ to $C$ have a \emph{composite} $g \circ f$ from $A$
to $C$; composing is associative; and every object $A$ has an \emph{identity} arrow $1_A$ with $f \circ 1_A = f$
and $1_B \circ f = f$.
\end{definition}

Sets and functions are a category. Vector spaces and linear maps are one. A monoid is a category with a single
object, its elements the arrows; a group is one in which every arrow can be undone. An arrow $f$ that can be
undone, with a $g$ such that $g \circ f = 1_A$ and $f \circ g = 1_B$, is an \emph{isomorphism}.

\begin{definition}
A \textbf{functor} $F$ from a category $\mathcal{C}$ to a category $\mathcal{D}$ gives every object $A$ of
$\mathcal{C}$ an object $F(A)$ of $\mathcal{D}$, and every arrow $f$ from $A$ to $B$ an arrow $F(f)$ from $F(A)$
to $F(B)$, keeping composites and identities: $F(g \circ f) = F(g) \circ F(f)$ and $F(1_A) = 1_{F(A)}$.
\end{definition}

A homomorphism of monoids is a functor between two one-object categories. A representation of a group is a
functor from the group to vector spaces. So ``functor'' is the word for every map in this section so far, and a
fact about functors is a fact about all of them at once. Here is the first such fact.

\begin{lemma}
\label{functors-keep-isomorphisms}
A functor takes isomorphisms to isomorphisms.
\end{lemma}

\emph{Proof.} Let $g$ undo $f$. Then $F(g) \circ F(f) = F(g \circ f) = F(1_A) = 1_{F(A)}$, and the other way
round likewise. So $F(g)$ undoes $F(f)$. $\square$

In 1963 William Lawvere, a student of Eilenberg's, turned this vocabulary on mathematics' own way of defining
things. A \emph{theory}, such as the theory of monoids, is a category: its arrows are the operations that can
be built from the ones the theory names. A \emph{model} of the theory, an actual monoid, is a functor out of it.
His thesis ``treated algebraic theories themselves as categories and their models as functors''
\cite{lawvere}.

wildbang is built to that plan, and the next two sections of this chapter are its ground floor. The theory has
two sorts of thing, numbers and truths, and nine operations: $+$, $-$, $\times$, $/$, sqrt, floor, fma, above and
choose. Its arrows are whatever can be built from those: every program in this book, once its names are
evaluated away. A model says what a number \emph{is}: an f32, a fraction, an interval, a number with its
derivative beside it. And running a program in a model is a functor, so that anything proved of the nine
operations, one at a time, is proved of every program.

\subsection{
### Saying a function
}

One strand is left: how a recipe is written down so that a machine can follow it. In the 1930s Alonzo Church
made a calculus of nothing but functions, ``a formal system for expressing computation based on function
abstraction and application'': a function is written $\lambda x.\, x \cdot x$, the thing that takes $x$ to its
square, and is used by being applied. ``John McCarthy began developing Lisp in 1958'' on that notation, with
lists for everything, including programs.\footnote{McCarthy's paper of 1960 is ``Recursive Functions of Symbolic
Expressions and Their Computation by Machine, Part I''. It defined a function \emph{eval}, in Lisp, that says what
a Lisp program means. Russell realized ``the Lisp eval function could be implemented in machine code.'' McCarthy had
not meant it so: ``this eval is intended for reading, not for computing.''} Scheme, a small Lisp, came from Guy Steele and Gerald Jay Sussman in 1975, and is the
language of the book this one begins by reading.\footnote{``Thus, programs must be written for people to read,
and only incidentally for machines to execute.'' Abelson and Sussman, in the preface to the first edition of
\emph{Structure and Interpretation of Computer Programs} (1984). The machines of its fifth chapter were found
five times at once: ``Lambek, Melzak, Minsky, Shepherdson and Sturgis independently discovered the same idea at
the same time'', about 1961. And long before any machine could run one, in notes printed in 1843 ``with the
author's name given as AAL'', Ada Lovelace wrote that ``the Analytical Engine weaves algebraical patterns just as
the Jacquard loom weaves flowers and leaves.''}

Bangscript is written in that tradition, with the brackets, and with one thing taken out: a function cannot
call itself. What would have been recursion is a fold, which Theorem~\ref{free-monoid} says is enough for lists,
or a loop with a bound said as a number, as Euclid's remainders are bounded. In exchange, every program ends.

\subsection{
### What we took
}

\begin{itemize}
\item \textbf{From Euclid's algorithm}: every loop has a bound, said where the loop is.
\item \textbf{From the free monoid}: one recursion, the fold; every function on a list is one.
\item \textbf{From linear algebra}: points and ways are vectors; a chart is a linear map and a shift, exact.
\item \textbf{From representation theory}: the word, and its meaning. A representation is a way of holding a
thing that makes some of it explicit, and it is a homomorphism: what it does to a whole is what it does to the
parts.
\item \textbf{From Lawvere}: the arrows are a theory, each way of holding a number is a model, and running is a
functor. This is the one mechanism of the tree.
\item \textbf{From Lisp}: programs are lists, read by the same reader as data; and \emph{eval} is the definition
of the language.
\end{itemize}

\section{
## Bangeology log: a quarter turn, and a first word
}

\subsection{
### Entry 3: which way is up
}

% bang: use std binding

\emph{Bangeoneer's log, third day. Maze 11, a corridor with a quarter turn, walked by leaps.}

\emph{A square corridor, tiled, going on. A ball in it, and further on the same ball, turned.}\\
\textbf{maud:} lumi which way is up\\
\textbf{Lumi:} How many doors have you been through?\\
\textbf{maud:} i asked u a simple question\\
\textbf{Lumi:} It has four answers. The door at the end of this corridor is glued to the door behind us with a
quarter turn in it. Every time you go through, the corridor is handed back to you rolled over once.\\
\textbf{maud:} i dont FEEL rolled over\\
\textbf{Lumi:} Nobody does. You are rolled with it. Watch the ball.\\
\emph{The ball went by on the left. Then on the ceiling. Then on the right. Then on the floor, where a ball
should be.}\\
\textbf{maud:} four doors and its back. so the doors are a clock with four hours on it\\
\textbf{Lumi:} They are a group with four elements, and this corridor is a representation of it. So is that
matrix on the page before this one. So is a clock.\\
\textbf{maud:} and which one is the real one\\
\textbf{Lumi:} None of them. That is rather the point of the chapter.

\begin{figure}
(sized 15 11 (ink-walk 11 1))
\caption{Down the corridor with a quarter turn (maze 11): the same ball, seen through one door, two, three, each
a quarter further round.}
\end{figure}

\subsection{
### Entry 4: the first word
}

% bang: fresh

\emph{Bangeoneer's log, fourth day. Maze 1, the open set. There is nothing here. Sky, in every direction.}

\textbf{maud:} ok there is literally nothing in this one\\
\textbf{Lumi:} It is the room with no inequalities. Every point is in it. I thought it would be a quiet place to
start the library.\\
\textbf{maud:} we dont have a library\\
\textbf{Lumi:} That is why we are starting it. What do you do most often to a list?\\
\textbf{maud:} do the same thing to everything in it\\
\textbf{Lumi:} Then say that, once. You have one tool: \emph{fold}. It walks a list from the left, carrying
something, and at each item it asks you what to carry next.\\
\textbf{maud:} so i carry... the list ive made so far. and at each item i stick f of it on the end\\
\emph{And that was the first word of std:}

\begin{bang}[provides std]
(set map (lambda (f xs) (fold (lambda (done x) (append done (list (f x)))) (list) xs)))
\end{bang}

\begin{bang}
(map (lambda (x) (* x x)) (range 5))
(map (lambda (x) (list x x)) (list 1 2))
\end{bang}

\textbf{maud:} it WORKS. wait. why didnt i have to say when to stop\\
\textbf{Lumi:} Because a fold stops when the list does, and a list has an end. There is no way to write a loop
down here that does not know when it ends.\\
\textbf{maud:} what if i want one\\
\textbf{Lumi:} Then you say how many times at most, as a number, where I can see it.\\
\textbf{maud:} thats so strict\\
\textbf{Lumi:} You asked me yesterday why the page can run every program on it while you are reading. That is
why. Nothing here can fail to come back.\\
\emph{Maud mapped a few more things, to be sure. They all came back.}

\section{
## The stack: arrows, the language, and std
}
\label{stack-arrows}

Few kinds, so that they compose. Everything in std is said on these pages from nothing: the scope was emptied
before the log's fourth entry, \emph{map} was said there, and every other name the later chapters lean on is
said here.

\subsection{
### Arrows
}

An \textbf{arrow} is a line of operations, each making one value from the inputs and the values made before it.
Equal operations are one value: an operation asked for twice is made once, so the line says what is computed, and
not how often it was written. Arrows compose, one after another, what the first gives being what the second takes;
composing is associative, and the arrow that gives what it takes is its unit. So the arrows from a thing to itself
are a monoid, and all of them a category \cite{fong-spivak, riehl}.

\begin{definition}
The arrows are the free cartesian category on two sorts, numbers and truths, made of the operations $+$, $-$,
$\times$, $/$, sqrt, floor, fma, above and choose. It is a Lawvere theory with no equations of its own
\cite{lawvere}.
\end{definition}

\begin{definition}
A \textbf{representation} is a model of that theory: a way of holding a number and a truth, and what each operation
does to them. To run an arrow in a representation $R$ is the functor $\mathrm{run}_R : \mathbf{Arr} \to R$.
\end{definition}

The stack holds a number many ways, each a functor out of the arrows: as IEEE's f32 (\emph{Float32}, the reference);
exactly, as a fraction (\emph{Exact}); as an interval it surely lies in (\emph{Enclosure}); with how far rounding
may have moved it (\emph{Erring}); as what the 3080 may give for it (\emph{Tolerant}); as a value and how it moves
(\emph{Tangent}); by when it is ready on the 5800 (\emph{Ready}). And by the \emph{writer}, whose numbers are the
arrow's own values, so that to say an operation on them is to write it. None is the thing, and none is first.

\begin{lemma}
Written, then run, is run: what a text means said in a representation is what the arrow written of it gives when run
there, bit for bit.
\end{lemma}

\begin{definition}
A \textbf{rule} is an equation the solver may rewrite by, one side to the other; which models hold it is a fact about
them: $(\mathrm{choose}\ t\ a\ a) = a$ holds in Float32, and not in Erring, whose bound sees both sides.
\end{definition}

The tangent functor runs an arrow on pairs, a value and how it moves, so to differentiate is to run:

\begin{lemma}\label{chain-rule}
For arrows $f$ and $g$ that compose, $T(g \circ f) = Tg \circ Tf$: the chain rule is composition.
\end{lemma}

\subsection{
### What the language knows
}

A program is said in bangscript: parentheses, numbers and names. A number is kept exactly as it is said, $-12$,
$0.25$ or $1/3$, until an operation takes it. What the language knows before anything is said in it is of three
kinds.

\begin{itemize}
\item \textbf{the operations}, the arrow's own: $+$, $-$, $\times$, $/$, sqrt, floor, fma, above, choose. These are
what is run.
\item \textbf{the forms}: lambda, let, if, record, get, has?, exactly. These say how the rest is put together.
\item \textbf{what is known while writing}: list, append, first, rest, nth, length; range, fold, sorted and iterate; nothing?,
said?, empty?, list? and record?; merge, apply-named, zip-tree, map-tree and apart; in, which runs a function in a
representation said in the language; enclosed, by the interval one; repeat; and refused, refused? and why, by which
a text says what cannot be, a refusal with its why, carried through whatever is asked of it.
\end{itemize}

The language is staged by what is known. What is known while writing (a number said, a list, a count, nothing) is
had at once and never written: \emph{if} chooses by it, and \emph{fold}, \emph{range} and \emph{iterate} go over it.
\emph{choose} is the run's own choice, written into the arrow. To lower a program is to evaluate it in the writer,
so the same text is the reference on Float32 and an arrow on the writer: one program, many interpretations, one of
them a partial evaluator \cite{futamura, carette-kiselyov-shan}.

\begin{bang}
(range 4)
(fold + 0 (range 4))
(if yes 1 2)
(choose (above 2 1) 10 20)
\end{bang}

\begin{theorem}
Every program ends. A function does not see itself, so applying one always ends: what would recur is a fold, or
iterate with a bound.
\end{theorem}

That is why this page can say its bangscript as it is read: nothing said here can fail to come back.

\subsection{
### The first library
}
\paragraph{
#### Numbers said once
}

What is said often is said once, in the language. Every name in std is a function, so saying them writes nothing: a
function is written where it is applied, and only what it is applied to is written. A library is free; only its use
costs.

\begin{bang}[provides std]
(set neg (lambda (x) (* x -1)))
(set max (lambda (a b) (choose (above a b) a b)))
(set min (lambda (a b) (choose (above b a) a b)))
(set abs (lambda (x) (choose (above x 0) x (neg x))))
(set clamp (lambda (x low high) (min (max x low) high)))
(set mix (lambda (a b t) (+ a (* (- b a) t))))
(set square (lambda (x) (* x x)))
(set ceiling (lambda (x) (neg (floor (neg x)))))
\end{bang}

Each comparison is a choice of the run, so max and abs are written as a choose, never as a branch:

\begin{bang}
(abs -3)
(clamp 7 0 5)
(mix 0 10 1/4)
(ceiling 2.5)
\end{bang}

\paragraph{
#### Lists, and the one recursion
}

A list is known while writing: its length, and each of its items. \emph{fold} goes over one from the left, giving a
function the fold so far and the next item; it is the one recursion the language has, and every function on a list
here is a fold (Theorem~\ref{free-monoid}). A fold is a list's catamorphism: map, which the log said, and filter and
reverse are each a fold with a list as its answer, and a sum is one with a number.

\begin{bang}[provides std]
(set filter (lambda (keep? xs) (fold (lambda (done x) (if (keep? x) (append done (list x)) done)) (list) xs)))
(set zip-with (lambda (f xs ys) (map (lambda (k) (f (nth xs k) (nth ys k))) (range (length xs)))))
(set reduce (lambda (f xs) (fold f (first xs) (rest xs))))
(set sum (lambda (xs) (reduce + xs)))
(set least (lambda (xs) (reduce min xs)))
(set most (lambda (xs) (reduce max xs)))
(set reverse (lambda (xs) (fold (lambda (done x) (append (list x) done)) (list) xs)))
(set pairs (lambda (xs ys) (zip-with (lambda (x y) (list x y)) xs ys)))
(set flat-once (lambda (xs) (fold (lambda (done x) (if (list? x) (append done x) (append done (list x)))) (list) xs)))
(set flatten (lambda (xs) (iterate 8 flat-once xs)))
\end{bang}

Flattening is iterated eight times at most: a bound by construction, where another language would recur until done.

\begin{bang}
(map square (range 5))
(filter (lambda (x) (if (nothing? x) no yes)) (list 1 nothing 2))
(sum (list 1 2 3))
(reverse (list 1 2 3))
(flatten (list 1 (list 2 (list 3))))
\end{bang}

A filter keeps an item or does not as the text is written, so its test is a truth known while writing. A test that
is a truth of the run cannot choose a list's shape: the run is one line, the same for every point it is run at, and
a list's length is part of that line. The language says so, and does not guess:

\begin{bang}
(filter (lambda (x) (above x 2)) (range 6))
\end{bang}

What a run's truth may choose is a number, by choose: the item, or something in its place.

\begin{bang}
(map (lambda (x) (choose (above x 2) x 0)) (range 6))
\end{bang}

\paragraph{
#### Truths are a choice
}

A truth of the run is not a number. Its logic is choices between truths, \emph{yes} and \emph{no} the two said:
\emph{and} chooses the second where the first holds, \emph{or} chooses yes. Truths under and are a monoid, yes its
unit; under or, no its unit; and the two together a lattice.

\begin{bang}[provides std]
(set and (lambda (a b) (choose a b no)))
(set or (lambda (a b) (choose a yes b)))
(set not (lambda (a) (choose a no yes)))
(set any (lambda (truths) (fold or no truths)))
(set every (lambda (truths) (fold and yes truths)))
\end{bang}

\begin{bang}
(and yes no)
(any (list no no yes))
(every (list yes yes))
\end{bang}

\paragraph{
#### Choices of the run
}

A truth is held as a flag, 1 or 0, only where it crosses from one arrow to another, among numbers; and a flag read
back is a truth again. A whole number held as a number chooses one of a list (\emph{by}); \emph{pick} chooses between
two trees of numbers, leaf by leaf. So a sum of kinds (which room, which door) is a number, and choosing by it is a
tree of chooses: the list halved, and each half again, a choose where two halves are joined. A chip runs what is wanted
only under a truth where the truth holds (section~\ref{chips}), so of a tree it runs one way down, as many chooses as
the tree is deep, and the one choice at its foot; of a line, it ran every choose before the one taken.

\begin{bang}[provides std]
(set flag (lambda (truth) (choose truth 1 0)))
(set holds (lambda (flag) (above flag 1/2)))
(set is (lambda (n k) (above 1/2 (abs (- n k)))))
(set pick (lambda (when then otherwise) (zip-tree (lambda (a b) (choose when a b)) then otherwise)))
(set joined-by-twos (lambda (join items)
  (let ((gone (fold (lambda (so-far item)
                      (if (nothing? (nth so-far 1))
                        (list (nth so-far 0) item)
                        (list (append (nth so-far 0) (list (join (nth so-far 1) item))) nothing)))
                    (list (list) nothing) items)))
    (if (nothing? (nth gone 1)) (nth gone 0) (append (nth gone 0) (list (nth gone 1)))))))
(set by (lambda (n choices)
  (let ((leaves (map (lambda (k) (list k (nth choices k))) (range (length choices))))
        (join (lambda (low high)
                (list (first low) (pick (above (exactly (- (first high) 1/2)) n) (nth low 1) (nth high 1)))))
        (tree (fold (lambda (items round) (joined-by-twos join items)) leaves (range (length choices)))))
    (nth (first tree) 1))))
\end{bang}

\begin{bang}
(flag (above 3 2))
(by 2 (list 10 20 30))
(pick no (list 1 2) (list 3 4))
\end{bang}

\paragraph{
#### Terms that may be nothing
}

The engine gives a polynomial's terms as said, and a term that is nothing as said is nothing: it is not written.
Nothing added to a term is the term, and a term times nothing is nothing. So numbers with nothing are a monoid under
\emph{plus}, nothing its unit, and nothing is \emph{times}'s zero. Lowered, nothing is 0.

\begin{bang}[provides std]
(set plus (lambda (a b) (if (nothing? a) b (if (nothing? b) a (+ a b)))))
(set times (lambda (a b) (if (nothing? a) nothing (if (nothing? b) nothing (* a b)))))
(set lowered (lambda (terms) (map (lambda (t) (if (nothing? t) 0 t)) terms)))
\end{bang}

\begin{bang}
(plus nothing 3)
(times nothing 3)
(lowered (list 1 nothing 2))
\end{bang}

\paragraph{
#### Points and ways
}

A list of three is a point or a way. Points and ways are added and scaled item by item; the dot product is the sum of
the products, a way's length the root of its dot with itself; and a ray's place after going $k$ along its heading
is \emph{along}, the first step of every walk in the chapters to come.

\begin{bang}[provides std]
(set add (lambda (a b) (zip-with + a b)))
(set sub (lambda (a b) (zip-with - a b)))
(set scale (lambda (k v) (map (lambda (x) (* k x)) v)))
(set dot (lambda (a b) (sum (zip-with * a b))))
(set long (lambda (v) (sqrt (dot v v))))
(set unit (lambda (v) (let ((size (long v))) (map (lambda (x) (/ x size)) v))))
(set cross (lambda (a b)
  (let ((at (lambda (i j) (- (* (nth a i) (nth b j)) (* (nth a j) (nth b i))))))
    (list (at 1 2) (at 2 0) (at 0 1)))))
(set along (lambda (at k heading) (add at (scale k heading))))
\end{bang}

\begin{bang}
(long (list 3 4 0))
(cross (list 1 0 0) (list 0 1 0))
(along (list 0 0 0) 2 (list 0 0 1))
\end{bang}

\subsection{
### A field seen
}

A \textbf{field} is an arrow out of a space, and the screen is the first space: a point of it is two numbers, $x$
from 0 at the left to 1 at the right and $y$ from 0 at the top to 1 at the bottom. A \textbf{look} is a field of
colours, an arrow from a point to a colour, three numbers: red, green and blue. It needs no ray and no room, and it is
already both tracks whole: said, a function of two numbers; run, one straight line of operations, over every lane of
both chips at once.

std is said now, whole. From here the page takes it as every program does, with the tools that bind the book, which
draw a field on the page in ink: its brightness over the plane, seen straight on, its darkest quarter inked.

% bang: fresh
% bang: use std binding

\begin{bang}
(set far (lambda (x y) (long (list (- x 1/2) (- y 1/2)))))
(set in-disc (lambda (x y) (above 1/4 (far x y))))
(set in-ring (lambda (x y) (above 2/5 (far x y))))
(set look (lambda (x y)
  (let ((d (far x y)))
    (list
      (choose (in-disc x y) (* 3 d)
        (choose (in-ring x y) 1/10 x))
      (choose (in-disc x y) (- 1 (* 4 d))
        (choose (in-ring x y) 1/10 y))
      (choose (in-disc x y) 1/5
        (choose (in-ring x y) (* 2 d) (- 1 x)))))))
(set brightness (lambda (colour)
  (dot colour (list 0.2126 0.7152 0.0722))))
(look 1/2 1/2)
\end{bang}

The look is a disc in the middle, a ring round it, and the screen beyond (BAG/look.bang, which both chips draw byte for
byte). On the page the plane's $y$ goes up, the screen's down, so the look is asked at $1 - y$:

\begin{figure}
(sized 15 15 (ink (lambda (x y) (brightness (look x (- 1 y)))) (over 0 1 0 1)))
\caption{The look, its brightness in ink: the dark ring, and the darkest of the screen beyond it.}
\end{figure}

A way's length is a field too. Its darkest quarter is the points nearest the middle, a disc, whatever the area:

\begin{figure}
(ink (lambda (x y) (long (list x y))) (over -2 2 -3/2 3/2))
\caption{The length of the way to $(x, y)$, its darkest quarter inked: a disc.}
\end{figure}
