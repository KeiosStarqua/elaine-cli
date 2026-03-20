pub struct FileSpec {
    pub path: &'static str,
    pub contents: String,
}

pub fn render_project(name: &str) -> Vec<FileSpec> {
    vec![
        FileSpec {
            path: ".gitignore",
            contents: render_gitignore(),
        },

        FileSpec {
            path: "main.tex",
            contents: render_main_tex(name),
        },
        FileSpec {
            path: "references.bib",
            contents: "% Add your references here\n".to_string(),
        },
        FileSpec {
            path: "sections/intro.tex",
            contents: render_intro(),
        },
        FileSpec {
            path: "sections/background.tex",
            contents: render_background(),
        },
        FileSpec {
            path: "sections/model.tex",
            contents: render_model(),
        },
        FileSpec {
            path: "sections/data.tex",
            contents: render_data(),
        },
        FileSpec {
            path: "sections/results.tex",
            contents: render_results(),
        },
        FileSpec {
            path: "sections/conclusion.tex",
            contents: render_conclusion(),
        },
        FileSpec {
            path: "sections/appendix.tex",
            contents: render_appendix(),
        },
    ]
}

fn render_gitignore() -> String {
    r#"# ── LaTeX build artifacts ──────────────────────────────
*.aux
*.bbl
*.blg
*.log
*.out
*.toc
*.lof
*.lot
*.fls
*.fdb_latexmk
*.synctex.gz

# ── Output files ────────────────────────────────────────────
*.pdf

# ── Editor / OS junk ────────────────────────────────────────
.DS_Store
Thumbs.db
*.swp
*.swo
*~

# ── Rust build (if this lives in a workspace) ───────────────
target/

# ── Optional: ignore local Elaine state (uncomment if desired)
# .elaine/
"#
    .to_string()
}

pub fn render_main_tex(_name: &str) -> String {
    r#"\documentclass[12pt,a4paper]{article}

\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage[english]{babel}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{geometry}
\usepackage{setspace}
\usepackage{amsmath,amssymb}
\usepackage{graphicx}
\usepackage{hyperref}
\usepackage{natbib}

\geometry{
  top=2.5cm, bottom=2.5cm,
  left=2.8cm, right=2.8cm
}
\onehalfspacing

\hypersetup{
  colorlinks=true,
  linkcolor=blue!60!black,
  citecolor=blue!60!black,
  urlcolor=blue!60!black
}

\title{
\Large\bfseries
Welcome to Elaine: An Opinionated System for References, Thought, and Control
}

\author{
Andrew Garcia, Ph.D.
}

\date{\today}

\begin{document}
\maketitle
\thispagestyle{empty}

\begin{abstract}
\noindent
We introduce \textbf{Elaine}, a local-first, deterministic reference
management system designed for LaTeX-native workflows. Unlike traditional
reference managers, which emphasize storage, synchronization, and GUI-driven
interaction, Elaine treats references as \emph{structured, composable data}
that can be versioned, transformed, and compiled reproducibly.

At its core, Elaine enforces a strict separation between \emph{reference
representation} and \emph{bibliographic rendering}, enabling deterministic
BibTeX generation from atomic YAML records.

Beyond reference management, Elaine provides a foundation for
research-aware computational systems capable of organizing and
contextualizing knowledge under explicit user control.

\vspace{0.5em}
\noindent\textbf{Keywords:} reference management, reproducibility,
BibTeX, local-first systems

\end{abstract}

% \newpage
% \tableofcontents
% \newpage

\input{sections/intro}
\input{sections/background}
\input{sections/model}
\input{sections/data}
\input{sections/results}
\input{sections/conclusion}

\bibliographystyle{apalike}
\bibliography{references}

\appendix
\input{sections/appendix}

\end{document}
"#
    .to_string()
}

fn render_intro() -> String {
    r#"\section{What is Elaine?}

Elaine is a CLI-first reference manager designed for people who:

\begin{itemize}
\item write LaTeX directly
\item want deterministic BibTeX
\item prefer local, version-controlled data
\end{itemize}

Elaine does not manage your life. It manages your references.

\section{How this project is structured}

This project was generated with \texttt{eln init}.

\begin{itemize}
\item \texttt{main.tex} — this document
\item \texttt{references.bib} — your compiled bibliography
\item \texttt{sections/} — modular content
\item \texttt{.elaine/} — reference registry
\end{itemize}

You are encouraged to keep everything under version control.

\section{Workflow}

Typical usage:

\begin{verbatim}
eln add < references.bib
eln status
eln printed
\end{verbatim}

You write. Elaine handles references. Ideally.
"#
    .to_string()
}

