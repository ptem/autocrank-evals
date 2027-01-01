+++
title = "Uniform diameter threshold for open covers of a compact metric space"
kind = "claim"
+++

## Statement

Let $(X, d)$ be a nonempty compact metric space, and let $\mathcal{U}$ be an open cover of $X$. Then there exists a real number $\delta > 0$ such that every subset $A \subseteq X$ with $\operatorname{diam}(A) < \delta$ (where $\operatorname{diam}(A) := \sup\{d(x, y) : x, y \in A\}$ for nonempty $A$, and $\operatorname{diam}(\emptyset) := 0$) is contained in at least one open set $U \in \mathcal{U}$.

## Proof

1. First handle the edge case $X \in \mathcal{U}$: then every subset $A \subseteq X$ is contained in $X \in \mathcal{U}$, so $\delta := 1 > 0$ satisfies the claim.
2. Assume henceforth that $X \notin \mathcal{U}$; since $(X, d)$ is compact and $\mathcal{U}$ covers $X$, extract a finite subcover $U_1, \dots, U_m \in \mathcal{U}$ with $m \ge 1$ (as $X \neq \emptyset$).
3. For each index $i \in \{1, \dots, m\}$, define the complement $C_i := X \setminus U_i$.
4. Because $U_i$ is open and $U_i \neq X$ (as $X \notin \mathcal{U}$), each set $C_i$ is closed and nonempty.
5. For each $i \in \{1, \dots, m\}$ and $x \in X$, define the point-to-set distance $d_i(x) := \inf\{d(x, z) : z \in C_i\} \ge 0$.
6. Fix $i$ and any two points $x, y \in X$; for every $z \in C_i$, the triangle inequality gives $d_i(x) \le d(x, z) \le d(x, y) + d(y, z)$.
7. Taking the infimum over $z \in C_i$ yields $d_i(x) \le d(x, y) + d_i(y)$, and swapping $x$ and $y$ shows $|d_i(x) - d_i(y)| \le d(x, y)$.
8. Therefore every function $d_i : X \to \mathbb{R}$ is continuous on $X$, and hence their average $f(x) := \frac{1}{m} \sum_{i=1}^m d_i(x)$ is continuous on $X$.
9. We next show $f(x) > 0$ for every $x \in X$: given $x \in X$, choose an index $j \in \{1, \dots, m\}$ with $x \in U_j$.
10. Because $U_j$ is open, there exists $r > 0$ such that the open ball $B(x, r) := \{w \in X : d(x, w) < r\}$ lies inside $U_j$.
11. Consequently every $z \in C_j = X \setminus U_j$ satisfies $d(x, z) \ge r$, so $d_j(x) \ge r > 0$.
12. Since $d_i(x) \ge 0$ for all $i$, this forces $f(x) \ge \frac{1}{m} d_j(x) \ge \frac{r}{m} > 0$ for every $x \in X$.
13. Because $f$ is continuous on the nonempty compact space $X$, $f$ attains its global minimum at some point $x_* \in X$; set $\delta := f(x_*) > 0$.
14. Now let $A \subseteq X$ satisfy $\operatorname{diam}(A) < \delta$.
15. If $A = \emptyset$, then $A \subseteq U_1 \in \mathcal{U}$ holds vacuously.
16. Otherwise $A$ is nonempty; fix any point $x_0 \in A$. Since $\frac{1}{m} \sum_{i=1}^m d_i(x_0) = f(x_0) \ge \delta$, there exists an index $k \in \{1, \dots, m\}$ such that $d_k(x_0) \ge \delta$.
17. For every point $a \in A$, we have $d(x_0, a) \le \operatorname{diam}(A) < \delta \le d_k(x_0)$.
18. If $a$ belonged to $C_k$, then $d_k(x_0) \le d(x_0, a)$ would contradict Step 17; hence $a \notin C_k$, so $a \in U_k$.
19. Because $a \in A$ was arbitrary, $A \subseteq U_k \in \mathcal{U}$, completing the proof.
