% book: BOOK.bangex.md
% Appendix C: the .bangex.md format, said in itself (it was BANGEX.bangex.md): wildbang sets it as a page
% (src/read/bangex/), and an editor that colours markdown colours its headings, since each is said as markdown's too.

\chapter{
# The .bangex.md format
}
\label{format}

A .bangex.md is LaTeX: wildbang reads a little of it and sets it as an article sets its pages, in Latin Modern, its
math by TeX's rules. It is named for markdown so that every reader of markdown finds it, and it is written so that
an editor that colours markdown (xed, say) colours it well too. This page says what is read, and the one policy
that keeps both readers happy.

\section{
## The policy: headings said twice
}

A heading is said for both readers at once: the command on its own line, the heading on the next with as many
hashes as markdown would give it, and the closing brace on its own line. wildbang drops the hashes; markdown sees a
heading. Line breaks inside the braces change nothing that is set.

\begin{verbatim}
\title{
# The title
}

\section{
## A section
}

\subsection{
### A subsection
}

\paragraph{
#### A paragraph's heading
}
\end{verbatim}

A paragraph is ended by a blank line, in both readers. Lines are best kept short, a hundred and twenty characters
or less, so a diff shows what changed.

\section{
## What is read
}

\begin{itemize}
\item \textbf{the title page}: title, subtitle, author, date, and the title set where maketitle stands;
\item \textbf{the abstract}, narrower and smaller; and a \textbf{quotation}, as narrow, in italic, its source after a
last paragraph begun with an em dash set flush right, as a chapter's epigraph is;
\item \textbf{chapters}, numbered from 0, and after \textbf{appendix} lettered; their \textbf{sections and
subsections} numbered by them, as this one's are, and an article's from 0; and under a subsection a
\textbf{paragraph}'s heading, which has no number;
\item \textbf{the contents}, the chapters, their sections and subsections as the page says them;
\item \textbf{bold and italic}, and the signs: dashes, quotes, ties, the section sign;
\item \textbf{lists}, bulleted and numbered, and \textbf{code} kept as written;
\item \textbf{bangscript} said as the page is read, each form with what it came to, and \textbf{pictures} in ink;
\item \textbf{lemmas, theorems and definitions}, numbered together, by the chapter; and \textbf{exercises}, apart;
\item \textbf{citations} and the \textbf{references} they make, from a BibTeX file;
\item \textbf{footnotes} in a paragraph, a number raised where each stands and its text under a rule where its
section ends, numbered from 1 a chapter;
\item \textbf{tables}, a column a letter, cells split by \&, rows ended by a line break, rules by \textbf{hline};
\item \textbf{math}, inline as $e^{i\pi} + 1 = 0$ and displayed:
\end{itemize}

\[ \int_0^1 x^2 \, dx = \frac{1}{3} \]

A table is LaTeX's \emph{tabular}: its columns said as letters, l, r or c, as each column's cells are set; each
column as wide as its widest cell, the whole shrunk to the measure where it is wider. The gate's summary keeps its
comparisons so:

\begin{tabular}{lrrr}
\hline
\textbf{stat} & \textbf{then} & \textbf{now} & \textbf{change} \\
\hline
tests & 63 & 71 & +8 \\
a walk's kernel, the Well & 239,241 lines & 1,081 instructions & $-99.5\%$ \\
\hline
\end{tabular}

\section{
## A book of pages
}

A page may say another in its place: \texttt{\textbackslash{}include\{BOOK/1-arrows\}} says the page
BOOK/1-arrows.bangex.md there, as LaTeX's include does, from the working directory. The book is so: a page of its
title, its abstract and its contents, then its chapters, each a page of its own.

\begin{verbatim}
\tableofcontents
\include{BOOK/0-dream}
\include{BOOK/1-arrows}
\appendix
\include{BOOK/A-5800X}
\end{verbatim}

A chapter opened alone is numbered as it is in its book, where its first line says which book it is of:

\begin{verbatim}
% book: BOOK.bangex.md
\end{verbatim}

Before any page is read, what its book knows is gathered, as LaTeX keeps it in its .aux: every number the book gives,
in order, what each label stands for, and the works it cites. A chapter opened alone is read against its book's
gathering, from where its page begins there, so that Lemma 1.2 is Lemma 1.2, a reference answered and a work numbered,
wherever it is read. A page that would include itself is refused, and says so where it stands.

\section{
## References
}

A work is cited as LaTeX cites it, \texttt{\textbackslash{}cite\{sicp\}}, or with where in it,
\texttt{\textbackslash{}cite[§4.1.7]\{sicp\}}: set as [3] or [3, §4.1.7]. Works are numbered over the whole text, in the
order they are first cited, so a number is a work's wherever it is cited, and a chapter opened alone numbers them as its
book does. The works are kept in BibTeX's own form, in a file any LaTeX tool reads:

\begin{verbatim}
@book{sicp,
  author    = {Harold Abelson and Gerald Jay Sussman and Julie Sussman},
  title     = {Structure and Interpretation of Computer Programs},
  edition   = {2}, publisher = {MIT Press}, year = {1996},
  file      = {references/sicp},
}
\end{verbatim}

