namespace FlowchartRecorder

module internal TexConstants =
    let POSTFIX = """\end{tikzpicture}
\end{center}
\end{document} 
"""
    let PREFIX = """\documentclass[]{extarticle}
\usepackage[a0paper,margin=1mm]{geometry}
\usepackage[T2A]{fontenc}
\usepackage[russian]{babel}
\usepackage[]{tabularx}
\usepackage{makecell}
\usepackage{tikz}
\usetikzlibrary{shapes.geometric, shapes.misc, arrows.meta, decorations.markings,positioning}

\newcommand{\basicthin}{0.4mm}
\newcommand{\mc}[1]{\makecell{#1}}

\newlength{\sizea}
\newlength{\halfa}
\newlength{\quarta}
\newlength{\eigha}
\setlength{\sizea}{20mm}


\newcommand{\atob}{2} % MANUAL UPDATE

\setlength{\halfa}{0.5\sizea}
\setlength{\quarta}{0.25\sizea}
\setlength{\eigha}{0.125\sizea}

\newlength{\sizeb}
\newlength{\halfb}
\newlength{\quartb}
\setlength{\sizeb}{1.5\sizea}
\setlength{\halfb}{0.5\sizeb}
\setlength{\quartb}{0.25\sizeb}
\newlength{\aroft}
\setlength{\aroft}{2mm}

\newlength{\iowidth}
\setlength{\iowidth}{\sizeb}
\addtolength{\iowidth}{-0.25\sizea}

\newlength{\nodedistance}
\addtolength{\nodedistance}{1.5\sizea}
\newlength{\wnodedistance}
\setlength{\wnodedistance}{1.6\nodedistance}
% \add

\tikzstyle{arrow} = [arrows = {-Triangle[angle=30:6pt 3]}, %Circle[length=6pt]},
line width=\basicthin]
\tikzstyle{line} = [arrows = {-},
line width=\basicthin]
\tikzstyle{dothead} = [arrows = {-Triangle[angle=30:6pt 3]Circle[length=6pt,sep=-3pt]},
line width=\basicthin]

% ГОСТ w=b, h=.5a, r=.25a
\tikzstyle{term} = [rectangle, rounded corners=\quarta,
minimum height=\halfa, text width=\sizeb,
text centered, draw=black] 

% ГОСТ w=(b-.25a) h=a tan(a)=4
\tikzstyle{io} = [trapezium,
trapezium left angle=76, trapezium right angle=104,
text height=\halfa, text depth=\halfa, text width=\iowidth,
text centered, draw=black]

\tikzstyle{loopend} = [chamfered rectangle, 
chamfered rectangle corners={south east, south west},
chamfered rectangle angle=60, chamfered rectangle sep=10pt,
minimum height=\sizea, text width=\sizeb,
text centered, draw=black]

\tikzstyle{loopbeg} = [chamfered rectangle, 
chamfered rectangle corners={north east, north west},
chamfered rectangle angle=60, chamfered rectangle sep=10pt,
minimum height=\sizea, text width=\sizeb,
text centered, draw=black]

\tikzstyle{instr} = [rectangle, minimum width=35mm,
text width=36mm, minimum height=24mm,
text centered,draw=black]

\tikzstyle{decision} = [diamond,
aspect=\atob, text width=\sizeb,
text centered, draw=black]


\begin{document}
\pagestyle{empty}

\begin{center}
    % \section*{\fontsize{30}{30}\selectfont  Блок-схема}
    \vspace*{1cm}
\begin{tikzpicture}[node distance={\nodedistance and \wnodedistance}, line width=\basicthin,on grid]
    """