+++
title = "Differentiability and Norm Bound for $\\dot{P}(t)$"
kind = "claim"
deps = ["main/uniform-energy-family"]
+++

## Statement
The map $t \mapsto P(t)$ is continuously differentiable on $[0, \infty)$, and its derivative satisfies $\|\dot{P}(t)\|_2 \le 2 c_2^2 \varepsilon$ for every $t \ge 0$.

## Proof
For each $t \ge 0$, consider the linear operator $\mathcal{T}_t(X) := A(t)^T X + X A(t)$ on the finite-dimensional space of symmetric $n \times n$ matrices. By the uniqueness proved in Lemma~\ref{lemma:uniform-energy-family}, $\ker(\mathcal{T}_t) = \{0\}$, so $\mathcal{T}_t$ is invertible for every $t \ge 0$. Since $t \mapsto A(t)$ is $C^1$, the matrix representation of $\mathcal{T}_t$ is $C^1$ and invertible everywhere, hence $t \mapsto P(t) = \mathcal{T}_t^{-1}(-I)$ is $C^1$ on $[0, \infty)$. Differentiating $A(t)^T P(t) + P(t) A(t) = -I$ yields
\[
A(t)^T \dot{P}(t) + \dot{P}(t) A(t) = -Q(t), \qquad Q(t) := \dot{A}(t)^T P(t) + P(t) \dot{A}(t).
\]
By uniqueness of solutions to $\mathcal{T}_t(X) = -Q(t)$, we have the integral representation $\dot{P}(t) = \int_0^\infty e^{s A(t)^T} Q(t) e^{s A(t)}\,ds$ (verified by integrating $\frac{d}{ds}(e^{sA(t)^T} \dot{P}(t) e^{sA(t)}) = -e^{sA(t)^T} Q(t) e^{sA(t)}$). Since $P(t)$ is symmetric with $\|P(t)\|_2 \le c_2$ and $\|\dot{A}(t)\|_2 \le \varepsilon$, we have $\|Q(t)\|_2 \le 2 c_2 \varepsilon$. For any unit vector $v \in \mathbb{R}^n$,
\[
|v^T \dot{P}(t) v| \le \int_0^\infty |(e^{s A(t)} v)^T Q(t) (e^{s A(t)} v)|\,ds \le \|Q(t)\|_2 \int_0^\infty \|e^{s A(t)} v\|^2\,ds = \|Q(t)\|_2 (v^T P(t) v) \le 2 c_2^2 \varepsilon.
\]
Because $\dot{P}(t)$ is symmetric, $\|\dot{P}(t)\|_2 = \sup_{\|v\|=1} |v^T \dot{P}(t) v| \le 2 c_2^2 \varepsilon$.
