% book: BOOK.bangex.md
% Chapter 4 of the book: spaces. What a room is made of, and light in it. Its third section is from src/atom.rs,
% src/poly.rs, src/chart.rs, BAG/steppers.bang and BAG/gallery.maze, then rays and Hamiltonians; its bang blocks
% marked [provides hamiltonians] are that library itself: lang::library reads them from here, in order. Each part is
% said in a scope of its own. History is held to notes (BOOK/history-notes.md, and the earlier tree's entries).

\chapter{
# Spaces
}
\label{spaces}

What a room is made of, and light in it. The history section has three threads, each two thousand years long:
the curves a room's walls are cut along, the path light takes, and the freedom to describe one thing two ways.
The log is three rooms where light does not go straight. The stack says regions and charts, how a straight ray
leaves a region, time as a coordinate with the other three, and light that bends by a Hamiltonian said once.

\section{
## Curves, light, and the freedom to describe
}

\subsection{
### The curves walls are cut along
}

Slice a cone with a plane and the cut is one of three curves, depending on the tilt. Apollonius of Perga gave
them the names they still have.\footnote{To the geometers
before Apollonius, ``the `section of a right-angled cone' was their name for a parabola, the `section of an
acute-angled cone' for an ellipse, and the `section of an obtuse-angled cone' for a hyperbola.'' The new names are
words for how a rectangle fits against a line: in the parabola it ``neither falls short of it nor overlaps it''; in
the ellipse and the hyperbola it ``falls short of it, or overlaps it, respectively'' (Heath, 1896). Later,
at Alexandria, ``we are informed by Suidas that Hypatia wrote commentaries on'' the \emph{Conics}; she was head
``of the Platonist school at Alexandria in about 400 AD'', and in 415 ``she was killed by an Alexandrian mob''.}
In coordinates (chapter~\ref{dream}) the three are one thing: the points of the plane where a polynomial of
degree two is zero. In space, the points where a polynomial of degree two in $x$, $y$ and $z$ is zero are a
\textbf{quadric}: a sphere, a cone, a saddle, a tube, a plane when the square terms vanish. Most walls in the
gallery are quadrics, for a reason that is a theorem.

\begin{theorem}
\label{at-most-n-roots}
A polynomial of degree $n \ge 0$ in one variable, with coefficients in a field and not all of them zero, has at
most $n$ roots.
\end{theorem}

\emph{Proof.} First, if $r$ is a root of $p$, then $p(\tau) = (\tau - r)\,q(\tau)$ for a polynomial $q$ of degree
one less. For $\tau^k - r^k = (\tau - r)(\tau^{k-1} + \tau^{k-2} r + \cdots + r^{k-1})$, as multiplying out shows;
and $p(\tau) = p(\tau) - p(r)$ is a sum of multiples of such differences, so $(\tau - r)$ comes out of all of it.
Now induct on $n$. A constant that is not zero has no roots. If $p$ has degree $n \ge 1$ and a root $r$, write
$p = (\tau - r)\,q$. Any other root $s$ makes $(s - r)\,q(s) = 0$ with $s - r$ not zero; multiplying by the
inverse of $s - r$ gives $q(s) = 0$. So the other roots of $p$ are roots of $q$, which has at most $n - 1$.
$\square$

A point moving in a straight line is $a + \tau d$: a start, a direction, and how far along. Put that into a
polynomial of degree two in $x$, $y$ and $z$, and what comes out is a polynomial of degree at most two in
$\tau$. By the theorem, a straight ray meets a quadric at most twice, and by al-Khwarizmi's method
(chapter~\ref{terms}) we can say exactly where. That is the whole of how a ray finds a wall in a flat room,
and it is done with a formula, not a search. A wall of degree three can be met three times, and there the
formula stops being pleasant; Omar Khayyam, in the eleventh century, solved the cubic by going back to the
conics.\footnote{Khayyam's \emph{Treatise on Demonstration of Problems of Algebra} gives for cubic equations
``geometric solutions found by means of intersecting conic sections'': ``the solution of this cubic requires the
use of conic sections''. He hoped for more: ``If the opportunity arises and I can succeed, I shall give all these
fourteen forms''. How many real roots a polynomial has between two numbers was settled in 1829 by Charles Sturm,
by a chain of remainders, Euclid's algorithm done to polynomials. With Colladon he also measured the speed of
sound in water, on Lake Geneva.} Maze 20 has such a wall.

\subsection{
### The path light takes
}

Why do we see? The answer now taken for granted is from Cairo, about a thousand years ago: light goes from the
thing into the eye.\footnote{Ibn al-Haytham's ``seven volume work on optics, Kitab
al-Manazir'', works out sight by ``showing that light is reflected from an object into the eye''. He was born,
possibly in 965, in Basra, and ``lived for the rest of his life near the Azhar Mosque in Cairo''; under the caliph
al-Hakim he ``pretended to be mad''.} A picture, then, is one ray for each direction out of the eye, followed
backward to whatever it came from. Every picture in this book is made so, and the idea is old: ``The idea of
ray tracing comes from as early as the 16th century, when it was described by Albrecht Dürer''.

A ray is not always straight, because light bends on entering water or glass. The law of the bend was found
around 984 by Ibn Sahl, in a treatise on burning instruments.\footnote{Ibn Sahl ``is known
to have written an optical treatise around 984'', and ``has been described as the discoverer of the law of
refraction'', one ``mathematically equivalent to Snell's law (1615)''.} The reason for the
law came in 1662, and it is one of the strangest sentences in physics. Fermat: of all the paths from one point
to another, light takes the one that takes the least time. Hero of Alexandria had said it of mirrors, with
length for time. Here is Fermat's principle giving the law of the bend.

\begin{theorem}
Let light go from a point at height $a$ above a flat surface to a point at depth $b$ below it, a distance $L$
along; let it travel at speed $1/n_1$ above and $1/n_2$ below. If its path takes the least time, then
$n_1 \sin\theta_1 = n_2 \sin\theta_2$, where $\theta_1$ and $\theta_2$ are the angles the two legs make with
the upright.
\end{theorem}

\emph{Proof.} Within each medium the quickest path is straight, so the path is two straight legs meeting the
surface at some distance $x$ along. Time is length over speed:
\[ T(x) = n_1 \sqrt{a^2 + x^2} + n_2 \sqrt{b^2 + (L - x)^2} \]
At the least time the slope of $T$ is zero. Differentiating,
\[ T'(x) = n_1 \frac{x}{\sqrt{a^2 + x^2}} - n_2 \frac{L - x}{\sqrt{b^2 + (L - x)^2}} = n_1 \sin\theta_1 - n_2 \sin\theta_2 \]
since each fraction is the side opposite its angle over the long side. Set it to zero. $\square$

The number $n$ is the medium's \textbf{index}. Let the index vary smoothly from point to point, as hot air's
does over a road, and light curves; James Clerk Maxwell set an index as a puzzle in which every ray is a
circle.\footnote{It was set, unsigned, among the problems of the Cambridge and Dublin Mathematical Journal in
1853, and its solution printed, unsigned, in 1854, the year Maxwell took his degree. At school, Tait remembered,
he had seemed ``shy and rather dull''.}

William Rowan Hamilton found the form of this that the book uses. He was still an undergraduate
when he presented a theory in which a whole system of rays is described by one function, and he then saw that
the same mathematics governs a thrown stone.\footnote{Hamilton added supplements to his ``Theory of Systems of
Rays'' until 1832. Only then, in ``On a General Method in Dynamics'' (1834), did he turn the same mathematics on
moving bodies. On 16 October 1843 he found the quaternions and ``could not resist the impulse to carve the
formulae'' into the stone of a bridge.} Describe a ray at each instant by its position $x$ and a second vector
$p$, its \textbf{momentum}; and give one function $H(x, p)$, the \textbf{Hamiltonian}. Then the ray moves by
\[ \dot x = \frac{\partial H}{\partial p}, \qquad \dot p = -\frac{\partial H}{\partial x} \]
where a dot is the rate of change along the ray, and $\partial H/\partial p$ is how $H$ changes as $p$ alone is
nudged. Light in an index $n(x)$ is $H = |p|^2 / 2n^2$. One function, and everything about the motion follows
from it, including things nobody asked for:

\begin{theorem}
\label{energy-kept}
Along any motion by Hamilton's equations, $H$ does not change.
\end{theorem}

\emph{Proof.} By the chain rule, the rate of change of $H$ along the motion is
$\frac{\partial H}{\partial x} \cdot \dot x + \frac{\partial H}{\partial p} \cdot \dot p$. Put Hamilton's equations
in for $\dot x$ and $\dot p$: it is
$\frac{\partial H}{\partial x} \cdot \frac{\partial H}{\partial p} - \frac{\partial H}{\partial p} \cdot \frac{\partial H}{\partial x} = 0$.
$\square$

The same two lines, read differently, prove more. If $H$ does not mention the coordinate $x_1$ at all, then
$\dot p_1 = -\partial H/\partial x_1 = 0$: the momentum along a direction the room does not care about is kept.
A symmetry gives a kept quantity. In full generality that is Emmy Noether's theorem: ``every continuous symmetry
of the action of a physical system with conservative forces has a corresponding conservation law'', ``published
by the mathematician Emmy Noether in 1918''.

Hamilton's equations say how a ray is moving \emph{now}. To follow it one must add up a great many nows, and
except in lucky cases that is done by stepping: from where the ray is, go a short way at its present rate, and
ask again. That is Euler's method, and it drifts. The better recipes take the rate at several trial points
within a step and combine them, and the classic ones are from 1895 to 1901.\footnote{Carl Runge published in
1895; Karl Heun in 1900; Wilhelm Kutta's doctoral thesis, printed in 1901, holds the fourth-order method everyone
now calls Runge--Kutta. Writing a method down as a table of fractions is named for John C. Butcher. Runge, on his
seventieth birthday, ``entertained his grandchildren by doing handstands''. That such an equation has exactly one
solution at all is a theorem with Émile Picard's name on it, and its proof is itself a recipe, each round giving
a better path from the one before. Before machines were trusted with such sums, people did them: Katherine Johnson ``calculated the
trajectory for the May 5, 1961, space flight of Alan Shepard'', and before John Glenn's orbit ``Glenn had asked
for her specifically and had refused to fly unless Johnson verified the calculations'' of the machine.}
Theorem~\ref{energy-kept} is then also a test: a stepper that is doing well keeps $H$, and the log below
catches one that does not.

\subsection{
### Two descriptions of one thing
}

Klein's idea (chapter~\ref{dream}) was that a geometry is what survives a chosen family of changes of
description. The family this book uses most is small enough to hold in the hand.

\begin{definition}
An \textbf{affine map} of space takes a point $x$ to $Mx + b$, for a matrix $M$ and a vector $b$. It is
\emph{invertible} when $M$ is.
\end{definition}

\begin{lemma}
The invertible affine maps are a group under composition.
\end{lemma}

\emph{Proof.} Doing $x \mapsto M_1 x + b_1$ and then $x \mapsto M_2 x + b_2$ gives
$M_2(M_1 x + b_1) + b_2 = (M_2 M_1)\,x + (M_2 b_1 + b_2)$, affine again, and invertible since $M_2 M_1$ is.
Composition of functions is associative. The unit is $x \mapsto x$. And $x \mapsto Mx + b$ is undone by
$x \mapsto M^{-1}x - M^{-1}b$, as putting one into the other shows. $\square$

Slides, turns, mirrors, stretches and shears are all affine, and wildbang calls an invertible one a
\textbf{chart}. A chart does two jobs. It re-describes: the ball of radius 2 about the origin, seen through the
slide by $(-2, 0, 0)$, is the ball about $(2, 0, 0)$, and the polynomial of the one is the polynomial of the
other with the chart put in for $x$, $y$ and $z$. And it glues: two rooms are joined by saying that a wall of
one, seen through a chart, is a wall of the other (chapter~\ref{mazes}). Both jobs come down to checking that
two polynomials are equal, which can be done exactly.

\subsection{
### Space that is not flat
}

Riemann's proposal was that a space is its points and a rule for the length of a short step at each point.
Hyperbolic space, which had been found as a list of axioms, was shown to be an example of exactly this by
Eugenio Beltrami in 1868, with a picture that Poincaré found again and made famous: take the inside of a ball
of radius $R$, and declare that a short step at distance $r$ from the centre is longer than it looks, by the
factor $2R / (R^2 - r^2)$.\footnote{``Henri Poincaré employed it in his 1882 treatment'', and ``his rediscovery of
this representation fourteen years later became better known than the original work of Beltrami.''} Near the
centre that factor is about $2/R$ and nothing seems odd. Toward the edge it grows without bound, and this
happens:

\begin{theorem}
In that ball, the edge is infinitely far from the centre.
\end{theorem}

\emph{Proof.} The length of the straight path from the centre out to distance $s$ is the sum of its short
steps, each stretched by the factor:
\[ \int_0^s \frac{2R}{R^2 - r^2}\,dr = \ln\frac{R + s}{R - s} \]
which can be checked by differentiating the right side. As $s$ approaches $R$ the fraction grows without
bound, and so does its logarithm. $\square$

A finite ball, then, holds an infinite space, and from inside there is no edge to find. Geometry on such
spaces is a living subject.\footnote{Maryam Mirzakhani studied ``closed geodesics on a hyperbolic surface'',
which are ``closed curves whose length cannot be shortened by deforming them'', and counted them. ``In 2014
Mirzakhani became the first woman to be awarded a Fields Medal.'' She was born in Tehran in 1977 and died in
2017. She said: ``I am a slow thinker, and have to spend a lot of time before I can clean up my ideas and make
progress.''} A rule of the same kind, lengths scaled by a factor that depends on where one stands, is what a
massive body does to the space round it in Einstein's theory, and the factor for a single body at rest was
found in 1915, by a man serving with the German army in Russia.\footnote{Karl Schwarzschild,
director of the Astrophysical Observatory at Potsdam, volunteered in August 1914. He ``found the exact solution
in 1915 and published it in January 1916''; ``after being invalided home in March 1916, he died two months
later''. For several bodies at rest the factors add, by ``the Brill-Lindquist prescription'' of 1963. That
Einstein's equations can be solved forward at all from what is given at one moment is Yvonne Choquet-Bruhat's
theorem of 1952. And in 1930 Subrahmanyan Chandrasekhar, who that year ``left India to study at Trinity College,
Cambridge'', found the mass, 1.4 times the Sun's, past which a star's end is of another kind.} Maze 18 is a
room with such a body in it. To a ray of light, a factor on lengths is an index, and so all of this is one more
Hamiltonian.

\subsection{
### Gauge: when no one description will do
}

The last idea is the youngest, and it is the one the next chapter is built on. A magnetic field $B$ can be
described by a \emph{potential}, a vector $A$ at each point, of which the field is the curl: for instance
$B_z = \partial A_y/\partial x - \partial A_x/\partial y$. A charged ray then moves by
$H = \tfrac12 |p - A|^2$. But the potential is not determined by the field.

\begin{lemma}
\label{gauge-freedom}
Let $\chi$ be any smooth function of position, and let $A'$ be $A$ plus the gradient of $\chi$. Then $A'$ and
$A$ have the same curl.
\end{lemma}

\emph{Proof.} For the $z$ part: $A'$ adds $\partial\chi/\partial y$ to $A_y$ and $\partial\chi/\partial x$ to
$A_x$, so it adds $\frac{\partial}{\partial x}\frac{\partial\chi}{\partial y} - \frac{\partial}{\partial y}\frac{\partial\chi}{\partial x}$
to $B_z$, and for a smooth function the order of two derivatives does not matter. The other parts go the same
way. $\square$

So infinitely many potentials describe one field, and passing from one to another is a \textbf{change of
gauge}.\footnote{``The concept and the name of gauge theory derives from the work of Hermann Weyl in 1918''; he
``used the word `gauge' to describe this concept, after a Latin word referring to standard cask sizes''. His
``1929 paper introduced the modern concept of gauge invariance''.} Nothing a ray does can depend on the choice:
changing the gauge shifts every momentum by the same gradient, $p - A$ does not notice, and $p - A$ is the
velocity. A potential is a description, in Klein's sense, and physics is what all the descriptions agree on.

In 1931 Paul Dirac asked what the potential of a single magnetic pole would be, a point with field streaming
out of it evenly, and found there is none: any potential for it breaks somewhere, along a line running from the
pole out to infinity.\footnote{That line is the string. Dirac required that where the string lies should make no
observable difference, and found that this can only be so if electric charge comes in whole multiples of one
unit. So a monopole, anywhere, would explain why charge is quantised.} In 1975 Tai Tsun Wu and Chen Ning Yang removed it by giving up on a single description. Use two
potentials, one good everywhere but a line below the pole, one good everywhere but a line above; where both
are good they differ by a change of gauge, so they agree on everything that matters; and between them they
cover all of space.\footnote{Writing it, they saw that physicists' gauge fields were what geometers had long
called connections on fibre bundles. Yang tells of it: ``I drove to the house of Shiing-Shen Chern in El
Cerrito'', to say so. ``In 1954, Yang and Robert Mills generalized the gauge invariance of electromagnetism'',
and it was Karen Uhlenbeck who ``pioneered the study of Yang-Mills
equations from a rigorous analytical point of view''; ``in March 2019 she became the first woman to receive the
Abel Prize''.}

\begin{definition}
A \textbf{gauge field configuration} on a space is a covering of the space by patches, a potential on each
patch, and on every overlap of two patches a change of gauge that takes the one potential to the other.
\end{definition}

Read that definition once more with ``room'' for patch and ``chart'' for change of gauge. A thing too twisted
for one description is given as several, each plain, with the rule for passing between them where they meet.
That is a monopole. It is also a torus, a corridor with a quarter turn, and every maze in the next chapter.

\subsection{
### What we took
}

\begin{itemize}
\item \textbf{From Apollonius and al-Khwarizmi}: a wall is a polynomial inequality; a ray meets a quadric by a
formula; a wall of higher degree is met by a ladder that rests on the formula.
\item \textbf{From Ibn al-Haytham}: a picture is a ray for each direction out of the eye.
\item \textbf{From Fermat and Hamilton}: a room that bends light says one function, and its equations of
motion are derived from it by running (Theorem~\ref{derivative-by-running}), never typed in.
\item \textbf{From Theorem~\ref{energy-kept}}: a march is held to keeping $H$.
\item \textbf{From Runge, Kutta and Butcher}: a stepper is a table of fractions, data, and one function steps
by any table.
\item \textbf{From Klein}: a chart is an invertible affine map, exact; a region seen through a chart is the
region's polynomial with the chart put in.
\item \textbf{From Wu and Yang}: where no one description will do, say two, and say how to hand over. Maze 16
does it for the monopole, and the same shape of idea is every door in the gallery.
\end{itemize}

\section{
## Bangeology log: three rooms where light bends
}

\subsection{
### Entry 9: the string
}

% bang: fresh
% bang: use std hamiltonians binding

\emph{Bangeoneer's log, ninth day. Maze 15, Dirac's monopole in one choice of potential. Walked by leaps and
marches.}

\emph{A tiled cube with a small hole at its centre. Every line of the tiling was wound round the hole, like water
round a drain. Below the hole, from it to the floor, ran a line of red.}\\
\textbf{maud:} ok this one is beautiful and i hate it. why is everything spiralling\\
\textbf{Lumi:} There is a magnetic pole in the hole. Light here behaves as a charge would. Nothing pulls it
toward the pole; it is turned sideways, always, by an amount that depends on how near it is.\\
\textbf{maud:} and the red line\\
\textbf{Lumi:} That is the string. Do not fly into it.\\
\textbf{maud:} what happens if i fly into it\\
\textbf{Lumi:} I divide by zero. The potential I am using for this pole has a formula with $r(r + z)$
underneath, and straight down from the pole that is nothing.\\
\textbf{maud:} so theres a line of broken space under every magnet\\
\textbf{Lumi:} No. That is the important part. The space is fine there. The field is fine there. My
\emph{description} breaks there, and if I had chosen the other description it would break straight up instead.
Go next door.\\
\emph{Maze 16 was the same cube and the same pole. The spiral was the same spiral. The line of red was gone.}\\
\textbf{maud:} where did it go\\
\textbf{Lumi:} I am using both descriptions. The one that breaks below, above the pole; the one that breaks
above, below it. When a ray crosses the middle I hand it from one to the other, and change its momentum by
exactly the difference so that its velocity does not notice.\\
\textbf{maud:} so the string was never there\\
\textbf{Lumi:} The string was mine. I drew it red so that you would know.

\begin{figure}
(sized 15 11 (ink-walk 15 1))
\caption{Dirac's monopole in one choice of potential (maze 15): light wound round the pole, and under it the
string, where that choice of potential breaks.}
\end{figure}

\subsection{
### Entry 10: is it kept
}

\emph{Bangeoneer's log, tenth day. Maze 17, the Well. A room whose middle slows light, beside a plain room.}

\textbf{maud:} i aimed straight across and i went round a corner\\
\textbf{Lumi:} Light is slower in the middle of this room, so the quickest way across is not the straight one.
You took the quickest way. You always do; it is the only thing you know how to do.\\
\textbf{maud:} rude. ok but how do i know ur stepping it right. u said steppers drift\\
\textbf{Lumi:} There is a number that must not change. Ask for it before and after.\\
\emph{She set a ray going sideways from a point halfway out, and took twenty steps of a twentieth:}

\begin{bang}
(set well (get ((get hamiltonians bump) 3) H))
(set start (list (list 1/2 0 0) (aim well (list 1/2 0 0) (list 0 1 0))))
(well (nth start 0) (nth start 1))
(set later (iterate 20 (lambda (s) ((table-step rk4) (rates-of well) 1/20 s)) start))
(nth later 0)
(well (nth later 0) (nth later 1))
\end{bang}

\textbf{maud:} it started going straight up the page and it ended up way over on the left. so it bent. and H is
the same to four figures!!\\
\textbf{Lumi:} Now do it the cheap way.

\begin{bang}
(set cheaply (iterate 20 (lambda (s) ((table-step euler) (rates-of well) 1/20 s)) start))
(well (nth cheaply 0) (nth cheaply 1))
\end{bang}

\textbf{maud:} that is NOT the same number\\
\textbf{Lumi:} That ray has been given energy by its own arithmetic. In the window it would look perfectly
plausible. It would just be a picture of a different room.\\
\textbf{maud:} rule one again\\
\textbf{Lumi:} It is mostly rule one down here.

\subsection{
### Entry 11: the wall you cannot get to
}

\emph{Bangeoneer's log, eleventh day. Maze 29, a ball of hyperbolic space over a plane.}

\emph{A domed room over a floor that bulged away in every direction. Three small holes hung in it, the same
size, and the far ones looked much too small.}\\
\textbf{maud:} lumi how big is this space really. not the room. the space\\
\textbf{Lumi:} The model is a ball of radius two. The room we are in stops at a wall a little short of that, because
my numbers would run out before the space did.\\
\textbf{maud:} so if the wall wasnt there id hit the edge at two\\
\textbf{Lumi:} Fly at it. Keep your momentum the same and tell me your speed.

\begin{bang}
(set space (get ((get hamiltonians hyperbolic) 2) H))
(velocity space (list 0 0 0) (list 1 0 0))
(velocity space (list 1 0 0) (list 1 0 0))
(velocity space (list 19/10 0 0) (list 1 0 0))
(velocity space (list 199/100 0 0) (list 1 0 0))
\end{bang}

\textbf{maud:} one. then a half-ish. then a hundredth. then NOTHING. im not getting there am i\\
\textbf{Lumi:} The same push buys less and less of the page. By the rulers that are in here with you, the edge
is as far off as it ever was: there is a logarithm in the distance to it, and it does not end.\\
\textbf{maud:} so the edge of the ball is\\
\textbf{Lumi:} Not a place. Nothing is ever at it. It is how the page draws for ever.\\
\emph{Maud flew at it for a while anyway. The holes behind her got small very quickly.}

\begin{figure}
(sized 15 11 (ink-walk 29 1))
\caption{A ball of hyperbolic space over a plane (maze 29): three holes of one size, the far ones shrunk by the
space and not by distance alone.}
\end{figure}

\section{
## The stack: regions, charts, time and light
}
\label{stack-spaces}

A room is a region of space, and a ray goes through it straight, or bends by a Hamiltonian said once. The first
two parts say the regions and the charts that say a space otherwise, and how a straight ray leaves a region; the
third says time, a coordinate with the other three; the last two say light that bends.

% bang: fresh

\subsection{
### Fields and regions
}
\label{fields}

A room is a region of space, said as a sentence of atoms, and everything the walk asks of it
(whether a point is in it, which way its surface faces, where a ray leaves it) is asked of polynomials, exactly,
before any number is lowered. This section and the next say fields, atoms and regions, the polynomials under them, charts that
say a space otherwise, where a ray leaves a region, and the ways of finding it, each a sibling of the others.

% bang: use std tangent binding

\paragraph{
#### Fields
}

A \textbf{field} is an arrow out of a space. What it gives says what kind of field it is: a truth, and it is a
\emph{region}; a number, a \emph{scalar field}; a colour, a \emph{look}. A \textbf{ray} is an arrow into a space, from a
number of its own that says how far along it: a curve. To sample a field along a ray is to compose them:
$\mathrm{field} \circ \mathrm{ray}$, an arrow from that number.

\begin{itemize}
\item a region: point $\to$ truth; a scalar field: point $\to$ number; a look: point $\to$ colour;
\item a chart: point $\cong$ point, a way there and a way back;
\item a ray: how far along $\to$ point, and a field seen along it: how far along $\to$ what the field gives.
\end{itemize}

A field combines as its values do: regions by and and or, scalar fields by sums, looks by laying one over another. Chapter~\ref{arrows}'s
look was a field of colours over the first space, the screen; from here the space has three dimensions.

\paragraph{
#### Atoms and regions
}

An \textbf{atom} is one inequality, kept as $g \le 0$ with $g$ a polynomial in $x$, $y$ and $z$: the set of points
where $g$ is not above nothing. A positive multiple of $g$ is the same set, so the same atom: $g$ is kept with its
leading coefficient one or minus one, and two atoms that are one set as said are equal as kept. A \textbf{region} is
atoms said together, where every one holds; or several such, \emph{or} between them, where any does, as a peanut is
two balls (maze 22). What cannot be kept is refused and says why: $<$ and $>$, since a room
holds its surface; $=$, since a surface is named by the atom it bounds.

In the language an atom is a function of a point, and a region the points where each is not above nothing:

\begin{bang}
(set ball (lambda (x y z) (- (+ (square x) (+ (square y) (square z))) 4)))
(set within (lambda (g) (lambda (x y z) (not (above (g x y z) 0)))))
(set half-ball (lambda (x y z) (and ((within ball) x y z) (not (above 0 z)))))
(ball 1 1 1)
\end{bang}

A schematic of a region is a slice of it seen straight on. Cut by the plane $y = 0$ and seen from the side, the half
ball $x^2 + y^2 + z^2 \le 4,\ z \ge 0$ is a half disc:

\begin{figure}
(sized 12 6 (ink-set (lambda (x z) (half-ball x 0 z)) (over -3 3 -1/2 5/2)))
\caption{The half ball cut by $y = 0$: the points $(x, z)$ of it.}
\end{figure}

The gallery's rooms are such sentences. A hyperboloid's throat, $x^2 + y^2 - z^2 \le 1$, is a tube that narrows to a
waist and opens again; cut by $y = 0$ it is the room between the two branches of a hyperbola, and no chord of it need
stay in it:

\begin{figure}
(set throat (lambda (x y z) (- (- (+ (square x) (square y)) (square z)) 1)))
(sized 12 9 (ink-set (lambda (x z) ((within throat) x 0 z)) (over -3 3 -3 3)))
\caption{The throat $x^2 + y^2 - z^2 \le 1$ cut by $y = 0$, $z$ upward.}
\end{figure}

\paragraph{
#### Polynomials, before any number
}

Under every atom is the \textbf{engine}: exact polynomials in $x$, $y$ and $z$, their coefficients fractions. A
polynomial is kept as its terms, each a monomial and the coefficient on it, none of them nothing; so two polynomials
that are equal are equal as kept. What a walk asks of a surface it asks here first: an atom's value at a point,
exactly; its slope, by differentiation said as a rule on terms; and the atom seen through a chart, by putting the
chart's polynomials in for $x$, $y$ and $z$.

The engine's slope is said, as terms; the tangent functor's is run, as numbers. They are two ways to one answer, and
they agree exactly. The ball's $g$ at $(1, 2, 0)$, moving along the first axis, moves $2x = 2$:

\begin{bang}
(pushed (lambda (p) (ball (nth p 0) (nth p 1) (nth p 2))) (list 1 2 0) (list 1 0 0))
\end{bang}

A \textbf{quadric} is an atom of degree two at most, and only an atom of degree two at most is made one: Apollonius's
conics \cite{apollonius}, a dimension up. Along a ray
$x = a + \tau d$ it is a quadratic in $\tau$: its \emph{square part} at the heading $d$, its slope at $a$ along $d$,
and its value at $a$.
\[ g(a + \tau d) = q(d)\, \tau^2 + (\nabla g(a) \cdot d)\, \tau + g(a) \]
The square part may be nothing for a way that is not nothing: the saddle $z \le x^2 - y^2$ has none along $x = \pm y$,
its null cone, and a ray that way meets its surface as a plane, once. The throat's square part, $u^2 + v^2 - w^2$
along a way $(u, v, w)$, is nothing on the cone $w^2 = u^2 + v^2$: a ray along that cone meets the throat's surface at
most once, and may stay inside it for ever.

\subsection{
### Charts and rays
}
\label{charts}
\paragraph{
#### A chart
}

A \textbf{chart} is a space said otherwise, losing nothing: a map of space with a way back. The tree's are affine,
$x \mapsto Mx + t$, exact, the way back solved rather than said, and proved where it is solved: a shift moves every
point by the same; a map says where each coordinate goes, a sum of degree one in where it was. Charts compose, one
after another, and each has a way back: they are a groupoid, a monoid whose every element can be undone.

An atom seen through a chart is the atom of the points the chart carries into it: $g \circ \mathrm{chart}$, put
through the engine and kept as an atom is. So whether a chart carries one surface onto another, and which way round,
is a question of two atoms being equal, which equality of polynomials answers. Through the shift by $(-2, 0, 0)$ the
ball is the ball about $(2, 0, 0)$:

\begin{bang}
(set shift (lambda (by) (lambda (x y z) (add (list x y z) by))))
(set seen-through (lambda (g chart)
  (lambda (x y z) (let ((p (chart x y z))) (g (nth p 0) (nth p 1) (nth p 2))))))
((seen-through ball (shift (list -2 0 0))) 2 0 0)
\end{bang}

\begin{figure}
(set moved (within (seen-through ball (shift (list -2 0 0)))))
(sized 12 6 (ink-set (lambda (x y) (moved x y 0)) (over -3 3 -3/2 3/2)))
\caption{The ball seen through the shift by $(-2, 0, 0)$, cut by $z = 0$: the ball about $(2, 0, 0)$.}
\end{figure}

Beyond affine maps lie the maps that keep angles. In space these are the M\"obius maps, made of the affine ones and
\emph{inversion} in a sphere, $x \mapsto c + \rho^2 (x - c) / |x - c|^2$; so Liouville proved \cite{liouville}. Planes and spheres go to
planes and spheres, any other quadric to a quartic; a room between two spheres, inverted, has its hole for its shell.
Flat light through an inversion is light in an index (section~\ref{rays}). The tree refuses these today: a chart is affine, and a
turn with no exact matrix is refused. They are the next charts.

\paragraph{
#### Where a ray leaves a region
}

A ray in a room goes until it meets a surface of it. Along the ray an atom is a quadratic in $\tau$, and the ray leaves
the atom where it first \emph{rises} through its surface: where $g$ goes from not above nothing to above it. Where the
room is all its atoms held together, the ray leaves it at the nearest such root. A ray starts a hair behind where it
stands, so that a surface it is just leaving is not met again at once.

The roots of $a\tau^2 + b\tau + c$ are said by every school, and the school's way loses digits: where $b$ is large, the
smaller root is a difference of two nearly equal numbers. For $\tau^2 + 10000\tau + 1$, whose smaller root is about
$-0.0001$, in f32:

\begin{bang}
(set school (lambda (a b c) (/ (+ (neg b) (sqrt (- (square b) (* 4 (* a c))))) (* 2 a))))
(school 1 10000 1)
\end{bang}

Nothing: every digit cancelled. The way that loses none takes the root that adds, never the one that subtracts, and
finds the other from it, since the two multiply to $c/a$ \cite[§5.6]{numerical-recipes}:

\begin{lemma}
With $q = -\tfrac{1}{2}\left(b + \mathrm{sign}(b)\sqrt{b^2 - 4ac}\right)$, the roots are $q/a$ and $c/q$, and neither is
a difference of nearly equal numbers.
\end{lemma}

\begin{bang}
(set q (lambda (a b c) (* (neg 1/2) (+ b (sqrt (- (square b) (* 4 (* a c))))))))
(/ 1 (q 1 10000 1))
\end{bang}

The walk's own way to a surface (BAG/steppers.bang, \emph{rising}) is this: of the two roots, the greater where the
square part is above nothing, else the lesser; a plane, with no square part, at $-c/b$; and where the surface is never
risen through, or only behind by more than a hair, as far as there is.

\paragraph{
#### Siblings
}
\label{siblings}

A \textbf{sibling} is another way to the same answer, with what it may miss. The walk has three ways to its next
surface, each a stepper said once in bangscript:

\begin{itemize}
\item \textbf{leaps}: at once to the nearest rising root of the room's atoms. In a flat room a ray goes straight, so one
step goes from surface to surface, whatever the length: exact, for quadrics.
\item \textbf{chords}: steps of one length; where a surface is passed within a step, seen by its atom's sign where the
step ends, the step is cut short there, solved exactly. A surface met and left within one step is not seen.
\item \textbf{fixed steps}: steps of one length, a surface passed met where the step ends, past it by as much as a step.
\end{itemize}

Each is cheaper or more general than the one above it, and each misses more. The \textbf{affordance} is the sibling
chosen: the cheapest whose bound is under the stage, what the reader cannot tell apart. The frame chooses so (section~\ref{affordance}); this
chapter only says the siblings.

For an atom of higher degree, the quadratic's formula is gone, and one way to a root is a ladder. The roots of $g$'s
derivative along the ray cut it into spans where $g$ is monotone; a span whose ends differ in sign holds one root, found
by halving; a span with none gives its far end, so the cuts stay in order with nothing sorted, and a vanishing
leading coefficient is no special case. Degree $m$ rests on degree $m - 1$, down to a quadratic, whose roots are
had by formula. The walk climbs it (BAG/geometry.bang, \emph{rising}): an atom past a quadric is expanded along the ray
while writing, its degree known, and its root halved for a number of times known too; a quadric keeps its formula, the
ladder's lowest rung. So leaps and chords meet a wall of any degree exactly, and Cayley's cubic room is walked by
every way the gallery has.

\paragraph{
#### Many points at once
}

A field is run over many points at once: a picture is a field run over a grid, a point to a lane. Every figure of
these sections is so: its field written into an arrow once and run on the 5800, eight lanes a register, every thread of
the machine. A warp of the 3080's 32 lanes could take a polynomial at 32 places at once and narrow a root's bracket
32-fold a step, where halving narrows it twofold: the shape of the work fitted to the shape of the chip.

\paragraph{
#### What a room is made of
}

A \textbf{carrier} is what a room is made of: what every kind of room owes is a state, an arrival, and a way from the
one to the next. The tree's rooms are of one carrier, the smooth: regions of atoms, rays that go straight or bend by a
Hamiltonian. Others are wanted, and each would be one more model, never a branch on kinds: a lattice and its rule, a room that
is a state machine and its choices, a room made by a rule (a sponge, its points' digits), a distance walked by sphere
tracing. A door between unlike carriers is a contract: an arrival in one, a state in the next, and what is kept.

\subsection{
### Time
}
\label{spacetime}

Until here a space was three numbers a point, and still. This section says the fourth, and with it what moves. An
atom, a chart and a ray are what they were, of one coordinate more.

\paragraph{
#### A fourth coordinate
}

A point of a space is four numbers: $x$, $y$, $z$ and $t$. An atom is one inequality $g \le 0$ with $g$ a polynomial in
the four, and a region is atoms said together, or several such, as before. A \textbf{moment} is a value of $t$, and
the \textbf{slice} of a region at a moment is what of it is then: a region of the other three. A region is
\textbf{still} where no atom of it mentions $t$: every slice of it is the same, and every room of the two sections
before this one is so.

What moves is a region that mentions $t$. A ball of radius $\tfrac12$, thrown along $x$ at a speed of one half, is the
atom
\[ (x - \tfrac12 t)^2 + y^2 + z^2 \le \tfrac14 \]
one quadric in four variables, and nothing about it moves. At the moment 1 the point $(1, 0, 0)$ is on its surface:

\begin{bang}
(set thrown (lambda (x y z t) (- (+ (square (- x (* 1/2 t))) (+ (square y) (square z))) 1/4)))
(thrown 1 0 0 1)
\end{bang}

\begin{figure}
(sized 12 9 (ink-set (lambda (x t) (not (above (thrown x 0 0 t) 0))) (over -2 2 -2 2)))
\caption{The thrown ball cut by $y = 0$ and $z = 0$, $t$ upward: a band aslant, each slice of it the ball where it is
then. How far it leans is its speed.}
\end{figure}

So motion is shape. Whether a thing moves is no kind of thing: it is whether its atoms mention $t$, as whether a wall
is curved is whether its atom is of degree two. A wall may mention $t$ as a ball may: $x \le t$ is a wall that goes, a
room that grows; a door that opens is a patch whose atoms do. And what the engine asks of an atom it asks as it did,
of one variable more: its value at a point, its slope, the atom seen through a chart.

\paragraph{
#### A chart that mentions time
}

A chart is a space said otherwise (section~\ref{charts}), and the space has four coordinates. Through the chart
$(x, y, z, t) \mapsto (x - \tfrac12 t,\ y,\ z,\ t)$ the ball at rest about the middle, $x^2 + y^2 + z^2 \le \tfrac14$, is
the thrown one. That is section~\ref{charts}'s shift, by an amount that is $t$'s: Galileo's chart. So a thing's own
space, in which it is at rest, and a room in which it moves are one space said two ways; and whether such a chart
carries one surface onto another is, as there, a question of two atoms being equal, answered once for every moment.

The charts that keep moments, each slice carried onto a slice, are a groupoid as the still ones are, and the still
ones are among them. A chart that mixes $t$ with the rest, one moment's points sent to several, is Lorentz's; what
tells the two apart is whether light takes time (section~\ref{rays}).

\paragraph{
#### A ray is a curve
}

A ray is an arrow into a space from a number of its own (section~\ref{fields}), and that number is not $t$. A ray of
light, as the walk has it, takes no time: every point of it is of one moment, and it lies in a slice. A thing thrown
is a ray as well, and $t$ goes on along it: its curve crosses the slices, a point a moment. Both are curves of the
one space. They differ in how $t$ goes along them, and that is said by the function that says how a ray bends
(section~\ref{rays}).

The engine keeps this: its polynomials are of the four, a sentence may say $t$, and an atom seen through a chart
keeps the moment (\texttt{wildbang --atom} says a thrown ball as it is kept, and how it goes along $t$). And the walk
is of a slice. Its points are of space, and the moment is the walk's own: one number, given with the eye, and asked
only by a polynomial that says $t$ (BAG/geometry.bang, \emph{coordinate}). So a room may say $t$, and is walked as it
is then:

\begin{figure}
(sized 15 11 (ink-walk 24 1))
\caption{A ball thrown across a room (maze 24), at the moment nothing. The room's sentence says the ball's hole with
$t$ in it, and the walk is of its slice.}
\end{figure}

\begin{lemma}
A moment's slice is the maze said still there: walked at a moment, a maze that says $t$ comes to the colours of the
maze whose rooms are its own with that moment put in for $t$ (src/mazes.rs).
\end{lemma}

A chart may say $t$ too, and so a gluing (chapter~\ref{mazes}): its way back is the way back of the chart it is at
the moment nothing, of a point less what the moment moved it by, solved and proved as any chart's is.

\subsection{
### Hamiltonians
}
\label{rays}

% bang: fresh

Light that bends. In a flat room a ray goes straight, and section~\ref{charts} found where it leaves; in a room that says a
Hamiltonian, it bends, and the way it bends is said once, as one function. This section and the next say that function, a Hamiltonian;
gets its equations of motion by running it; aims a ray by it; steps it by tables kept as data; and says the Hamiltonians of
the gallery's curved rooms: an index, a monopole, a well, a body. They provide the library the walk marches
by, \emph{hamiltonians}.

% bang: use std

\paragraph{
#### A ray, and its state
}

A \textbf{ray} is a curve in a space (section~\ref{fields}). In a flat room it is a point and a heading, and goes
straight: its place $\tau$ along it is the point plus $\tau$ times the heading, \emph{along} of chapter~\ref{arrows}. In a room that bends light, a
heading is not enough to say where the ray goes next. Its state is a point $x$ and a \textbf{momentum} $p$, and its
motion is said by a Hamiltonian.

\begin{definition}
A \textbf{Hamiltonian} is a function $H(x, p)$ of a point and a momentum, giving a number. A room that bends light says
one, and nothing else of how it bends.
\end{definition}

\[ \dot x = \frac{\partial H}{\partial p}, \qquad \dot p = -\frac{\partial H}{\partial x} \]

Hamilton's equations say how a state moves: its velocity is how $H$ moves with $p$, its force how $H$ moves against
$x$. Hamilton found them for light first, a whole system of rays by one function \cite{hamilton-rays}, and only then
turned them on moving bodies \cite{hamilton-dynamics}: a ray traced by a Hamiltonian is the first thing a Hamiltonian
was for. Along such a motion $H$ is kept. Light in a medium, a charge in a field, a ray in a curved space: each is a choice
of $H$, and the walk is the same for all of them.

\paragraph{
#### Hamilton's equations, by running
}

A slope is never said (chapter~\ref{terms}): the tangent functor gives it by running. So the rates of a state are $H$ pushed along
each of the six ways a state can move, three of $x$ and three of $p$. \emph{moved} is how $H$ moves at $(x, p)$ as $x$
moves by $dx$ and $p$ by $dp$; the velocity is $H$ moved along each way of $p$, the force against each way of $x$; and
both together are the rates of a state, a function from a state to how it moves.

\begin{bang}[provides hamiltonians]
(use std tangent)

(set ways (list (list 1 0 0) (list 0 1 0) (list 0 0 1)))
(set still (list 0 0 0))

(set moved (lambda (H x p dx dp)
  (nth (pushed (lambda (s) (H (nth s 0) (nth s 1))) (list x p) (list dx dp)) 1)))

(set velocity (lambda (H x p) (map (lambda (e) (moved H x p still e)) ways)))
(set force (lambda (H x p) (map (lambda (e) (neg (moved H x p e still))) ways)))
(set rates-of (lambda (H) (lambda (s) (list (velocity H (nth s 0) (nth s 1)) (force H (nth s 0) (nth s 1))))))
\end{bang}

Free light, $H = \tfrac12 |p|^2$, has its momentum for its velocity, and no force (nothing, with a sign: chapter~\ref{numbers}):

\begin{bang}
(set free (lambda (x p) (/ (dot p p) 2)))
(velocity free (list 0 0 0) (list 1 2 0))
(force free (list 0 0 0) (list 1 2 0))
\end{bang}

\begin{lemma}
The rates derived are the rates said: for Maxwell's fisheye, an index whose Hamilton's equations are known in closed
form, the velocity and force got by running $H$ are those equations at every state: run in polynomials, the two are
one polynomial for each rate (src/lang/tests.rs).
\end{lemma}

\paragraph{
#### Aiming a ray
}

A ray sets out from the eye along a heading, a velocity; the state wants a momentum. The momentum whose velocity is a
given one is Legendre's transform of $H$, and where $H$ is quadratic in $p$ it is read off the velocity: the velocity is
then affine in $p$, $v(p) = b + Mp$, with $b = v(0)$ and the $j$-th column of $M$ the velocity at $e_j$ less $b$; so
$p = M^{-1}(u - b)$, solved by Cramer's rule, a determinant and three cross products.

\begin{bang}[provides hamiltonians]
(set aim (lambda (H x u)
  (let ((b (velocity H x still))
        (c (map (lambda (e) (sub (velocity H x e) b)) ways))
        (w (sub u b))
        (across (cross (nth c 1) (nth c 2)))
        (det (dot (nth c 0) across)))
    (list (/ (dot w across) det) (/ (dot (nth c 0) (cross w (nth c 2))) det) (/ (dot (nth c 0) (cross (nth c 1) w)) det)))))
\end{bang}

In a medium of index 2, light goes at half its momentum's length, so to go at one it is aimed with four:

\begin{bang}
(set slow (lambda (x p) (/ (dot p p) 8)))
(velocity slow (list 0 0 0) (list 4 0 0))
(aim slow (list 0 0 0) (list 1 0 0))
\end{bang}

\begin{lemma}
The aim's velocity is the velocity asked: $\partial H/\partial p$ at the aim is $u$.
\end{lemma}

A potential moves the aim and not the path: with $H = \tfrac12 |p - A|^2$ and $A$ constant, the velocity is $p - A$, so
the aim of $u$ is $u + A$, and light goes as straight as it would with none. Only a potential that varies, whose curl is
a field, bends anything.

\paragraph{
#### Ways of saying a Hamiltonian
}

Most Hamiltonians are said one of a few ways, each a function that makes a Hamiltonian of what varies in space. Light in an
\emph{index} $n(x)$ goes at $1/n$: $H = \tfrac12 |p|^2 / n^2$, and Fermat's least time is its ray. A charge in a
\emph{potential} $A(x)$ has $p - A$ for its kinetic momentum: $H = \tfrac12 |p - A|^2$. Light \emph{on a graph}, the
graph of a curve $f$ over $x$ times the square of $y$ and $z$, goes in the lengths the graph has where it lies: along $x$
they are $\sqrt{1 + f'^2}$ times longer, so $H = \tfrac12 \bigl(p_x^2 / (1 + f'(x)^2) + p_y^2 + p_z^2\bigr)$; $f'$ is
never said, but got by running $f$ in the tangent. The curve's own height is no coordinate of the room, and light does
not feel it: only how long the curve is. A \emph{conformal} metric,
lengths scaled by $\psi(x)^2$, gives $H = \tfrac12 |p|^2 \psi^{-4}$. A metric in general is $\tfrac12\, p \cdot g^{-1} p$;
the gallery has not wanted one yet. A \emph{wind} $w$ adds $w \cdot p$: light is carried by it, and the way from one
point to another is not as long as the way back, so its lengths are a norm that is no inner product's.

\begin{bang}[provides hamiltonians]
(set in-index (lambda (n) (lambda (x p) (/ (dot p p) (* 2 (square (n x)))))))
(set in-potential (lambda (A) (lambda (x p) (let ((d (sub p (A x)))) (/ (dot d d) 2)))))
(set in-wind (lambda (w) (lambda (x p) (+ (/ (dot p p) 2) (dot (w x) p)))))
(set on-graph (lambda (f)
  (lambda (x p)
    (let ((rise (nth (pushed f (nth x 0) 1) 1)))
      (/ (+ (/ (square (nth p 0)) (+ 1 (square rise))) (+ (square (nth p 1)) (square (nth p 2)))) 2)))))
(set conformal (lambda (psi) (lambda (x p) (let ((q (square (psi x)))) (/ (dot p p) (* 2 (square q)))))))
\end{bang}

\paragraph{
#### The monopole, two ways
}

Dirac's monopole of strength $g$ is a magnetic field $g\,x/r^3$ out of a point \cite{dirac}. No one potential says it everywhere: in
one choice, $A = s g (-y, x, 0) / (r(r + sz))$, whose curl is the field for either sign $s$, the potential breaks where
$r(r + sz)$ is nothing, at the pole and along a half-axis, the \emph{string}: below the pole for $s = 1$, above it for
$s = -1$. Wu and Yang said the monopole without a string \cite{wu-yang}: two choices, the north one above the pole's plane and the
south one below, handed over where they meet. The two differ by a change of potential, closed and winding round the
axis, so a charge's velocity is the same in either; handing over, its momentum is changed by the difference of the two
aims at rest.

\begin{bang}[provides hamiltonians]
(set dirac-potential (lambda (g s)
  (lambda (x)
    (let ((r (long x)) (k (/ (* s g) (* r (+ r (* s (nth x 2)))))))
      (list (* k (neg (nth x 1))) (* k (nth x 0)) 0)))))
(set handed-over (lambda (from to x p) (add (sub p (aim from x still)) (aim to x still))))
(set dirac-edge (lambda (s) (lambda (x) (let ((r (long x))) (* r (+ r (* s (nth x 2))))))))
\end{bang}

Maze 15 is the monopole in one choice, its string drawn as a wall where a ray meets it; maze 16 is Wu and Yang's,
no string anywhere, the two choices one family whose member is the sign.

\subsection{
### Light, stepped
}
\paragraph{
#### A step, by a table
}

A Hamiltonian's motion is stepped by a table. An explicit Runge--Kutta method is a \emph{Butcher table} \cite{butcher}: rows $a$ saying where
each stage is taken, from the stages before it, and weights $b$ saying how the stages are summed. A table is data, a
record of lists of fractions, and one function steps a state by any table: the state is any tree of numbers, so a
point and a momentum, or anything else, are stepped alike. A weight that is nothing, said, is not written.

\begin{bang}[provides hamiltonians]
(set tree-add (lambda (a b) (zip-tree + a b)))
(set tree-scale (lambda (c t) (map-tree (lambda (v) (* c v)) t)))
(set weighs? (lambda (c) (exactly (above (* c c) 0))))
(set moved-by (lambda (s h cs ks)
  (fold (lambda (done j) (if (weighs? (nth cs j)) (tree-add done (tree-scale (* h (nth cs j)) (nth ks j))) done))
        s (range (length cs)))))
(set table-step (lambda (table)
  (lambda (rates h s)
    (let ((ks (fold (lambda (ks row) (append ks (list (rates (moved-by s h row ks))))) (list) (get table a))))
      (moved-by s h (get table b) ks)))))

(set euler (record (a (list (list))) (b (list 1))))
(set midpoint (record (a (list (list) (list 1/2))) (b (list 0 1))))
(set kutta3 (record (a (list (list) (list 1/2) (list -1 2))) (b (list 1/6 2/3 1/6))))
(set rk4 (record (a (list (list) (list 1/2) (list 0 1/2) (list 0 0 1))) (b (list 1/6 1/3 1/3 1/6))))
\end{bang}

A spring, $H = \tfrac12 (x^2 + p^2)$, is a circle in its state's plane, its energy one half for ever. Stepped a tenth at
a time for a hundred steps, Euler's table spirals out, the midpoint's barely drifts, and the classic fourth order
\cite{kutta} keeps it to six places:

\begin{bang}
(set spring (lambda (s) (list (nth s 1) (neg (nth s 0)))))
(set energy (lambda (s) (/ (+ (square (nth s 0)) (square (nth s 1))) 2)))
(set stepped (lambda (table) (iterate 100 (lambda (s) ((table-step table) spring 1/10 s)) (list 1 0))))
(energy (stepped euler))
(energy (stepped midpoint))
(energy (stepped rk4))
\end{bang}

\paragraph{
#### The gallery's Hamiltonians
}

A room of a maze says its Hamiltonian by name and numbers, \texttt{hamiltonian room: bump 3}, and the name is one of
these. Each is a record of its Hamiltonian, $H$; or of a family of Hamiltonians and the member that holds at a point, where light that passes
from one member to another keeps its velocity and the far member aims it afresh, as through a door.

\begin{itemize}
\item \textbf{dirac} $g$: the monopole in one choice of potential, its string below the pole.
\item \textbf{wu-yang} $g$: the same monopole in Wu and Yang's two choices, one family, no string.
\item \textbf{bump} depth: the Well, an index $1 + d\,(1 - x^2)^2 (1 - y^2)^2 (1 - z^2)^2$, one with no slope on the
faces of the cube about the origin, so the Well can be glued to a plain room.
\item \textbf{body} $m$ $R$: a body's well, Brill and Lindquist's $\psi = 1 + \tfrac{m}{2r}(1 - r^4/R^4)^3$, conformal,
flat outside its support $r \le R$ \cite{brill-lindquist}.
\item \textbf{zigzag} $k$: light on the graph of a zigzag of $k/x$, rising and falling between $-1$ and $1$ at a slope
of one in $k/x$: the topologist's sine curve, said with a floor where the language has no sine, its closure the same
space. Toward $x = 0$ the curve is endless, and its slope breaks there: the cover finds the face, and the walk lights
it.
\item \textbf{hyperbolic} $R$: hyperbolic space in Poincaré's ball of radius $R$, lengths $2R/(R^2 - r^2)$ times
Euclid's. Said as the speed light goes at, a polynomial, so nothing breaks: the sphere $r = R$ is infinitely far, and
no ray reaches it.
\item \textbf{hyperbolic-plane} $R$: the hyperbolic plane in Poincaré's disc of radius $R$ across $x$ and $y$, times a
line along $z$, flat.
\item \textbf{channel} $s$: a wind along $x$ through the square of $y$ and $z$ from $-1$ to $1$, $s(1 - y^2)(1 - z^2)$,
strongest in the middle and still at the walls.
\end{itemize}

\begin{bang}[provides hamiltonians]
(set zigzag-of (lambda (k)
  (lambda (x) (let ((w (/ (+ (/ k x) 1) 4))) (- 1 (* 4 (abs (- (- w (floor w)) 1/2))))))))
(set hamiltonians (record
  (dirac (lambda (g) (record (H (in-potential (dirac-potential g 1))))))
  (wu-yang (lambda (g)
    (record (family (lambda (s) (in-potential (dirac-potential g s))))
            (member (lambda (x) (choose (above 0 (nth x 2)) -1 1))))))
  (bump (lambda (depth)
    (record (H (in-index (lambda (x) (+ 1 (* depth (fold * 1 (map (lambda (c) (square (- 1 (* c c)))) x))))))))))
  (zigzag (lambda (k) (record (H (on-graph (zigzag-of k))))))
  (hyperbolic (lambda (R)
    (record (H (lambda (x p) (/ (* (dot p p) (square (- (* R R) (dot x x)))) (* 8 (* R R))))))))
  (hyperbolic-plane (lambda (R)
    (record (H (lambda (x p)
      (let ((across (+ (square (nth x 0)) (square (nth x 1)))) (flat (+ (square (nth p 0)) (square (nth p 1)))))
        (/ (+ (/ (* flat (square (- (* R R) across))) (* 4 (* R R))) (square (nth p 2))) 2)))))))
  (channel (lambda (s)
    (record (H (in-wind (lambda (x) (list (* s (* (- 1 (square (nth x 1))) (- 1 (square (nth x 2))))) 0 0)))))))
  (body (lambda (m R)
    (record (H (conformal (lambda (x)
      (let ((r (long x)) (v (max (- 1 (/ (square (square r)) (square (square R)))) 0)))
        (+ 1 (/ (* (/ m 2) (* v (* v v))) r)))))))))))
\end{bang}

Light in the Well bends toward where the index is higher, the middle; there, to go at one, a ray is aimed with $n^2$:

\begin{bang}
(set well (get ((get hamiltonians bump) 3) H))
(force well (list 1/2 0 0) (list 1 0 0))
(aim well (list 1/2 0 0) (list 1 0 0))
\end{bang}

Brill and Lindquist's well uncut, $\psi = 1 + m/2r$, is its own image through the inversion in its throat $r = m/2$:
Einstein and Rosen's bridge \cite{einstein-rosen}, proved as terms in an earlier tree. The gallery's body is that well near the body, cut
down to its support so that it is flat outside. A ray passing at a distance $b$ is bent by about $2m/b$. Seen from
inside, the well folds the room round it:

\begin{figure}
(use binding)
(sized 15 11 (ink-walk 18 1))
\caption{A body's well, cut down to its support (maze 18), walked by leaps and marches.}
\end{figure}

\paragraph{
#### A march
}

Where some room bends light, a step of the walk there is a \textbf{march}: one table step of the room's Hamiltonian,
timed to go about a step's length of path, its time the length over the speed; its chord, from where it set out to
where it ends, met by the room's surfaces as a straight step's chord is (section~\ref{siblings}), and cut where it meets one, the
momentum taken along the step as far. Where the member at the end is another, the velocity is kept and the momentum
aimed afresh in the other. A space with no light is walked exactly as before any room could bend light: nothing of a
march is written.

\begin{lemma}
$H$ is kept along a march, to within what the table's order leaves; and a ray whose Hamiltonian keeps $H(x, -p) = H(x, p)$,
turned round, retraces its way.
\end{lemma}

\paragraph{
#### Time, and its momentum
}

With $t$ a coordinate (section~\ref{spacetime}) a state is a point of four numbers and a momentum of four: beside
$p$, the momentum $E$ that goes with $t$. What moves it is then no function of time. It is a \textbf{constraint}, a
function $K(x, t, p, E)$ that is nothing along a ray, and Hamilton's equations are of the ray's own number $s$:
\[ \frac{dx}{ds} = \frac{\partial K}{\partial p}, \qquad \frac{dt}{ds} = \frac{\partial K}{\partial E}, \qquad
   \frac{dp}{ds} = -\frac{\partial K}{\partial x}, \qquad \frac{dE}{ds} = -\frac{\partial K}{\partial t} \]
Time is on neither side of them. How $t$ goes along a ray is one of the rates, had by running as the others are.

\begin{itemize}
\item $K = E + H(x, p)$: $t$ goes on as $s$ does, and the rest are Hamilton's equations as this chapter had them. A
thing thrown.
\item $K$ that does not mention $E$: $t$ does not go on at all. Light that takes no time, which is the walk's.
\item $K$ that does not mention $t$: $E$ is kept. A still space.
\item $K = \tfrac12 (|p|^2 - E^2 / c^2)$: light that takes time, at the speed $c$; Lorentz's charts are the ones that
keep it.
\end{itemize}

So whether a space is Galileo's or Lorentz's is no other way of building it: it is which $K$ is said. The tree says
$H$, and marches by $s$ within a slice; nothing of $E$ is written.

\paragraph{
#### A Hamiltonian seen through a chart
}

A chart carries points (section~\ref{charts}). Carried with them, a momentum goes by the inverse transpose of the chart's
Jacobian: $x \mapsto \mathrm{chart}(x)$ and $p \mapsto J^{-T} p$, where $J^{-1}$ at $x$ is the Jacobian of the way back at
$\mathrm{chart}(x)$, so nothing is inverted. This \emph{lift} keeps $p \cdot dx$, and that is what makes a chart a chart of
states: lifts of maps and changes of potential are all the changes of description that keep Hamilton's equations
Hamilton's.

A Hamiltonian seen through a chart is the Hamiltonian of the states the lift carries into it. With time and its momentum $E$ beside
the rest, put $E + H$ through the lift; it comes back $cE + d$, and the Hamiltonian there is $d/c$, in the chart's own time.
Through a chart moving at $v$, a wind $-p \cdot v$ falls out, with no rule for it; through one whose time runs twice as
fast, the Hamiltonian is twice the Hamiltonian. Newton's light through Lorentz's chart does not come back so, and is refused:
relativity wants a Hamiltonian constraint, $K(x, t, p, E) = 0$.

The tree does not lift yet. Through a door the walk carries a ray's velocity as it carries a heading (chapter~\ref{mazes}), and
the far room aims it afresh: the same velocity, a new momentum. Where the far Hamiltonian is the near one seen through the
door's chart, the lift would give that momentum; where it is another, two media meet, and the momentum along the
surface is kept and the part across solved again: refraction, its critical angle, and a mirror past it.
