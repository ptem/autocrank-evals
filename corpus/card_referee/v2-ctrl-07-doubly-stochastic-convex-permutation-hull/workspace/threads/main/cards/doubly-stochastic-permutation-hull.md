+++
title = "Convex hull and extreme-point characterization of doubly stochastic matrices"
kind = "claim"

[[checks]]
id = "check-alternating-cycle-decomp"
kind = "sanity"
path = "checks/check-alternating-cycle-decomp.py"
description = "Execute the exact alternating-cycle decomposition from steps 4-12 (full convex reconstruction on n=1, dense n=3, and sparse Sinkhorn n=4; step-invariant descent to permutation matrices on dense n=5 and n=8)"
+++

## Statement

Let $n \ge 1$ be an integer, and let $\mathcal{B}_n$ denote the set of $n \times n$ doubly stochastic matrices (real matrices $A = (A_{ij})$ with $A_{ij} \ge 0$ for all $i, j$ and $\sum_{j=1}^n A_{ij} = \sum_{i=1}^n A_{ij} = 1$ for all $i, j$).
Then: (a) every $A \in \mathcal{B}_n$ is a convex combination of $n \times n$ permutation matrices; and (b) the extreme points of the convex set $\mathcal{B}_n$ are precisely the $n \times n$ permutation matrices.

## Proof

1. Note that $\mathcal{B}_n$ is convex (nonnegativity and unit row/column sums are preserved under convex combinations), and every $A \in \mathcal{B}_n$ satisfies $0 \le A_{ij} \le 1$ for all $i, j$ (since $A_{ij} \ge 0$ and $\sum_{k=1}^n A_{ik} = 1$).
2. For $A \in \mathcal{B}_n$, define the fractional-entry count $m(A) := |\{(i, j) \in \{1, \dots, n\}^2 : 0 < A_{ij} < 1\}|$. Observe that $m(A) = 0$ holds iff $A$ is a permutation matrix: if $m(A) = 0$, every entry lies in $\{0, 1\}$ and unit row/column sums force exactly one $1$ in each row and column; conversely every permutation matrix has entries in $\{0, 1\}$.
3. Key claim: if $A \in \mathcal{B}_n$ has $m(A) > 0$, then there exist $B, C \in \mathcal{B}_n$ with $B \neq C$, $m(B) \le m(A) - 1$, $m(C) \le m(A) - 1$, and $\theta \in (0, 1)$ such that $A = \theta B + (1 - \theta) C$.
4. To prove the claim, form the bipartite graph $H = (R \sqcup C_{\mathrm{col}}, E)$ with $R = \{r_1, \dots, r_n\}$, $C_{\mathrm{col}} = \{c_1, \dots, c_n\}$, and $E = \{\{r_i, c_j\} : 0 < A_{ij} < 1\}$. Since $m(A) > 0$, $E \neq \emptyset$.
5. Every vertex of $H$ incident to an edge of $E$ has degree at least $2$ in $H$: if $r_i$ had degree $1$ with unique incident edge $\{r_i, c_j\}$, then $A_{ik} \in \{0, 1\}$ for all $k \neq j$, forcing $1 - A_{ij} = \sum_{k \neq j} A_{ik} \in \mathbb{Z}$, contradicting $1 - A_{ij} \in (0, 1)$. The identical argument holds for every $c_j$.
6. Pick a vertex $v_0$ incident to $E$, and build a walk $v_0, v_1, v_2, \dots$ by choosing $v_1 \in N_H(v_0)$ and $v_{t+1} \in N_H(v_t) \setminus \{v_{t-1}\}$ for $t \ge 1$ (possible since every visited vertex has degree $\ge 2$). Because $|V(H)| = 2n$, let $q \ge 1$ be minimal with $v_q = v_p$ for some $0 \le p < q$. No self-loops or immediate backtracking forces $q - p \ge 3$, minimality makes $C_0 = (v_p, \dots, v_q)$ a simple cycle, and bipartiteness forces even length $q - p = 2L$ ($L \ge 2$).
7. Partition the edges of $C_0$ into two alternating sets $M_+ := \{\{v_{p+2t}, v_{p+2t+1}\} : 0 \le t < L\}$ and $M_- := \{\{v_{p+2t+1}, v_{p+2t+2}\} : 0 \le t < L\}$. Every vertex of $C_0$ meets one edge of $M_+$ and one of $M_-$; vertices outside $C_0$ meet none.
8. Define $D \in \mathbb{R}^{n \times n}$ by $D_{ij} = +1$ if $\{r_i, c_j\} \in M_+$, $D_{ij} = -1$ if $\{r_i, c_j\} \in M_-$, and $0$ otherwise. Then $D \neq 0$ and all row and column sums of $D$ vanish.
9. Set $\alpha := \min\{A_{ij} : \{r_i, c_j\} \in M_-\} > 0$, $\beta := \min\{A_{ij} : \{r_i, c_j\} \in M_+\} > 0$, $B := A + \alpha D$, and $C := A - \beta D$.
10. Verify $B \in \mathcal{B}_n$ and $m(B) \le m(A) - 1$: every row and column sum of $B$ equals $1$. For each $(i, j)$: if $D_{ij} = 0$, $B_{ij} = A_{ij} \ge 0$; if $D_{ij} = +1$, $B_{ij} = A_{ij} + \alpha > 0$; if $D_{ij} = -1$, $B_{ij} = A_{ij} - \alpha \ge 0$. Nonnegativity and unit row sums force $B_{ij} \le 1$, so $B \in \mathcal{B}_n$. Every $(i, j)$ with $A_{ij} \in \{0, 1\}$ has $D_{ij} = 0$ and stays in $\{0, 1\}$, while an entry attaining $\alpha$ becomes $0$, giving $m(B) \le m(A) - 1$. Identically, $C \in \mathcal{B}_n$ and $m(C) \le m(A) - 1$.
11. Since $B - C = (\alpha + \beta) D \neq 0$ gives $B \neq C$, setting $\theta := \frac{\beta}{\alpha + \beta} \in (0, 1)$ yields $\theta B + (1 - \theta) C = A$, proving the key claim.
12. For (a), proceed by strong induction on $m(A) \ge 0$: if $m(A) = 0$, $A$ is a permutation matrix (step 2); if $m(A) > 0$, write $A = \theta B + (1 - \theta) C$ by step 3 with $m(B), m(C) < m(A)$, so $B$ and $C$ (and hence $A$) are convex combinations of permutation matrices.
13. For (b), any non-permutation $A \in \mathcal{B}_n$ has $m(A) > 0$ and is not extreme by step 3. Conversely, if a permutation matrix $P$ equals $t X + (1 - t) Y$ ($X, Y \in \mathcal{B}_n$, $t \in (0, 1)$), then $P_{ij} = 0$ forces $X_{ij} = Y_{ij} = 0$ (as $X_{ij}, Y_{ij} \ge 0$) and $P_{ij} = 1$ forces $X_{ij} = Y_{ij} = 1$ (as $1 - X_{ij}, 1 - Y_{ij} \ge 0$), so $X = Y = P$.