Where the book says \texttt{\textbackslash{}bibliography\{BOOK/references\}}, the works it cites are listed from that file,
each set as BibTeX's plain styles set it, under References. An entry says where the work is on the shelf
(\emph{file}); one entered from memory rather than read off the work's own pages says \emph{checked = \{no\}}, and is
marked with a dagger until it is. A work cited with no entry is said in red.

\section{
## A page that says how it is made
}

A page may begin with its recipe: its first line one of wildbang's own generators and what it is given, its second
the key of everything the recipe reads, as it was when the page was written.

\begin{verbatim}
% recipe: --gate-summary-to-bangex-md GATE --against BASELINE
% inputs: 59a26e9ded0c907c
\end{verbatim}

Opened in the reader, the key is taken again. The same, the page is read as written; else from a memo kept under the
new key, or written afresh and kept. The file is never written over, and only a generator a page may name is run,
never anything else. The title says which: read as written, from its memo, or written afresh. So GATE.bangex.md,
opened, always says the gate's last census against the baseline, the commit beneath and the edits since, as they are.

\section{
## A page whose bangscript runs
}

Bangscript between \texttt{\textbackslash{}begin\{bang\}} and \texttt{\textbackslash{}end\{bang\}} is said as the page is read, as a REPL says its
lines: each form as it is written, and under it what it came to, or, in red, why it could not be said. This page
builds a square from nothing:

\begin{bang}
(set square (lambda (x) (* x x)))
(square 12)
(set sum-of-squares (lambda (a b) (+ (square a) (square b))))
\end{bang}

A page's blocks are said in one scope, from its first to its last, so a later block says after the ones before:

\begin{bang}
(sum-of-squares 3 4)
(sqrt (sum-of-squares 3 4))
\end{bang}

A page starts from nothing but what the language knows. A remark line \texttt{\% bang: use std} brings in what a
library says (one of BAG, or one the book provides), for the blocks after it; \texttt{\% bang: fresh} starts again from nothing. A name is said once,
so a page that built square itself starts afresh before it uses std, which says square too:

% bang: fresh
% bang: use std

\begin{bang}
(map square (list 1 2 3))
(clamp 7 0 5)
\end{bang}

What a block came to is shown and never written into the file: the page is held to the language as it is when read.
An included page is said in a scope of its own, so a chapter says, at its top, what it stands on.

A block may provide a library: \texttt{\textbackslash{}begin\{bang\}[provides std]}. Its forms are said on the page as
any block's are, and they are that library's text too: a library the book provides is its blocks that provide it,
chapter by chapter, in the book's order, and every program that uses it uses what the book says. Chapter~\ref{arrows} provides
std so, chapter~\ref{spaces} hamiltonians, chapter~\ref{mazes} algebras. A library is said in the book only where its definitions are the
lesson, line by line; the rest, plumbing between the engine and the walk, stay in BAG, and the book says their ideas.

\section{
## A page evaluated, as text
}

The reader sets a page in a window. For a reader with no window (an agent, a terminal, a friend with a text
editor) the same page can be written out evaluated:

\begin{verbatim}
wildbang --evaluate BOOK.bangex.md
\end{verbatim}

That writes EVALUATED-BOOK.bangex.md beside the book: its includes said in place; every number written where it is
given, and every reference and citation as its number; each form of its bangscript with what it came to under it,
after \texttt{=>}; each figure drawn a character a patch of dots; each note under its section, after its number;
and the contents by \emph{line}, each heading with the line of that file it stands on. It says back what the reader
would have set in red: a formula that cannot be laid out, a form refused, a reference with no label. The book means
two forms to be refused, and those are all it should say.

It is a copy to read, and says so on its first line. Nothing reads it back; it is not kept in git; the pages it
was made from are the source.

\section{
## Pictures in ink
}

A form that comes to a picture is drawn, under it, in ink: black on the paper, or nothing. The builders are a library
of their own, BAG/binding.bang, the tools that bind the book. A field is a function of a point of the plane, $(x, y)$,
to a brightness, seen straight on over an area: the grid is the plane, each pixel looks at its own point, and nothing
fans out as a camera's rays do. So a picture is a schematic. It is lowered once, with everything the page said before
it, and run over the grid on the 5800; the darkest quarter of its pixels is inked. A set is a field of two values,
dark inside, and is inked exactly where it is. A picture is as wide as the abstract and three quarters as high,
unless it is sized, in ems as LaTeX sizes a figure. It is drawn at the reader's finest resolution, 160 dots an em
(about 1,156 dots an inch, an em being ten of TeX's points), and shrunk to the size it is shown at, which smooths its
edges.

% bang: fresh
% bang: use std binding

\begin{bang}
(set ball (lambda (x y z) (above 4 (+ (square x) (+ (square y) (square z))))))
(ink-set (with-axes (slice-at-z ball 1) 0.04) (over -3 3 -2 2))
\end{bang}

The ball $x^2 + y^2 + z^2 \le 4$, cut by the plane $z = 1$, is the disc of radius $\sqrt 3$. A figure says only its
picture, and numbers it by its chapter:

\begin{figure}
(set saddle (lambda (x y) (- (square x) (square y))))
(ink saddle (over -2 2 -2 2))
\caption{The saddle $x^2 - y^2$, its darkest quarter inked: where $|y|$ is greatest.}
\end{figure}

A command not read is kept as it is written, so nothing said is lost; a formula that cannot be laid out is kept as
written too, in red.