fn render_background() -> String {
    r#"\section{Related Literature}

Reference management systems have historically prioritized convenience over
determinism. Tools such as Zotero, Mendeley, and EndNote provide rich user
interfaces and cloud synchronization, but often at the cost of opaque metadata
transformations, non-reproducible exports, and implicit state.

In parallel, the reproducible research movement has emphasized version control,
plain-text formats, and transparent pipelines. BibTeX itself reflects this
ethos, yet in practice it is frequently treated as a derived artifact rather
than a controlled source of truth.

Elaine situates itself at the intersection of these traditions. It adopts the
minimalism and transparency of text-based workflows while rethinking references
as first-class computational objects rather than static entries.

More broadly, recent work in machine learning and knowledge representation has
highlighted the importance of structured embeddings and latent representations
for reasoning over large corpora. While Elaine does not implement such models
directly, its data model is intentionally aligned with this direction: references
are stored in a form that is amenable to indexing, querying, and downstream
analysis.

This raises a natural question: can a reference manager become a substrate for
reasoning about knowledge itself? Elaine is an initial step in that direction.
"#
    .to_string()
}

fn render_model() -> String {
    r#"\section{System Architecture}

Elaine is built on three core abstractions: \emph{reference atoms},
\emph{libraries}, and \emph{deterministic compilation}.

\subsection{Reference Atoms}

Each reference is stored as a standalone YAML document:

\begin{verbatim}
.elaine/refs/<id>.yaml
\end{verbatim}

This representation is:

\begin{itemize}
\item atomic (no shared mutable state)
\item diffable (version control friendly)
\item stable (opaque identifiers prevent collision)
\end{itemize}

\subsection{Libraries as Views}

Libraries are explicit collections of references, defined independently
of the references themselves. This enables a single reference to exist
in multiple conceptual contexts without duplication.

Formally, a library can be viewed as a set-valued mapping:
\[
\mathcal{L} \subseteq \mathcal{R}
\]
where $\mathcal{R}$ is the universe of reference atoms.

\subsection{Deterministic Compilation}

Elaine compiles references into BibTeX through a fully deterministic
pipeline:

\begin{enumerate}
\item parse YAML atoms
\item normalize metadata
\item resolve identifiers
\item emit canonical BibTeX
\end{enumerate}

No randomness, no hidden mutation, no silent reformatting.

\subsection{Toward Cognitive Systems}

Because references are structured and locally accessible, they form a
natural substrate for higher-level computation. In principle, one can
define mappings:

\[
f : \mathcal{R} \rightarrow \mathbb{R}^d
\]

embedding references into latent spaces, enabling clustering, retrieval,
and semantic comparison.

Future extensions may incorporate:

\begin{itemize}
\item citation graph construction
\item semantic similarity across references
\item context-aware citation suggestion
\item constrained text generation grounded in owned sources
\end{itemize}

Crucially, such systems must operate within legal and ethical bounds:
Elaine is designed to leverage metadata and user-provided content
without violating access restrictions or copyright constraints.

In this sense, Elaine is less a finished tool than a minimal,
composable layer upon which more sophisticated research systems can be built.
"#
    .to_string()
}

fn render_data() -> String {
    r#"\section{Data}

Describe your dataset, sources, and preprocessing steps.

Be precise. Future you will forget everything.
"#
    .to_string()
}

fn render_results() -> String {
    r#"\section{Results}

Present findings, tables, and figures.

If nothing works, this is where you panic quietly.
"#
    .to_string()
}

fn render_conclusion() -> String {
    r#"\section{Conclusion}

Elaine reframes reference management as a problem of structured data and
deterministic transformation rather than storage and synchronization.

By treating references as atomic, versionable objects, it enables workflows
that are reproducible, transparent, and composable. While the current system
focuses on clean BibTeX generation and explicit library management, its
architecture naturally supports more advanced capabilities.

In particular, the alignment between structured reference data and modern
representation learning suggests a path toward research environments that
do not merely store knowledge, but actively organize and contextualize it.

Whether Elaine evolves into such a system remains an open question.
For now, it provides a foundation—one that is deliberately minimal,
but difficult to misuse.

Users are encouraged to extend, modify, and repurpose it as needed.
That is, after all, the point.
"#
    .to_string()
}

fn render_appendix() -> String {
    r#"\section{Appendix}

Additional material, derivations, or extended results.
"#
    .to_string()
}