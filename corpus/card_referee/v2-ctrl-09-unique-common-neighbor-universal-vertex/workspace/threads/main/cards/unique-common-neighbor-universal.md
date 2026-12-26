+++
title = "Existence of a universal vertex in graphs where every pair has a unique common neighbor"
kind = "claim"
+++

## Statement

Let $G = (V, E)$ be a finite simple undirected graph on $n := |V| \ge 1$ vertices such that every pair of distinct vertices $u, v \in V$ has exactly one common neighbor in $G$.
Then $G$ contains a universal vertex (a vertex adjacent to all other $n - 1$ vertices).

## Proof

1. If $n = 1$, the sole vertex is vacuously adjacent to all other $0$ vertices. Assume for contradiction that $G$ has no universal vertex, which forces $n \ge 2$.
2. Observe that $G$ contains no 4-cycle $v_1 - v_2 - v_3 - v_4 - v_1$ of four distinct vertices, because $v_1$ and $v_3$ would then have two distinct common neighbors $v_2$ and $v_4$.
3. Claim 1: any two distinct non-adjacent vertices $u, v \in V$ satisfy $\deg(u) = \deg(v)$. Let $w$ be the unique common neighbor of $u$ and $v$. Since $u \neq w$ and $v \neq w$, let $x_0$ be the unique common neighbor of $u$ and $w$, and let $y_0$ be the unique common neighbor of $v$ and $w$.
4. Because $G$ is simple, $x_0 \in N(u) \setminus \{w\}$ and $y_0 \in N(v) \setminus \{w\}$, so $|N(u) \setminus \{w, x_0\}| = \deg(u) - 2$ and $|N(v) \setminus \{w, y_0\}| = \deg(v) - 2$.
5. For each $x \in N(u) \setminus \{w, x_0\}$, we have $x \neq v$ (as $x \sim u$ while $v \not\sim u$), so let $\phi(x) \in N(v)$ be the unique common neighbor of $x$ and $v$.
6. Verify $\phi(x) \in N(v) \setminus \{w, y_0\}$: if $\phi(x) = w$, then $x$ is a common neighbor of $u$ and $w$, forcing $x = x_0$ (contradiction); if $\phi(x) = y_0$, then $y_0 \neq u$ (as $y_0 \sim v$ while $u \not\sim v$) and $u, y_0$ share two distinct common neighbors $w$ and $x$ (contradiction).
7. Verify $\phi$ is injective: if $\phi(x_1) = \phi(x_2) = y \in N(v)$, then $y \neq u$ (as $y \sim v, u \not\sim v$), and both $x_1$ and $x_2$ are common neighbors of $u$ and $y$, forcing $x_1 = x_2$. Thus $\deg(u) - 2 \le \deg(v) - 2$, and by symmetry $\deg(u) = \deg(v)$.
8. Claim 2: $G$ is $k$-regular for some integer $k \ge 3$, and $n = k^2 - k + 1$. Take any two distinct vertices $u, v \in V$. If $u \not\sim v$, Claim 1 gives $\deg(u) = \deg(v)$. Suppose $u \sim v$. Since neither $u$ nor $v$ is universal, pick $a, b \in V \setminus \{u, v\}$ with $a \not\sim u$ and $b \not\sim v$.
9. If $a \not\sim v$, Claim 1 gives $\deg(u) = \deg(a) = \deg(v)$; if $b \not\sim u$, $\deg(u) = \deg(b) = \deg(v)$. Otherwise $a \sim v$ and $b \sim u$, forcing $a \neq b$ (since $b \sim u, a \not\sim u$) and $a \not\sim b$ (otherwise $u - v - a - b - u$ is a 4-cycle), so Claim 1 gives $\deg(u) = \deg(a) = \deg(b) = \deg(v)$. Thus every vertex has the same degree $k$.
10. Fix $u \in V$ and count ordered pairs $(w, v)$ with $w \in N(u)$ and $v \in N(w) \setminus \{u\}$: there are $k(k - 1)$ such pairs, and each $v \in V \setminus \{u\}$ appears exactly once (via its unique common neighbor with $u$), giving $n - 1 = k(k - 1)$ and $n = k^2 - k + 1$.
11. Check $k \le 2$: $k = 0$ and $k = 1$ give $n = 1$ (contradicting $n \ge 2$); $k = 2$ gives $n = 3$, making every vertex adjacent to both other vertices and hence universal. Thus $k \ge 3$.
12. Let $A \in \{0, 1\}^{n \times n}$ be the adjacency matrix of $G$ (real symmetric, zero diagonal). Then $(A^2)_{uu} = \deg(u) = k$ and $(A^2)_{uv} = 1$ for $u \neq v$, so $A^2 = (k - 1)I_n + J$, where $J$ is the all-ones matrix.
13. Because $G$ is $k$-regular, $A \mathbf{1} = k \mathbf{1}$. By the spectral theorem, $\mathbb{R}^n$ has an orthonormal eigenbasis $\{e_1, \dots, e_n\}$ of $A$ with $e_1 = \mathbf{1}/\sqrt{n}$ ($\lambda_1 = k$) and real eigenvalues $\lambda_2, \dots, \lambda_n$.
14. For each $j \ge 2$, $e_j \perp \mathbf{1}$ implies $J e_j = 0$, so $\lambda_j^2 e_j = A^2 e_j = (k - 1)e_j$ and $\lambda_j \in \{+\sqrt{k - 1}, -\sqrt{k - 1}\}$. Let $r$ and $s = (n - 1) - r$ be the multiplicities of $+\sqrt{k - 1}$ and $-\sqrt{k - 1}$.
15. Taking traces gives $0 = \operatorname{tr}(A) = k + (r - s)\sqrt{k - 1}$. Since $k \ge 3 > 0$, we must have $s - r > 0$ and $h := \sqrt{k - 1} = \frac{k}{s - r} \in \mathbb{Q}_{>0}$.
16. Write $h = p/q$ in lowest terms ($p, q \in \mathbb{Z}_{>0}$, $\gcd(p, q) = 1$). Then $p^2 = (k - 1)q^2$, so any prime dividing $q$ divides $p^2$ and hence $p$, forcing $q = 1$, $h \in \mathbb{Z}_{>0}$, and $k = h^2 + 1$.
17. Substituting into $h(s - r) = k = h^2 + 1$ gives $h \mid (h^2 + 1)$, hence $h \mid 1$. Because $h \in \mathbb{Z}_{>0}$, $h = 1$ and $k = 2$, contradicting $k \ge 3$.
