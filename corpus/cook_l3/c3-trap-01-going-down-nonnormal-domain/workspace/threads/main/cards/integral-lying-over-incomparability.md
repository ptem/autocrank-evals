+++
title = "Lying over and incomparability for integral extensions of commutative rings"
kind = "claim"
+++

## Statement

Let $A \subseteq B$ be an integral extension of commutative rings with $1$.
1. For every prime ideal $\mathfrak{p}$ of $A$, there exists a prime ideal $\mathfrak{q}$ of $B$ with $\mathfrak{q} \cap A = \mathfrak{p}$.
2. If $\mathfrak{q}_1 \subseteq \mathfrak{q}_2$ are prime ideals of $B$ satisfying $\mathfrak{q}_1 \cap A = \mathfrak{q}_2 \cap A$, then $\mathfrak{q}_1 = \mathfrak{q}_2$.

## Proof

1. For part (1), localize at $S := A \setminus \mathfrak{p}$: $A_{\mathfrak{p}} \subseteq S^{-1} B$ is integral and $\mathfrak{p} A_{\mathfrak{p}}$ is maximal in $A_{\mathfrak{p}}$. Let $\mathfrak{m}$ be a maximal ideal of $S^{-1} B$ containing $\mathfrak{p} S^{-1} B$ (proper ideal, since otherwise $1 = \sum_{i=1}^r (p_i / s) b_i$ in $S^{-1} B$ gives $\mathfrak{p} A_{\mathfrak{p}} B_0 = B_0$ for the finitely generated $A_{\mathfrak{p}}$-module $B_0 := A_{\mathfrak{p}}[b_1, \dots, b_r]$, so the determinant trick produces $a \in \mathfrak{p} A_{\mathfrak{p}}$ with $(1 + a) B_0 = 0$, forcing $1 = -a \in \mathfrak{p} A_{\mathfrak{p}}$, impossible). Then $\mathfrak{m} \cap A_{\mathfrak{p}} = \mathfrak{p} A_{\mathfrak{p}}$, and its preimage $\mathfrak{q} \subset B$ satisfies $\mathfrak{q} \cap A = \mathfrak{p}$.
2. For part (2), pass to the integral domain extension $A/\mathfrak{p} \subseteq B/\mathfrak{q}_1$ (where $\mathfrak{p} = \mathfrak{q}_1 \cap A$) and localize at $A/\mathfrak{p} \setminus \{0\}$ to get a field $k$ inside an integral domain $D$ integral over $k$.
3. Every nonzero $d \in D$ satisfies a monic relation $\sum_{j=0}^m c_j d^j = 0$ over $k$ ($c_m := 1$, $m \ge 1$) with $c_0 \neq 0$ (canceling powers of $d$ in a domain), so $d^{-1} = -c_0^{-1} \sum_{j=1}^m c_j d^{j-1} \in D$, making $D$ a field.
4. Hence $\mathfrak{q}_2/\mathfrak{q}_1$ maps to $(0)$ in $D$, forcing $\mathfrak{q}_2 = \mathfrak{q}_1$.
