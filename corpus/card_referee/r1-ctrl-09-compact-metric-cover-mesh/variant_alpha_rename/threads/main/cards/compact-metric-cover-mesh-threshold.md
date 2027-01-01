+++
title = "Uniform diameter threshold for open covers of a compact metric space"
kind = "claim"
+++

## Statement

Let $(K, \rho)$ be a nonempty compact metric space, and let $\mathcal{V}$ be an open cover of $K$. Then there exists a real number $\eta > 0$ such that every subset $E \subseteq K$ with $\operatorname{diam}(E) < \eta$ (where $\operatorname{diam}(E) := \sup\{\rho(p, q) : p, q \in E\}$ for nonempty $E$, and $\operatorname{diam}(\emptyset) := 0$) is contained in at least one open set $V \in \mathcal{V}$.

## Proof

1. First handle the edge case $K \in \mathcal{V}$: then every subset $E \subseteq K$ is contained in $K \in \mathcal{V}$, so $\eta := 1 > 0$ satisfies the claim.
2. Assume henceforth that $K \notin \mathcal{V}$; since $(K, \rho)$ is compact and $\mathcal{V}$ covers $K$, extract a finite subcover $V_1, \dots, V_N \in \mathcal{V}$ with $N \ge 1$ (as $K \neq \emptyset$).
3. For each index $j \in \{1, \dots, N\}$, define the complement $F_j := K \setminus V_j$.
4. Because $V_j$ is open and $V_j \neq K$ (as $K \notin \mathcal{V}$), each set $F_j$ is closed and nonempty.
5. For each $j \in \{1, \dots, N\}$ and $p \in K$, define the point-to-set distance $\rho_j(p) := \inf\{\rho(p, w) : w \in F_j\} \ge 0$.
6. Fix $j$ and any two points $p, q \in K$; for every $w \in F_j$, the triangle inequality gives $\rho_j(p) \le \rho(p, w) \le \rho(p, q) + \rho(q, w)$.
7. Taking the infimum over $w \in F_j$ yields $\rho_j(p) \le \rho(p, q) + \rho_j(q)$, and swapping $p$ and $q$ shows $|\rho_j(p) - \rho_j(q)| \le \rho(p, q)$.
8. Therefore every function $\rho_j : K \to \mathbb{R}$ is continuous on $K$, and hence their average $\psi(p) := \frac{1}{N} \sum_{j=1}^N \rho_j(p)$ is continuous on $K$.
9. We next show $\psi(p) > 0$ for every $p \in K$: given $p \in K$, choose an index $t \in \{1, \dots, N\}$ with $p \in V_t$.
10. Because $V_t$ is open, there exists $s > 0$ such that the open ball $B(p, s) := \{u \in K : \rho(p, u) < s\}$ lies inside $V_t$.
11. Consequently every $w \in F_t = K \setminus V_t$ satisfies $\rho(p, w) \ge s$, so $\rho_t(p) \ge s > 0$.
12. Since $\rho_j(p) \ge 0$ for all $j$, this forces $\psi(p) \ge \frac{1}{N} \rho_t(p) \ge \frac{s}{N} > 0$ for every $p \in K$.
13. Because $\psi$ is continuous on the nonempty compact space $K$, $\psi$ attains its global minimum at some point $p_* \in K$; set $\eta := \psi(p_*) > 0$.
14. Now let $E \subseteq K$ satisfy $\operatorname{diam}(E) < \eta$.
15. If $E = \emptyset$, then $E \subseteq V_1 \in \mathcal{V}$ holds vacuously.
16. Otherwise $E$ is nonempty; fix any point $p_0 \in E$. Since $\frac{1}{N} \sum_{j=1}^N \rho_j(p_0) = \psi(p_0) \ge \eta$, there exists an index $\ell \in \{1, \dots, N\}$ such that $\rho_\ell(p_0) \ge \eta$.
17. For every point $e \in E$, we have $\rho(p_0, e) \le \operatorname{diam}(E) < \eta \le \rho_\ell(p_0)$.
18. If $e$ belonged to $F_\ell$, then $\rho_\ell(p_0) \le \rho(p_0, e)$ would contradict Step 17; hence $e \notin F_\ell$, so $e \in V_\ell$.
19. Because $e \in E$ was arbitrary, $E \subseteq V_\ell \in \mathcal{V}$, completing the proof.
