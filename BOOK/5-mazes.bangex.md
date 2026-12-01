% book: BOOK.bangex.md
% Chapter 5 of the book: mazes. Rooms glued, the walk through them (from src/maze/, src/space.rs, BAG/walk.bang,
% BAG/doors.bang, BAG/weaves.bang and BAG/gallery.maze), and the frame it is run in (src/device/, src/wgsl.rs,
% src/window/grinder.rs, src/gems.rs, TOOLS/gate/ and the gate's summary of 2026-11-22). Its bang blocks marked
% [provides algebras] are that library itself. Each part is said in a scope of its own. History is held to notes
% (BOOK/history-notes.md, and the earlier tree's entries).

\chapter{
# Mazes
}
\label{mazes}

Rooms, glued, and walked; and the walk run fast enough to be seen. The history section is the mathematics of
calling two things the same, which is all a door is. The log is three rooms that are glued to themselves, and
going home. The stack says how a maze is said and proved, how a gluing is crossed, the walk and what it is
folded into, the one space a maze presents, and the frame: the walk on both chips at once.

\section{
## Spaces made by gluing
}

\subsection{
### Calling two things the same
}

Four hours after ten o'clock is two o'clock. On a clock, 14 and 2 are the same hour: not equal as numbers, but
the same for the purpose at hand. Mathematics does this constantly, and has an exact account of when it is
allowed.

\begin{definition}
A relation $\sim$ on a set $X$ is an \textbf{equivalence relation} if for all $x$, $y$ and $z$ in $X$: $x \sim x$
(it is \emph{reflexive}); if $x \sim y$ then $y \sim x$ (\emph{symmetric}); and if $x \sim y$ and $y \sim z$
then $x \sim z$ (\emph{transitive}). The \textbf{class} of $x$ is the set of everything equivalent to $x$.
\end{definition}

\begin{lemma}
\label{classes-partition}
Under an equivalence relation, every element is in exactly one class.
\end{lemma}

\emph{Proof.} It is in its own, since $x \sim x$. Suppose $z$ is in the class of $x$ and also in the class of
$y$. Then $x \sim z$ and $y \sim z$, so $z \sim y$ by symmetry and $x \sim y$ by transitivity. Now anything
equivalent to $y$ is equivalent to $x$, by transitivity again, and the other way round: the two classes have
the same members, so they are one class. $\square$

So an equivalence relation cuts a set cleanly into classes, and we may make a new set whose elements \emph{are}
the classes. It is called the \textbf{quotient}. The hours of the clock are the quotient of the whole numbers
by ``differ by a multiple of twelve''. The three laws are exactly what is needed for the cutting to be clean,
no more; and a claim that two things are ``the same'' which fails one of them is a mistake waiting to be made.

\subsection{
### Gluing
}

Take a square of paper and call each point of the left edge the same as the point of the right edge at the
same height. Every other point is the same only as itself. That is an equivalence relation, and its quotient is
a cylinder: nobody rolled the paper, and yet a line drawn off the right edge comes in at the left, because
there is no edge there any more. Call each point of the top the same as the point of the bottom beneath it as
well, and the quotient is a torus, the surface of a ring. Give the left edge a flip before matching it to the
right and it is a Möbius band. This is Poincaré's way of making spaces (chapter~\ref{dream}), and it works in
any dimension: a cube with each face matched to the face opposite is a \emph{3-torus}, a space of three
dimensions with no wall and no edge, which is nevertheless only one room big.

What is seen from inside a glued space? Light goes straight, leaves the room by one face and comes in at the
face it was matched to, still going straight. An eye in a 3-torus therefore sees what it would see if the room
were repeated for ever in every direction, like a tiling: the same ball, again and again, each copy what the
one ball looks like along a path that winds round some number of times. The tiling is real mathematics (it is
the room's \emph{universal cover}), but it is not the space. There is one room and one ball. The first tree of
wildbang said it best, in a level's margin: ``Every planet you see is one planet.''

\subsection{
### Gluing by a group
}

The 3-torus can be said in one line with the algebra of chapter~\ref{arrows}. Let a room be the cube of side
2. For whole numbers $a$, $b$ and $c$, slide all of space by $(2a, 2b, 2c)$. Those slides are a group, and
calling two points the same when a slide takes one to the other gives the 3-torus. The pattern is general.

\begin{definition}
An \textbf{action} of a group $G$ on a set $X$ gives each element $g$ of $G$ a function from $X$ to $X$, written
$x \mapsto g \cdot x$, such that $e \cdot x = x$ and $(g h) \cdot x = g \cdot (h \cdot x)$. The \textbf{orbit} of
$x$ is the set of all the $g \cdot x$.
\end{definition}

\begin{theorem}
\label{orbits}
For an action of a group on a set, ``$y = g \cdot x$ for some $g$'' is an equivalence relation, and its classes
are the orbits.
\end{theorem}

\emph{Proof.} Reflexive: $x = e \cdot x$, because a group has a unit. Symmetric: if $y = g \cdot x$ then
$g^{-1} \cdot y = (g^{-1} g) \cdot x = e \cdot x = x$, because a group has inverses. Transitive: if
$y = g \cdot x$ and $z = h \cdot y$ then $z = (h g) \cdot x$, because a group has a product. $\square$

Each law of a group is used once, for one law of an equivalence. That is no accident: a group is precisely
what is needed for ``can be reached from'' to be a clean notion of sameness. The quotient, one point for each
orbit, is the space the gluing makes. A \emph{room} is then a choice of one point to stand for each orbit: for
the slides above, the cube. Another choice of room, the same cube moved half a step, is as good; the space does
not know where it was cut. Mirrors are a group of two elements, a reflection and doing nothing, and the
quotient by them is a room with a mirror for a wall. A corridor with a quarter turn is the group generated by
one slide-and-turn.

\subsection{
### When it is not a group
}

A maze with two unlike rooms, a ball with a tube stuck into it, is not the quotient of anything by a group:
there is no one space for a group to act on. What is left when the things being related are not all of one
kind is a category (chapter~\ref{arrows}) whose every arrow can be undone.

\begin{definition}
A \textbf{groupoid} is a category in which every arrow is an isomorphism.
\end{definition}

A group is a groupoid with one object.\footnote{``Heinrich Brandt (1927) introduced groupoids implicitly via
Brandt semigroups.'' The definition quoted is the modern one: ``A groupoid is a small category in which every
morphism is an isomorphism, i.e., invertible.''} A maze's groupoid has its rooms for objects, and its arrows
are made of doors: going through a door is an arrow from one room to another, going back is its inverse, and
going through two is their composite. The proof of Theorem~\ref{orbits} goes through word for word, with
``arrow'' for ``element'': identities make the relation reflexive, inverses symmetric, composites transitive.
So ``is carried to, by some way through the doors'' is an equivalence relation on the points of all the rooms,
and a point of the maze's space is a class.

And now the vocabulary of the first chapter comes back whole. Something that lives \emph{on} a maze (a
painted wall, a field, a crate lying half through a door) is, for each room, what of it is there, and for each
door, the statement that what is on one side is what is on the other, carried. That is a functor out of the
groupoid: a \emph{representation} of the maze, as a matrix group was a representation of the quarter turns.
The thing itself is said once. The rooms are how it is held.

\subsection{
### Curvature, from angles
}

Gluing flat pieces can make a space that is not flat, and the place to look is where pieces meet. Stand at an
edge where cubes come together and count the angle going round. Four cubes make $360°$, and the space about
the edge is as flat as the middle of a room. Three make $270°$: there is too little space round the edge, as
at the tip of a cone, and straight lines that pass on either side of it are bent toward each other. Five make
$450°$: too much space, as in a saddle, and lines that pass on either side spread apart. No piece is curved.
The curvature is all in the count. Spaces in which there is never too little room have a name with three
geometers in it.\footnote{``The terminology CAT(k) was coined by Mikhail Gromov in 1987 and is
an acronym for Élie Cartan, Aleksandr Danilovich Aleksandrov and Victor Andreevich Toponogov''.} In such a
space there is exactly one shortest way between any two points \cite{bridson-haefliger}, and maze 28 is five
cubes round an edge.

\subsection{
### What happens, and when
}

One more piece is needed for chapter~\ref{spaces}'s idea that time is a coordinate. If a moving thing is a
shape in four dimensions, then a moment is a flat slice of that shape, and ``something happened'' must mean
that the slice changed in kind: two things touched, a hole closed. Marston Morse's theory says when that can
be. Slide the slicing plane steadily along, to height $a$, and for almost all of the way each slice is the
previous one slightly deformed: the topology ``does not change except when a passes the height of a critical
point'', a place where the shape is level with the plane. So events are isolated, and between two of
them nothing happens at all, however much things move.

\subsection{
### What we took
}

\begin{itemize}
\item \textbf{From the equivalence relation}: a gluing is a claim that points are the same, and it is proved
before it is used. A chart that does not carry one surface onto the other is refused.
\item \textbf{From the quotient}: the space is never built. Whatever is asked of it is asked of the rooms and
the gluings, and Lemma~\ref{classes-partition} is why the answer does not depend on which room was asked.
\item \textbf{From the groupoid}: a door is an arrow with its way back, and nothing asks what kind of door it
is. A thing on the maze is said once, and had in each room by carrying.
\item \textbf{From the angle count}: curvature needs no curved piece. Five cubes round an edge are enough.
\item \textbf{From Morse}: between critical moments, a frame is the last frame, carried.
\end{itemize}

\section{
## Bangeology log: glued to ourselves
}

\subsection{
### Entry 12: the wrong hand
}

% bang: fresh
% bang: use std binding

\emph{Bangeoneer's log, twelfth day. Maze 10, a ball between mirrors, walked by leaps.}

\emph{A tiled room with a ball in it. To the left and to the right, the same room, and beyond it the same
room, each with its ball, down two long galleries.}\\
\textbf{maud:} we did this one already. this is the torus. one ball seen lots\\
\textbf{Lumi:} Wave at it.\\
\emph{Maud waved, with her left hand. In the next room along, something waved back with its right.}\\
\textbf{maud:} ...thats not me\\
\textbf{Lumi:} It is exactly you. This room's wall is not glued to the wall across from it. It is glued to
\emph{itself}. A ray that reaches it is handed back into the same room at the same spot, facing the other way.\\
\textbf{maud:} thats just a mirror\\
\textbf{Lumi:} Yes. I have no mirrors. I have gluings, and a wall glued to itself is what a mirror is. Here is
what the one at $x = 1$ does to a point, and what it does if you do it twice:

\begin{bang}
(set mirrored (lambda (p) (list (- 2 (nth p 0)) (nth p 1) (nth p 2))))
(mirrored (list 1/2 1/3 0))
(mirrored (mirrored (list 1/2 1/3 0)))
\end{bang}

\textbf{maud:} twice is nothing. so its a group with two things in it. the mirror and not the mirror\\
\textbf{Lumi:} And the room after next is the mirror of the mirror, which is why \emph{that} one waves with the
correct hand.\\
\emph{Maud checked. It did.}

\begin{figure}
(sized 15 11 (ink-walk 10 1))
\caption{A ball between mirrors (maze 10): two walls, each glued to itself. Every second room down the gallery is
the right way round.}
\end{figure}

\subsection{
### Entry 13: behind the fifth cube
}

% ~ where no ray reaches, a scale ~

\emph{Bangeoneer's log, thirteenth day. Maze 28, five cubes round an edge.}

\emph{An ordinary corner of an ordinary room, except that there was more of it than there should be.}\\
\textbf{maud:} lumi i turned left four times\\
\textbf{Lumi:} And?\\
\textbf{maud:} im not back. theres another room. theres a FIFTH room\\
\textbf{Lumi:} Four quarter turns about this edge bring you to the fifth cube. A fifth brings you home. There
are four hundred and fifty degrees round it.\\
\textbf{maud:} thats illegal\\
\textbf{Lumi:} It is five cubes, each perfectly square, glued face to face in a ring. Nothing in any of them is
bent. Look at the ball in the third.\\
\emph{The third room's ball was sliced off clean, along a line that ran straight out from the edge.}\\
\textbf{maud:} somethings eating the ball\\
\textbf{Lumi:} Nothing is. There is too much room round that edge, so the straight lines from your eye that
pass either side of it spread apart, and between them is a wedge that no straight line from you enters. The
rest of the ball is in the wedge.\\
\textbf{maud:} so theres a part of this place i cant see from here no matter what\\
\textbf{Lumi:} From here. Take two steps to the side and it will be a different part.\\
\emph{She took two steps to the side. It was.}

\begin{figure}
(sized 15 11 (ink-walk 28 1))
\caption{Five cubes round an edge (maze 28): what lies behind the edge falls in a wedge no ray from the eye
reaches.}
\end{figure}

\subsection{
### Entry 14: going round is waiting
}

\emph{Bangeoneer's log, fourteenth day. Maze 26, a crate thrown round a ring.}

\emph{Two rooms, each one's far wall the other's near one. Somebody had thrown a crate, and it had not stopped.}\\
\textbf{maud:} it went out the far door and came in behind me. and again. how many crates are there\\
\textbf{Lumi:} You know the answer to that by now.\\
\textbf{maud:} one. FINE. but i can see like six\\
\textbf{Lumi:} Each one is the crate as it was when the light left it. The far ones are further round the ring,
which here is the same as earlier.\\
\textbf{maud:} how is further the same as earlier\\
\textbf{Lumi:} The crate takes eight units of time to go round. So ``the crate, one lap further on'' and ``the
crate, eight units ago'' are the same crate in the same place. I did not know that until I read the maze. I
found it while proving the gluings: the chart that carries the crate once round the ring turned out to be the
chart I started with, at a later moment.\\
\textbf{maud:} so u only have to think about one lap of it\\
\textbf{Lumi:} I only have to prove one lap of it. After that, time is a clock.\\
\textbf{maud:} everything down here is a clock\\
\textbf{Lumi:} Everything down here is a quotient. A clock is the first one anybody meets.

\subsection{
### Entry 15: which room are we in
}

\emph{Bangeoneer's log, last day of this descent. Back in maze 9, where it started.}

\textbf{maud:} ok last entry. lumi. serious question. which room are we in. really\\
\textbf{Lumi:} There is one room here.\\
\textbf{maud:} no i mean in the big ones. the ring. the five cubes. when im half through a door, which room am
i IN\\
\textbf{Lumi:} You are at a point of the space. A point of the space is a whole class of points of rooms, all
called the same by the gluings. ``Which room'' is asking which member of the class I have chosen to write you
down as, today.\\
\textbf{maud:} so its a fact about ur notes. not about me\\
\textbf{Lumi:} It is a fact about my notes. The door is in my notes too. Out here, where you are, there is no
door: only more space, the same on both sides.\\
\emph{Maud looked at the ball. All of the balls. The one ball.}\\
\textbf{maud:} hi hi hiii\\
\emph{Nothing waved back. It was a ball. But it was the one ball, along every way round.}

\section{
## The stack: rooms glued, the walk, and the frame
}
\label{stack-mazes}

% bang: fresh

\subsection{
### Rooms, glued
}
\label{glued}

A room is a region (section~\ref{fields}) in which light goes straight or bends by a Hamiltonian (section~\ref{rays}); a maze is rooms
and the gluings between them, a patch of one room's surface joined to a patch of another's, or of its own, by a chart.
This section and the next say how a maze is said and proved, how a gluing is crossed, the doors it makes, the walk through them,
what a walk is folded into, and the gallery.

% bang: use std

\paragraph{
#### A maze, as it is said
}

A maze is said a statement a line, in a language of its own: its name; each room, a name and a sentence of atoms; each
gluing, two patches and a chart; where the eye is and what it faces; and a room's Hamiltonian, if it bends light. A
maze is read into what it declares, and said back as one way of writing it: read again, it is the same maze.

\begin{verbatim}
maze a ball in a 3-torus
room cube: −1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1, x² + y² + z² ≥ 1/9
glue cube x ≤ 1 ~ cube x ≥ −1 by shift (−2, 0, 0)
glue cube y ≤ 1 ~ cube y ≥ −1 by shift (0, −2, 0)
glue cube z ≤ 1 ~ cube z ≥ −1 by shift (0, 0, −2)
eye in cube at (−3/5, −2/5, 9/10) facing (1, 1/2, 0)
\end{verbatim}

What cannot be is refused, and the refusal says why: two rooms of one name; an eye in a room there is none of; an eye
that is not in its room, which is proved of the exact atoms, not sampled. A maze, a space and a door are made only by
reading, proving and lowering: there is no other way to have one, so none is ever wrong in a way the reading would have
caught.

\paragraph{
#### A gluing, proved
}

A \textbf{gluing} joins a patch of one surface to a patch of another by a chart, which must carry the first onto the
second: seen through the chart, the second surface's atom must be the first's, or its negative. That is a question of
two atoms being equal (section~\ref{charts}), and a gluing the chart is not proved to make is refused.

Which of the two it is says how the gluing is crossed, and it is found, never told. Where the far atom seen through the
chart is the near one, what arrives is on the side it came from: it is turned back in the surface, a \emph{fold}, and a
fold is a mirror. Where it is the negative, what arrives goes on into the far room: \emph{through}.

\begin{itemize}
\item The 3-torus: the face $x \le 1$ glued to the face $x \ge -1$ by the shift $(-2, 0, 0)$. The far atom $-x - 1$, seen
through the shift, is $-(x - 2) - 1 = -(x - 1)$: the near one's negative. Through.
\item Two walls each glued to itself by no shift at all: the far atom is the near one. A fold: the room between them
is seen in two mirrors, again and again.
\item The corridor with a quarter turn: $z \le 1$ glued to $z \ge -1$ by the map $(-y, x, z - 2)$. The far atom
$-z - 1$, seen through it, is $-(z - 2) - 1 = -(z - 1)$: through, and the corridor ahead is the corridor behind, turned
a quarter round $z$ at each door.
\item A hole glued to itself by the inversion in it would be through: a bridge, as a body's well is (section~\ref{rays}).
\end{itemize}

\begin{theorem}
Every gluing of a maze that is read is proved: its chart carries its first patch onto its second, and how it is
crossed is the one that the atoms say.
\end{theorem}

\paragraph{
#### Doors
}

A gluing is two \textbf{doors}, one each way. A door is a patch of a surface, the room it opens into, and its
\emph{way}: an arrow from a point of the patch to where that point arrives. A plain gluing's way is its chart, lowered.
A gluing of two unlike shapes, a cap of a ball onto a tube's flat end, is four arrows composed: the point laid flat on
the plane touching the near surface at the patch's centre; carried by the chart; slid along its ray from the far centre
by the ratio of the two patches' gauges, so that it is as far out in the far patch as it was in the near; and set down
on the far surface. Each is said once in bangscript (BAG/doors.bang) and written by the writer.

What a door does to a heading is never written. There is one rule for every heading:

\begin{definition}
Crossing a door, a heading's part along the near surface goes by the way's tangent map, and its part across goes on
into the far room, across the far surface.
\end{definition}

That one rule is a mirror's reflection where the way is a fold, and a lens's bending where a curved patch is laid flat
on a flat one; the walk asks no door which it is. Through a ball's cap onto a tube's end every ray turns toward the
axis: the construction makes a lens, and a test holds it so both ways. Whether that is the gluing wanted is a question
of taste, not of proof.

\subsection{
### Walking
}
\paragraph{
#### The walk
}

A walk is three arrows composed, $\mathrm{start} ; \mathrm{step}^n ; \mathrm{finish}$: from a point of the picture and the
eye to what the walk carries; from that to what it carries after one more step; and from that to a colour. Each is
written from bangscript (BAG/walk.bang), with a way of walking woven in, and $n$ is a bound by construction, never a
jump.

A step asks the room's stepper (section~\ref{siblings}) how far to go and which surface it meets there, goes, and at the surface
either crosses, where a door is open there, or stops, at a wall. A walk that has ended stays ended: the step says only
whether it ends where it is, and the repeat keeps every number of a walk that had ended as it was. That is Maybe's
bind, and the step its Kleisli arrow; in lanes, a mask and a blend. Where a room bends light the step is a march
(section~\ref{rays}), and through a door the velocity is carried as a heading is, the far room aiming afresh.

A step is \emph{written} with every room's stepper and every door, since the room a ray is in is a number of the run.
What a ray \emph{runs} of it is less. Choosing by a number is a tree of chooses (chapter~\ref{arrows}), and a chip runs
what is wanted only under a truth where the truth holds (section~\ref{chips}): so a step goes one way down the tree to
its own room's leap. Its doors it asks in one of two ways, the same walk either way: every door of the maze, each
asked whether the surface met is its own; or its room's own doors, under the room. A maze's report says what a step
is written with and what a ray runs of it; which way is faster is another question, and a knob (section~\ref{chips}).

A walk unfolds a maze from a point and folds what it met into a colour: an unfold and then a fold, a hylomorphism. What
it is folded into is the next section's.

Where a room says $t$ (section~\ref{spacetime}) a walk is of the maze's slice at a moment, and takes that moment with
the eye: light takes no time, so every point of a walk is of the one moment, and it is given once.

\paragraph{
#### What a walk is folded into
}

An \textbf{algebra} is a record of what it does, each part optional: what it carries, by name, before the first step
(\emph{starts}); what it carries after a step, a record of the names it changes (\emph{after}); whether it ends the walk
where it now is, a truth of the run (\emph{ends}); and its look, laid over the colour beneath (\emph{looks}). A
function's names are what it reads, each by its name: of the ray, at, heading, room and taken; of the step it took,
length, surface, on (where it met it), crossed and wall; of the look, beneath; and what the algebra carries. A name an
algebra misreads is refused.

The first draws the space's own look where the walk ended, in place of what is beneath:

\begin{bang}[provides algebras]
(use std geometry)

(set walls (record (looks (lambda (at room) (look at room)))))
\end{bang}

The next two keep the way the last wall met faces, from the engine, and light what is beneath by it, a quarter where the
wall is met edge on and all of it where it is met straight; or paint the way itself, each of its parts a colour:

\begin{bang}[provides algebras]
(set facing-with (lambda (looks)
  (record
    (starts (record (normal (list 0 0 0))))
    (after (lambda (normal wall surface on) (record (normal (pick wall (facing-out surface on) normal)))))
    (looks looks))))

(set facing (facing-with (lambda (normal heading beneath)
  (let ((lit (+ 1/4 (* 3/4 (abs (dot normal heading)))))) (map (lambda (c) (* c lit)) beneath)))))

(set painted (facing-with (lambda (normal) (map (lambda (n) (+ (* n 1/2) 1/2)) normal))))
\end{bang}

One ends the walk once it has gone far enough; the next does too, and hazes what is beneath the farther it went:

\begin{bang}[provides algebras]
(set reach (lambda (until)
  (record
    (starts (record (gone 0)))
    (after (lambda (gone length) (record (gone (+ gone length)))))
    (ends (lambda (gone) (above gone until))))))

(set distance (lambda (until haze)
  (merge (reach until)
    (record (looks (lambda (gone beneath)
      (let ((t (min (/ gone until) 1))) (zip-with (lambda (c h) (mix c h t)) beneath haze))))))))
\end{bang}

\begin{bang}
((get (reach 24) after) 3 2)
((get (distance 24 (list 1 1 1)) looks) 12 (list 0 0 0))
\end{bang}

Doors gone through can darken what is beneath, each by a share; and the steps a walk took can be its look, as heat:

\begin{bang}[provides algebras]
(set doors-darken (lambda (share)
  (record
    (starts (record (through 0)))
    (after (lambda (through crossed) (record (through (+ through (flag crossed))))))
    (looks (lambda (through beneath)
      (let ((kept (/ 1 (+ 1 (* through share))))) (map (lambda (c) (* c kept)) beneath)))))))
\end{bang}
\begin{bang}[provides algebras]
(set heat (lambda (most)
  (record
    (starts (record (steps 0)))
    (after (lambda (steps) (record (steps (+ steps 1)))))
    (looks (lambda (steps) (let ((t (min (/ steps most) 1))) (list t 1/5 (- 1 t))))))))
\end{bang}

\begin{bang}
((get (doors-darken 1/4) looks) 2 (list 1 1 1))
((get (heat 10) looks) 5)
\end{bang}

Where a room's Hamiltonian may break, a ray's march is not to be trusted, and the walk can say so: a red medium, lit
where the ray passes through the room's \emph{danger}, found while writing (BAG/danger.bang) and given by the engine as
\emph{dangers}: the boxes over which the Hamiltonian may be no number, or a wall may pinch (where it and its slope are
nothing, so the way it faces is none), by intervals and their slopes, halved to a depth, and held as one where they
touch; a wall's, each point proved. A step's chord, from where it set out to where it ended, passes through a box between
where it enters it and leaves it across each axis, and the stretch within is lit, as much as the haze leaves of it: its
weight, falling from one where the ray sets out to none at the draw distance, summed over the stretch exactly. A space
with no danger is walked as it was: nothing of it is written.

What is lit is also proved (BAG/singular.bang): a wall's singular points, each in a box Krawczyk's step on intervals
shows to hold exactly one point where the wall's slope is nothing, and exactly where the simplest point in that box is
one. Cayley's cubic room pinches at $(-\tfrac12, -\tfrac12, -\tfrac12)$ and the three points with two of its signs
turned, and nowhere else; the gate's summary lists every maze's.

\begin{bang}[provides algebras]
(use cover)

(set danger-red (list 1 3/25 2/25))

; How much of a stretch of the way, from t0 to t1 gone, the haze leaves: the integral of 1 − t/until over it, the haze
; having all of it past until.
(set hazed (lambda (t0 t1 until)
  (let ((u0 (min t0 until)) (u1 (min t1 until)))
    (- (- u1 u0) (/ (- (* u1 u1) (* u0 u0)) (* 2 until))))))


; Where along a chord from at by d (from 0 to 1) it lies within a box: entering across every axis, leaving across one.
(set within-box (lambda (box at d)
  (fold (lambda (s k)
          (let ((dk (nth d k))
                (moving (choose (above (abs dk) 1/1000000000000000000000000000000) dk 1/1000000000000000000000000000000))
                (a (/ (- (low-of box k) (nth at k)) moving))
                (b (/ (- (high-of box k) (nth at k)) moving)))
            (list (max (nth s 0) (min a b)) (min (nth s 1) (max a b)))))
        (list 0 1) (range 3))))

(set danger (lambda (until)
  (let ((covers dangers))
    (if (empty? (flat-once covers))
      (record)
      (record
        (starts (record (gone 0) (glow 0)))
        (after (lambda (at on room length gone glow)
          (let ((d (sub on at))
                (lit (lambda (boxes)
                       (fold (lambda (sum box)
                               (let ((s (within-box box at d))
                                     (s0 (min (max (nth s 0) 0) 1))
                                     (s1 (max (min (nth s 1) 1) s0)))
                                 (+ sum (hazed (+ gone (* s0 length)) (+ gone (* s1 length)) until))))
                             0 boxes))))
            (record (gone (+ gone length)) (glow (+ glow (by room (map lit covers))))))))
        (looks (lambda (glow beneath) (zip-with (lambda (c r) (min (+ c (* (* glow 6/5) r)) 1)) beneath danger-red))))))))
\end{bang}

And the walk's own arithmetic has an edge. Its numbers are f32s, and a ray a \emph{hair} behind a surface is taken to be
on it; but past where the gap between neighbouring f32s reaches a hair, a ray can no longer tell a surface from a hair
past it. The gap near $x$ is at most $x\,\varepsilon$, f32's epsilon, $2^{-23}$; so the edge is at $\mathit{hair} /
\varepsilon = 2^{-12} / 2^{-23} = 2^{11}$, said from the two, not by hand, and moving with the hair. A step's chord passes
the cube within it by where it enters and leaves it, as through a box of danger, and the rest of the step lies past
the edge, tinted violet, as much as the haze leaves of it (the haze's own falling weight, summed over the stretch
exactly, so that a step as long as far, a ray that meets nothing, is seen as its near part is), and never more than
half the colour. It is a way of walking of its own,
looked through on purpose, and costs no other walk anything.

\begin{bang}[provides algebras]
; Open: by this weave in maze 21, the 3080's answer at a point on the horizon falls outside what Tolerant says the card
; may give (two pixels of 16,384, a 255th apart; 2026-11-23). The gate's checks hold; the picture's own sampled check does
; not; why is not yet found.
(set f32-violet (list 11/20 3/10 1))

(set past-f32 (lambda (until)
  (record
    (starts (record (gone 0) (edged 0)))
    (after (lambda (at on length gone edged)
      (let ((edge (exactly (/ hair f32-epsilon)))
            (within (within-box (list (list (exactly (neg edge)) (exactly (neg edge)) (exactly (neg edge))) (list edge edge edge)) at (sub on at)))
            ; The chord within the cube from s0 to s1 of it (none where s1 is not past s0): what lies before and after is past.
            (s0 (min (max (nth within 0) 0) 1))
            (s1 (max (min (nth within 1) 1) s0))
            (past (+ (hazed gone (+ gone (* s0 length)) until) (hazed (+ gone (* s1 length)) (+ gone length) until))))
        (record (gone (+ gone length)) (edged (+ edged past))))))
    (looks (lambda (edged beneath)
      (let ((t (min (/ edged 8) 1/2))) (zip-with (lambda (c v) (mix c v t)) beneath f32-violet)))))))
\end{bang}

\paragraph{
#### Weaves
}

A \textbf{weave} is a way of walking: a record of a stepper, the algebras the walk is folded into, and the most steps it
takes (BAG/weaves.bang). The algebras are a list, and lists in it are flattened, so how they are grouped is nothing:
weaving is associative, and the empty list its unit. The algebras of a walk are a free monoid, and a weave is a word in
it. The first's look is laid over black, each after over the ones before, as one image is laid over another
\cite{porter-duff}.

A weave may say \emph{split}: where two doors are open on the surface a ray meets, a step takes the first said, and a
split walk walks two rays from each point, one taking the first and the other the last. The first is seen in blue,
the other in red and green, so where they never part the colour is what either sees, and where they do, both are
seen (\emph{both-ways}). Of a ray that meets many such surfaces these are two of its ways, the one that always takes the
first and the one that always takes the last.

\begin{verbatim}
(set leap (record (steps leaps) (folds (list walls facing (distance draw haze))) (turns leaps-at-most)))
(set heat-of-chords (record (steps (chords h)) (folds (list (reach draw) (heat (turns-of h)))) (turns (turns-of h))))
\end{verbatim}

How many steps is a bound said once, and reasoned. A walk leaps at most once to each surface it meets, door or wall;
through a cube of side two a ray goes from face to face at least every $2/\sqrt 3$ of its way, so the draw distance of
24 is some 21 doors at most, and 32 leaps are enough. A chord of length $h$ needs as many as fit the draw distance, and
one more for each surface met, a step that meets one being cut short there.

\paragraph{
#### The gallery
}

The gallery is the mazes the stack can say, each a lesson of some chapter, and every way of walking that suits it:

\begin{verbatim}
   1  the open set
   2  a half-space
   3  inside a ball
   4  inside a cube
   5  a hyperboloid's throat
   6  under a saddle
   7  a ball in a ball
   8  inside a tube
   9  a ball in a 3-torus
  10  a ball between mirrors
  11  a corridor with a quarter turn
  12  two rooms in a ring
  13  a ball glued to a tube by its end
  14  a ball under a floor, through a cone's patch of it
  15  Dirac's monopole, one choice of potential
  16  the monopole in Wu and Yang's two choices
  17  the Well beside a plain room
  18  a body's well, cut down to its support
  19  the Well of Doors
  20  Cayley's cubic room
  21  a floor running out to where f32 does
  22  a peanut
  23  a cube through a peanut's top
  24  a ball thrown across a room
  25  a crate thrown from one room into the next
  26  a crate thrown round a ring
  27  the topologist's sine curve times a square
  28  five cubes round an edge
  29  a ball of hyperbolic space over a plane
  30  the cone over the projective plane
  31  the double cone over the projective plane
  32  the hyperbolic plane times an interval
  33  a channel of wind
  34  three half-spaces along one plane
  35  a tree of corridors, forking twice
\end{verbatim}

\begin{figure}
(use binding)
(sized 15 11 (ink-walk 12 1))
\caption{Two rooms in a ring (maze 12): each room's far wall is the other's near one, so the pair is seen again
and again down the ring. A ball in a 3-torus (maze 9) is the log's first entry, in chapter~\ref{dream}.}
\end{figure}

\begin{figure}
(sized 15 11 (ink-walk 13 1))
\caption{A ball glued to a tube by its end (maze 13), seen from down the tube: the lens a curved patch laid on a flat
one makes.}
\end{figure}

\begin{figure}
(sized 15 11 (ink-walk 19 1))
\caption{The Well of Doors (maze 19): the Well's room its own neighbour across $x$ and $y$, a dent seen door after
door.}
\end{figure}

A room is a semialgebraic set, so it wiggles only so often, and every space a maze presents has, about each of its
points, points it can reach by a path. The topologist's sine curve has not: it is the graph of $\sin(1/x)$ for $0 < x
\le 1$ with the segment it falls on at $x = 0$, connected, and yet no path goes from the graph to the segment. No
room is it, and no gluing of rooms. But what light sees of it is said: light goes by paths, so it is on the graph, in
the graph's own coordinates and by the lengths the graph has (\emph{zigzag}, chapter~\ref{spaces}), a zigzag of $1/x$
in place of the sine. Toward $x = 0$ the curve is endless, and so is the corridor; its slope breaks on the face $x =
0$, and the cover lights it as danger, at the vanishing point. The segment is seen and never reached, as it is in the
space; and how the curve rises and falls, which light does not feel, is painted (maze 27, the weave
\emph{zigzag-heights}).

\begin{figure}
(sized 15 11 (ink-walk 27 8))
\caption{The topologist's sine curve times a square (maze 27): down the graph toward $x = 0$, each tooth of the zigzag a
band, endless, and the limit segment a spark of danger where the corridor vanishes.}
\end{figure}

Where gluings come round an edge, the angles about it add up. Four cubes make $360°$, and the space about the edge is
flat; five make $450°$, more than a turn. A space whose every angle is at least a turn is nonpositively curved:
geodesics from a point spread apart at least as fast as in a plane, and between two points there is one. Such spaces,
CAT(0), are where the prices of tensors live \cite{openai-spectrum}, and a space glued of cubes is one where at least four
meet round every edge \cite[ch.~II.5]{bridson-haefliger}. Maze 28 is five round one: what lies behind the edge falls in
a shadow no ray reaches, and a ball in the third cube is cut off at it. Maze 29 is CAT(0) without an edge: a ball of
hyperbolic space (\emph{hyperbolic}, chapter~\ref{spaces}), over a plane through its middle, which is a plane of it.

A gluing may fix a point. The cone over the projective plane is a ball with each point taken to be its opposite: said,
the half of it above a floor, the floor glued to itself by a half turn. Only the floor's centre is its own opposite,
and there the space is no manifold, since what is about the apex is a cone over the projective plane, not a ball. The
sphere left is the cone's base, a wall (maze 30). Two such cones glued along their bases are a space with no wall at
all, singular at both apexes (maze 31); the base is glued to itself as it stands, so it is a fold, and light that
meets it goes on into the other cone as if from a curved mirror.

The same preprint's spaces are in four more. The hyperbolic plane times an interval has flats of two dimensions and
none of three, as the preprint's last part supposes of a space that has a largest (maze 32). A wind's lengths are a
norm that is no inner product's, which prices of tensors cannot be \cite{openai-spectrum}: down a channel of wind and
up it are two rooms (maze 33). Three half-spaces glued along one plane are CAT(0), but a geodesic that meets the plane
goes on two ways, and a ray goes one: walked by \emph{both-ways}, the two pages past it are seen at once, in blue and
in yellow (maze 34). And hyperbolic space seen from far enough off is a tree \cite{bridson-haefliger}: a
tree of corridors, forking twice, is the light's way through a piece of it (maze 35).

\subsection{
### One space
}
\label{union}

A maze as it is said is rooms and gluings. This section says what they are of: one space, with one topology and one
metric, in which a door is nowhere; what goes into it and what is said of it; what a body is; and what happens.

\paragraph{
#### What a maze presents
}

The words of this chapter are names for old things. A room is a set cut out by polynomial inequalities: a
semialgebraic set. A gluing identifies some of one room's edge with some of another's, and the rooms, each point taken
with whatever it is identified with, are one space: the colimit of the rooms, the patches and the charts between them
\cite{riehl, fong-spivak}. A door is one identification, read one way.

\begin{definition}
A maze as it is said is a \textbf{presentation}, and \textbf{the space} is what it presents. The space is never
built: whatever is asked of it is asked of the rooms and the gluings, and the answer is the space's.
\end{definition}

\begin{lemma}
Where a through gluing keeps lengths, a point of its surface has about it what a point within a room has. So nothing
asked of the space tells where the rooms were cut; and where the gluings about an edge of a patch come round to where
they began, a point of the edge is so too.
\end{lemma}

That is what it is to be one space: two presentations of it are not to be told apart by anything it is asked. Whether
a gluing keeps lengths is read off its chart. Whether the gluings about an edge close is not asked yet.

\begin{definition}
A maze's \textbf{groupoid} has its rooms for objects, and for arrows what its doors make. A door is an arrow from its
room to the room it opens into: a point by the door's surface is taken to where it is in the next room, its foot on
the surface by the door's way, and how far it is from the surface carried across by the door's contract. Arrows
compose, one door and then another, and each has its way back, the door the other way. A point of the space is a
class: points of rooms, each carried to the others by an arrow.
\end{definition}

Where the arrows are a group acting on one room's coordinates (a torus, mirrors, a corridor that turns) the classes are
that group's cosets, and the maze is the room's space over the group. But nothing here asks what an arrow is inside.
Flat or curved, a cap onto a square, it is an arrow with its way back, and whatever follows is said of arrows. A room
is a choice of who stands for each class, and a door changes who stands; so to ask which room a thing is in is to ask
who stands for it, and of the space it asks nothing.

\paragraph{
#### Out of the space, and into it
}

An arrow stands to a space one of two ways, and the two are not alike.

\textbf{Out of it}: a field. What is said of a space glued of rooms is what is said of each room, agreeing where they
are glued, and nothing more. A look, a region, a Hamiltonian, what a walk is folded into: each is had room by room.
That is what a colimit is, a thing known by the arrows out of it, and it is why a field has cost this chapter nothing.

\textbf{Into it}: a ray, and anything with a size. An arrow into the space need not land in one room. But the rooms are
finitely many, each with its edge, so what is carried in is cut by them into parts, each in one room; and an arrow
from each part into its room, the parts agreeing where they join, is the arrow into the space.

\begin{lemma}
The walk is that cutting, of a ray: its steps are the ray's parts, room by room, and a door is where two of them join.
\end{lemma}

A ray is cut as it goes, a step at a time. A thing with a size is cut into what of it lies in each room, all at once;
and what meets it meets each part in the room it is in, since a room is asked only in its own coordinates. That is the
whole of what it is to lie astride a door. It is no trouble of the space, in which the thing is whole. It is what
asking costs, since asking is done in rooms.

So a thing on the maze is said once, and never room by room. It is a functor on the groupoid: for each room, what of
the thing is there; for each arrow, that what is in one room is what is in the next, carried. Said in any one room's
coordinates, it is had in another by pulling it back along the arrows from that room: a region seen through an arrow
is the region of the points the arrow carries into it, as an atom seen through a chart is (section~\ref{charts}).
Nobody unfolds it; the pulling back does, where a walk asks, and only there.

Whether what is pulled back has a formula is no part of this. Where the arrow is a chart and the region an atom, it
is an atom again, met by its roots: a sibling that knows the case (section~\ref{siblings}). Where it is not, it is a
field, and met as any field along a ray is. The one is the other's affordance, and no door is a case of its own.

\paragraph{
#### One metric
}

How far apart two points of the space are is the length of the shortest walk between them, each stretch of it measured
in the room it is in. That is one metric on the one space, a length space, and light is its shortest ways, as Fermat
has it (section~\ref{rays}).

It says what a door does. Where a gluing keeps lengths there is nothing to say: the shortest way through is straight,
in either room's coordinates carried on. Where a door stretches, the shortest way through a point of it keeps the
momentum along the door, and the part across is solved again: it bends as light does between two media, and from the
wide side, past an angle, there is no way through (the end of chapter~\ref{spaces} says the same of two
Hamiltonians).

The walk's door does otherwise (section~\ref{glued}): it carries the heading as a way, its part along the door
stretched as the door is. The two agree at every gluing that keeps lengths, which is every plain gluing of the
gallery. At a door of two shapes (mazes 13, 14 and 23) they part: the metric's rule is forced, the walk's was chosen,
and which is wanted is open.

\paragraph{
#### Bodies
}

A \textbf{body} is a space set in a hole of another. Some of a room is taken out, by an atom of its sentence; the edge
of the hole is glued to the edge of the body's own space; and the two are summed, neither the host. It is a gluing as
any, proved as any. The gallery has one that is still: a body's well, set in its hole (maze 18).

A body that moves is the same, said with $t$ (section~\ref{spacetime}). The hole is an atom that mentions $t$. The
body's own space is at rest in itself. And the chart between them mentions $t$: proved once, where it is read, for
every moment.

\begin{verbatim}
room sand:  −1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1, (x − t/2)² + y² + z² ≥ 1/4
room sea:    2 ≤ x ≤ 4, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1
room crate: x² + y² + z² ≤ 1/4, x² + y² + z² ≥ 1/25
glue sand x ≤ 1 ~ sea x ≥ 2 by shift (1, 0, 0)
glue sand (x − t/2)² + y² + z² ≥ 1/4 ~ crate x² + y² + z² ≤ 1/4 within sand by map (x − t/2, y, z)
\end{verbatim}

That is maze 25, whole: spaces and gluings, flat, nothing within anything. The crate's relation to a room is a
gluing as the door between the rooms is, and nothing else is said of where it is: no frame says anything but the
moment. Each gluing is proved as it is read, with $t$ an unknown among the four, so for every moment at once.

\begin{figure}
(use binding)
(sized 15 11 (ink-walk 25 1))
\caption{A crate thrown from one room into the next (maze 25), at the moment nothing.}
\end{figure}

Where the hole comes to a door it goes on, and that is found, not said. Sand's hole cuts the door's patch, so the
door as said is no gluing: on its surface sand's patch is short of a disc that sea's has. Were the hole a wall, that
would be the end of it, and the maze refused. But the hole is glued. A glued surface is no edge of the space, it is a
\textbf{seam} between two ways of saying it, and what lies past a seam lies astride whatever the seam cuts. So the
crate's gluing \textbf{goes on} through the door: sea has the hole, seen through the door's chart, and is glued along
it to the crate's sphere, within sea, by the two charts one after the other. Gluings compose where their
patches meet; that is the maze's groupoid at work on its own gluings. What they come to are atoms and gluings as any,
proved as any, and said back with the rest:

\begin{verbatim}
room sea: 2 ≤ x ≤ 4, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1, (x − 1 − t/2)² + y² + z² ≥ 1/4
glue sea (x − 1 − t/2)² + y² + z² ≥ 1/4 ~ crate x² + y² + z² ≤ 1/4 within sea by map (x − 1 − t/2, y, z)
\end{verbatim}

Three surfaces meet where the crate is astride the door: sand's, sea's and the crate's, about a circle. Two spaces
could be meant there. In one the crate is whole and sea is cut by it; in the other sea is whole and the crate is cut
off flat at the door. The maze says which: the crate's sphere is glued to sand \emph{within sand}. A patch said
within the room it is glued to is within what that room is, seen through the chart: here, the part of the sphere that
is where sand is, $-1 \le x + t/2 \le 1$ and so on, which nobody writes. So the rest of the sphere is still the
crate's edge, and it is the hole that goes on.

In the space nothing happens at the door, since a door is nowhere in it. In the presentation something does: the
hole, which was within one room, comes to that room's edge and is some of it, and then parts from the edge of the
next and is within that one. Which room the hole is cut from changes. The space the rooms present does not.

\paragraph{
#### Round a ring
}

Close the two rooms into a ring, sea's far wall glued to sand's near one, and the crate's gluing goes on without
end: through the first door, through the second, and back to sand by another chart, which goes on in its turn. But
that chart is the one it set out by, at a later moment: a thing thrown along a ring is, a round later, where it was.
Going round is waiting. So the maze's groupoid, which has a loop there, acts on this gluing as time does, and the
quotient by it is of time: the maze has a \textbf{lap}, eight here, and its moments are taken modulo it, from half a
lap before the moment nothing to half a lap after. That is a normal form of the moment, taken once a walk, and it
asks nothing of $x$, $y$ or $z$.

The lap is found, not said, where the maze is read, and then its gluings are proved of one lap's moments alone. There
what never comes to a door in the lap cuts no patch of it, and going on ends by itself. Sand has the hole once. Sea
has it twice, a lap apart: of those moments the crate comes to sea from either end. That is maze 26, and all it says
more than maze 25 is the second door.

\begin{figure}
(use binding)
(sized 15 11 (ink-walk 26 1))
\caption{A crate thrown round a ring (maze 26), at the moment nothing: seen again down the ring, a lap on each time.}
\end{figure}

A thing thrown aslant comes round by a chart that is no later moment of the first, and is refused: it has no lap.

\paragraph{
#### What happens
}

The space is one shape, and a moment is a slice of it. As $t$ goes on a slice changes as a shape cut by a rising plane
does: for the most part not in kind, only in where its parts are; and at a few moments in kind. Two holes meet and are
one; a hole comes to a wall; a door opens. Those are the shape's critical moments, Morse's, and between two of them
each slice is the one before it, carried.

So no step moves a thing. What a tick comes to is the slice at the next moment, and that is a functor: from the
moments in their order, to the slices and the ways one is carried onto the next. A critical moment is where that way
is no chart.

A bounce is none of these. A wall that turns a thing back is a mirror, and a mirror is a gluing: the room glued to
itself by a fold (section~\ref{glued}). In the space unfolded so, what is thrown goes straight on and nothing happens
at the wall; the bounce is how that straight way reads in the room, the fold's arrow turning the momentum's part
across the wall. So a door and a bounce are one thing, an arrow gone through, and the critical moments left are of
two things meeting.

The eye is a curve of the space as a thing thrown is, and a picture is the slice at a point of it, seen from there.
And between two such moments nothing of the space is of the run but $t$: its atoms, its charts and its proofs are
known while writing, $t$ a variable among them, and a frame says one number.

\paragraph{
#### Where the tree is
}

A door's arrow is said, once, for every door (BAG/doors.bang, \emph{continued}): a plain gluing's, a mirror's, a cap
laid on a square. Each has its way back to within what an f32 keeps, a point past a door comes to be within the room
it opens into, and on the surface the arrow is the ray's way (src/walk/tests.rs). A body's gluing is said once, of
one room, and goes on through the plain doors its hole comes to, found where the maze is read (src/maze/mod.rs,
\emph{gone\_on}; BAG/gluings.bang, \emph{short-of}): a maze that says it once is the maze that says it in every
room (src/mazes.rs).

The engine's polynomials are of the four coordinates, and a room, a patch and a chart may say $t$: a walk is of the
maze's slice at a moment (section~\ref{spacetime}), a frame says that moment and nothing more, and two mazes of the
gallery move (24, a ball thrown across a room; 25, a crate thrown from one room into the next). A gluing that says
$t$ is proved for every moment, its chart's way back solved with $t$ in it.

The maze's lap is found where a gluing comes round by its own chart later (\emph{later}), the proofs are then of the
lap's moments (BAG/gluings.bang, \emph{greatest-in-lap}: the moment is an axis of a quadric's level as the three of
space are), and the walk takes its moment modulo the lap (src/walk/mod.rs). Three mazes of the gallery move: 24, 25
and 26, a crate thrown round a ring.

What it is short of. Nothing thrown is stopped: a wall that turns a thing back is a fold, and a thing thrown between
two of them is turned back without end, as round a ring; but a fold turns the way about, so what comes back is no
later moment of what set out, and the lap that closes it is not found yet. A thing thrown aslant round a ring has no
lap. A hole does not go on through a door of two shapes, where it would be no polynomial. A way that says $t$ is a
straight one. The moment's normal form is written into each of a walk's arrows, a few operations a step, where once
a frame would do. And the window moves its eye from outside, a frame at a time.

\subsection{
### Two chips
}
\label{chips}
\label{frame}

% bang: fresh

A picture, in time. Every chapter before this one said something and ran it; this one is about running it fast enough
to be seen. A frame of the window is a wavefront of rays, one a pixel, sixty times a second; each ray a walk, each walk
an arrow run on a lane of a chip. This section and the next say the two chips the stack runs on, what the arrow becomes on each,
what rays cost when they run together, the knobs a chip is run by, the stage that says how good is good enough, a
drawing with no frames, and how the stack holds itself to all of it.

\paragraph{
#### A wavefront
}

The panel is 1920 by 1080 at 60 a second: 2,073,600 pixels in 16.7 ms. At the card's peak that is about 294,000
operations a pixel a frame, which is a great deal and not unlimited: a walk's step is 18 to 1,246 operations, a ray
takes one leap in a single room and up to 21 in the glued mazes, and up to 111 chords. So the frame is a budget, and
everything in these two sections is a way of spending it well.

A frame's rays are independent, and the same arrow: so they run together, a ray to a lane. The 5800 runs eight to a
register; the 3080 runs 32 to a warp and thousands of warps at once. What they share is the arrow; what they do not is
where each ray goes, how long it walks, and which arm of each choice it takes.

\paragraph{
#### Two chips, one arrow
}

On the \textbf{5800} the arrow becomes AVX machine code of the stack's own, written into memory and called
\cite{amd-apm, amd-epyc-7003, fog-tables}. Every value
is in a register while it is wanted, eight f32 lanes a point each; where there are more values than the sixteen
registers hold, the one wanted again furthest ahead goes to memory, Belady's rule \cite{belady}, to a frame of slots reused. A repeat
becomes a loop: its state in slots across the back edge, and at the top of a turn all eight lanes tested at once, a
group leaving only when every lane has ended. It runs on every thread of the machine, each taking the next batch of
points as it is free; the threads are kept from run to run, held to their cores, since making them costs more than a
small picture's kernel. It is bit for bit the reference.

On the \textbf{3080} the arrow becomes WGSL \cite{wgsl}, handed to wgpu and compiled by the card's driver. A value is a \emph{let}, a
repeat a \emph{for} loop whose lane breaks out alone, a value wanted only under a truth made inside an \emph{if}, so a
lane runs only the arm it chooses; unless the block so opened is small, a few chooses, which cost the card more to
branch on than to do, and are said where they stand. Every product and constant passes through a zero the card cannot know is nothing,
so the driver cannot fuse or say an operation away (chapter~\ref{numbers}). It is held to the reference within its tolerance.

The same walk, the Well beside a plain room, run each way it can be, a point at a time over a picture of 256 by 256:

\begin{tabular}{lrr}
\hline
\textbf{path} & \textbf{made in} & \textbf{a point} \\
\hline
the text, interpreted every turn & --- & 2,685 ms \\
the reference, the arrow on f32 & 28 ms & 71 µs \\
the 5800, its own machine code & 0.9 ms & 38.6 ns \\
the 3080, WGSL & 99 ms & 5.8 ns \\
\hline
\end{tabular}

From the text interpreted to the card is a factor of nearly five hundred million: evaluating once to write, then
running, is chapter~\ref{terms}'s lesson at the scale of a frame. Moving numbers to either chip and back costs about 0.2 ms a
picture of that size.

\paragraph{
#### Unrolled, and looped
}

A walk's meaning is its unrolling (chapter~\ref{terms}): every turn of its step written out. Over the gallery's 154 walks that is
10,402,971 operations; with what is known while writing folded, 10,278,590. Looped, a repeat written once as a region,
it is 79,828, and folded as the 3080 is given it, 74,070: a hundred and forty times smaller. The 3080 compiled a walk's
unrolled kernel in minutes; looped, in about a tenth of a second. On the 5800 the Well runs thirteen times faster
looped than unrolled.

Not everything tried paid. Unrolling a repeat's first turn, so that what the start knows could be folded into it, made
kernels a quarter to a half longer, twice as slow to make, and no faster to run; it was dropped. What did not pay is
said beside what did, so that it is not tried again blind.

\paragraph{
#### Written, run, and timed
}

A step is written with the whole maze, and a ray runs part of it. How much is counted in the walk's report: each
operation run only under the truths it is wanted under, by a ray alone, as a lane of the card runs them, and by a
group of eight, as the 5800 does, where an operation is run if any of the eight wants it. A plain hall, cube after
cube, seen from its first room, operations a step:

\begin{tabular}{rrrrr}
\hline
\textbf{rooms} & \textbf{written, by a tree} & \textbf{a ray ran, by a line} & \textbf{runs, by a tree} & \textbf{and doors under rooms} \\
\hline
1 & 152 & 126 & 107 & 107 \\
2 & 263 & 176 & 158 & 157 \\
3 & 321 & 253 & 211 & 210 \\
4 & 379 & 297 & 228 & 214 \\
6 & 495 & 387 & 264 & 226 \\
12 & 843 & 657 & 357 & 239 \\
24 & 1,539 & 1,203 & 534 & 252 \\
\hline
\end{tabular}

Chosen by a line of chooses, as \emph{by} was, a ray ran more than half of whatever was written. Chosen by a tree, it
runs its own room's leap and the tree's chooses; with a room's doors asked under the room as well, hardly more for a
hall of 24 than for one of four. Every picture of the gallery is the same bytes each way.

But what is counted is not what is timed, and each of these was thought a gain before the clock was asked. The 5800's
own counters say why (perf, its kernel for the ball in a 3-torus): 1.55 instructions a cycle, and under one branch in
a hundred mispredicted. It waits neither on its divider nor on its jumps but on one long chain of results, each
needing the last: a root, a division, the products of the way through a door, the next step's state. So fewer
operations off that chain buy little, and a block costs what it holds back. Measured, a million points a picture,
the least of nine, turn about, on the day (2026-11-26):

\begin{itemize}
\item The tree paid, once each chip was told how small a block is worth running apart: fewer than 16 operations on
the 5800 and 8 on the 3080 are left where they stand. At that, eight walks ran faster than before on the 3080, by 5
to 38 in a hundred, and none slower on the 5800, seven faster by 8 to 66. With every small block opened, and doors
asked under their rooms, three of five ran slower by half on the 3080.
\item Doors asked under their room did not pay, though a ray runs half as much in a long hall: slower or no faster
on both chips but for the crate through a door and round a ring on the 5800, a tenth and a seventh faster. It is a
knob (\emph{rooms}), every door the default.
\item A spilled value read from its slot as an instruction's own source, not loaded back first: 4 to 6 in a hundred
fewer instructions, and up to 4 in a hundred faster where it is done at a value's last reading, never slower. A knob
(\emph{inplace}), so by default.
\item A unit vector by one reciprocal and three products, where it was three divisions: half the divisions a ray
runs, and no faster; the chain is three cycles longer. Not kept.
\item Two groups of eight in flight a thread, which is what a chip that waits wants: slower on four walks of five,
sixteen registers being too few for two. Two threads a core, each with registers of its own, are 22 to 49 in a
hundred faster than one.
\item No walk measured makes a denormal number, so flushing them to zero has nothing to win.
\item The threads kept: a run of 256 by 256 points took 0.23 ms for a cube and 0.46 for the crate round a ring, and
takes 0.05 and 0.34.
\item The card's rasterizer and its depth buffer, for the eye's first leap in its own room: each atom drawn where it
may be seen, its own rise written as the point's depth, so the depth test is the leap's fold, nearest first. Which
surface a ray meets is one relation, told by rays or by surfaces, and the two tellings agree to the bit at every
point of four rooms of the gallery (\texttt{--raster-check}). But the rasterizer was three or four times the slower
there: a fragment that writes its own depth is shaded before the depth test can refuse it, and each finds its ray
from the eye again. Only where most atoms miss most points did it win, twice as fast in a cube with 64 small balls,
where at one point in a hundred the card's two shaders round a root apart. Kept as a check, for mazes of many small
bodies; not how a walk is drawn.
\item The card woken before it is timed. Left idle it runs at a tenth of its clock, and a kernel of a few tens of
microseconds does not wake it: the same kernel timed 0.7 ns a point and 5, by what the card had been doing. A window
keeps it awake; a search for a gem now wakes it first.
\end{itemize}

\paragraph{
#### Lanes that run together
}

Rays in one group run in step \cite{nvidia-ampere-tuning}, so a group pays for its longest ray: a lane that has ended waits, masked, for the rest.
What a group pays is measured in the walk's report as turns a group takes for each step its rays take:

\begin{tabular}{lr}
\hline
\textbf{how the rays are grouped} & \textbf{turns a group pays a step} \\
\hline
a warp of 32, a row of the picture & 1.18 \\
a warp of 32, a tile of 8 by 4 & 1.08 \\
a group of the 5800's eight, a run of 8 & 1.06 \\
\hline
\end{tabular}

Rays near each other on the picture go much alike, so a warp laid as a tile wastes less than one laid as a row. The
picture's points are given to the chips so: in tiles of 8 by 4, each of four blocks of 4 by 2, so the rays a chip runs
together lie together. It gives the same bytes, and runs 3 to 10 percent faster on most walks. The Well of Doors pays
most, 1.92 turns a step in rows: its rays part at every door. Where the rays took many steps and where few is a picture
of its own, the walk folded into heat:

% bang: use std binding

\begin{figure}
(sized 15 11 (ink-walk 17 6))
\caption{The Well beside a plain room walked by chords, its look the steps each ray took (heat): inked where they took
fewest. A group of lanes across an edge of the ink pays for the side that took more.}
\end{figure}

Untested still: an ended ray's lane taking a new ray at once (refill), which could take most of what is left.

\paragraph{
#### Knobs, and gems
}

A chip is run by \textbf{knobs}: how many groups of eight the 5800 interleaves, how many points a thread takes at a
time, how small a block wanted only under a truth the 5800 jumps and the 3080 says inside an \emph{if}, whether the
5800 reads a spilled value where it waits, whether the picture is tiled; and one that is of how the walk is written,
not of how its arrow is run: whether a step asks its room's doors under the room (\emph{rooms}), which is another
arrow giving the same bits. A walk is best run by some setting of them, and which is
measured, not reasoned: interleaving two groups of eight wins where rays are short and alike (a cube, a ball by chords,
nine to twelve percent) and loses badly where they diverge (the Well, from 41 ns a point to 57).

So the knobs are searched, a walk at a time, and what is found is kept as a \textbf{gem}, keyed by the walk's arrow, the
chip, the machine and the knob space: found again exactly where the search would be the same, searched again where
anything it depends on has moved. The search goes through the knobs in a fixed order (a Morton curve \cite{morton} over each
knob's levels in van der Corput's order \cite{van-der-corput}, extremes first), so that any prefix of it is a fair sample; every point is held to
the default's bits, since no knob may change a bit; and the best few are timed again.

\begin{lemma}
A search's default must be a finalist, or noise crowns a loser: two timings of one kernel differ by a few percent, so a
point that is no better may be timed as better, unless the default is timed beside it again.
\end{lemma}

\subsection{
### Enough, and known
}
\paragraph{
#### The stage
}
\label{stage}

How good is good enough is a question for the one who looks. \textbf{The stage} is what the reader can tell apart, and
it was measured by one reader's eye: a colour within about 4/255, or 8/255, of the truth cannot be told from it; 1/255
is far below anything the eye can tell. And the eye reads over time, not a frame: at 60 frames a second, 8 frames, 133
ms, are read as one picture, a shear in it perhaps sensed but the picture read.

\begin{definition}
A drawing holds at the stage where, over any 8 frames running at 60 a second, three pixels in four are within 8/255 of
the truth.
\end{definition}

What is shown is measured against the stage; bits are kept for what is held to the reference. The two are not mixed:
the reference is how the stack knows it is right, the stage how it knows it is enough.

\paragraph{
#### A drawing with no frames
}

The \textbf{grinder} draws without frames. A frame need not wait for every ray to end: each pixel keeps its walk where
it got to, in the card's own memory, and every frame takes each a few turns further. The window shows what each pixel
has, so a frame takes as long as its budget of turns, not its slowest ray; a ray that needs many turns settles over a
few frames while the rest are already there. When the eye moves, a ray on its way runs on to its end, is shown, and
starts again from the eye as it is: streaming, so that a long ray is never starved by a moving eye.

A fixed budget of turns a frame failed the stage in flight on most walks (the Well, at 8 turns, kept only 62 percent
over its worst 8 frames) while taking a fraction of a sixtieth of a second: the budget wanted to be the frame's time,
and now is. Paced so, every walk measured holds the stage in flight, because on this card drawing a walk whole fits a
frame even at 1440 by 1440 (the Well of Doors in 11.5 ms): here the grinder paced is drawing whole. It earns its keep
where whole does not fit, at 4K or in heavier rooms, which are not yet measured.

\paragraph{
#### How the stack knows itself
}

Every change is held to a \textbf{gate}: one command, a verdict and an exit code. At its quickest it runs the tests, the
chips at the edges of f32, and every walk's three arrows against the baseline's digests; at a slice, a census of the
tree with every picture of every walk drawn on the 3080 and by the reference and held to the baseline byte for byte;
at a pass, the 5800's pictures too, the grinder measured by the stage, and the knobs searched. A picture that moved is
laid beside what it was, for the eye. A baseline is not holy: a picture that moves may be a fix, and the change that
means it says so.

Every commit carries the gate's summary, a page that says itself afresh when it is opened (Appendix~\ref{format}): its verdict,
what each check held, the walks and what moved, the chips raced, the grinder by the stage. So each step of the stack
holds its own verdict, and the history is a history of verdicts. What holds by construction is not held again by a
check; what is held is what could fail.

\paragraph{
#### The affordance
}
\label{affordance}

Section~\ref{siblings} named the siblings, the ways to one answer, and the affordance, the cheapest whose bound is under the stage.
The frame is where it is chosen, and the stack does not yet choose it: a weave is said, not chosen by its bound. What
it wants is each sibling's bound proved from what was said (chapter~\ref{numbers}'s Erring, over the room's box), each sibling's
cost measured (section~\ref{chips}), and the stage; then the choice is a search, as the knobs' is, and kept as a gem is.

Beyond that is the larger goal: a graph of processes placed across the two chips, the cost of crossing between them
counted, each part on the chip that does it best. Exact arithmetic and what branches on the CPU; what is wide on the
card; and a frame as the plan that joins them.
