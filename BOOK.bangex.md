% The book of wildbang: its title page, its contents, and its chapters, each a page of its own under BOOK/, said
% here in order (\include). Opened, it is read whole (src/read/mod.rs, `whole`); a chapter opened alone is numbered
% as it is here. The window opens it first.

\title{
# Bangeology
}
\subtitle{Banging with Register Machines}
\author{maud \& claude}
\date{a room that teaches}
\maketitle

% bang: use std binding

\begin{figure}
(ink-walk 17 1)
\end{figure}

\begin{abstract}
A thing is said once, in bangscript, and run on two chips: a Ryzen~7 5800X in machine code of our own, and an
RTX~3080 through WGSL, every run held to the reference. The stack is built of \emph{arrows}, and every way of
holding a number (exactly, as an interval, as the 3080 gives it, with its derivative) is a functor out of them.
Its rooms are sentences of atoms, glued by charts into mazes, and light walks them; a room may bend light by a
Hamiltonian said once. Each chapter is told three ways: the history of its mathematics, with the definitions and a
few proofs done slowly; a bangeoneer's log from inside the spaces; and the stack itself, from the ground up, as
SICP says its own. Its bangscript runs as it is read, and the libraries it says are the ones every program uses.

\emph{Alpha preprint, 1 December 2026. The history sections and the log are a first draft.}
\end{abstract}

Press \S{} to go from reading to the REPL, to flying, and back to the index.

\tableofcontents

\include{BOOK/0-dream}
\include{BOOK/1-arrows}
\include{BOOK/2-numbers}
\include{BOOK/3-terms}
\include{BOOK/4-spaces}
\include{BOOK/5-mazes}

\appendix

\include{BOOK/A-5800X}
\include{BOOK/B-3080}
\include{BOOK/C-bangex}
\include{BOOK/D-contributing}

\bibliography{BOOK/references}
