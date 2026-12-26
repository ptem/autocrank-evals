+++
title = "Pre-annihilator direct sum splitting from weak-star closed bidual complements"
kind = "claim"
+++

## Statement

Let $X$ be a real Banach space with dual $X^*$ and bidual $X^{**}$.
For a subset $S \subseteq X^{**}$, let $S_\perp = \{y \in X^* : \langle \Lambda, y \rangle = 0 \text{ for all } \Lambda \in S\}$ denote its pre-annihilator in $X^*$; for a subset $T \subseteq X^*$, let ${^\perp T} = \{x \in X : \langle y, x \rangle = 0 \text{ for all } y \in T\}$ denote its pre-annihilator in $X$.
Suppose $X^{**} = F \oplus G$, where $F \subseteq X^{**}$ is finite-dimensional and $G \subseteq X^{**}$ is $\sigma(X^{**}, X^*)$-closed. Set $V = {^\perp(F_\perp)}$ and $U = {^\perp(G_\perp)}$. Then $X = V \oplus U$.

## Proof

1. Let $m = \dim F < \infty$, and let $P : X^{**} \to X^{**}$ be the linear projection onto $F$ with kernel $G$.
2. Since $G$ is $\sigma(X^{**}, X^*)$-closed and has codimension $m$ in $X^{**}$, the pre-annihilator $G_\perp \subseteq X^*$ has dimension $m$.
3. Every $\sigma(X^{**}, X^*)$-closed hyperplane in $X^{**}$ is the kernel of evaluation at an element of $X^*$, so $G = \bigcap_{j=1}^m \ker(\hat{y}_j)$ for linearly independent functionals $y_1, \dots, y_m \in X^*$, where $\hat{y}_j(\Lambda) = \langle \Lambda, y_j \rangle$.
4. Because $X^{**} = F \oplus G$, the restrictions $\hat{y}_1|_F, \dots, \hat{y}_m|_F$ form a basis of $F^*$.
5. Choose the dual basis $f_1, \dots, f_m \in F$ satisfying $\langle f_i, y_j \rangle = \delta_{ij}$ for all $1 \le i, j \le m$.
6. For any $\Lambda \in X^{**}$, set $\Lambda_0 = \sum_{j=1}^m \langle \Lambda, y_j \rangle f_j \in F$.
7. Then $\langle \Lambda - \Lambda_0, y_k \rangle = \langle \Lambda, y_k \rangle - \sum_{j=1}^m \langle \Lambda, y_j \rangle \delta_{jk} = 0$ for each $k$, so $\Lambda - \Lambda_0 \in G$.
8. Hence $P(\Lambda) = \sum_{j=1}^m \langle \Lambda, y_j \rangle f_j$ for all $\Lambda \in X^{**}$.
9. Define a bounded linear operator $Q : X^* \to X^*$ by $Q(y) = \sum_{j=1}^m \langle f_j, y \rangle y_j$.
10. For each $k \in \{1, \dots, m\}$, $Q(y_k) = \sum_{j=1}^m \langle f_j, y_k \rangle y_j = y_k$, so $Q^2 = Q$ is a bounded projection on $X^*$.
11. The image of $Q$ is $\operatorname{im}(Q) = \operatorname{span}\{y_1, \dots, y_m\} = G_\perp$.
12. Moreover, $y \in \ker(Q)$ holds if and only if $\langle f_j, y \rangle = 0$ for all $1 \le j \le m$ (by linear independence of $y_1, \dots, y_m$), which holds if and only if $y \in F_\perp$.
13. Consequently, $X^* = \ker(Q) \oplus \operatorname{im}(Q) = F_\perp \oplus G_\perp$ as a topological direct sum in $X^*$.
14. Furthermore, for all $\Lambda \in X^{**}$ and $y \in X^*$, $\langle Q^* \Lambda, y \rangle = \langle \Lambda, Q y \rangle = \sum_{j=1}^m \langle f_j, y \rangle \langle \Lambda, y_j \rangle = \langle P \Lambda, y \rangle$, confirming $P = Q^*$.
15. Now turn to the subspaces $V = {^\perp(F_\perp)}$ and $U = {^\perp(G_\perp)}$ of $X$.
16. Because $X^* = F_\perp \oplus G_\perp$, any $x \in V \cap U$ satisfies $\langle y, x \rangle = 0$ for all $y \in F_\perp + G_\perp = X^*$.
17. By the Hahn-Banach separation theorem, $x = 0$, so $V \cap U = \{0\}$.
18. It remains to show that $X = V + U$.
19. Notice that $\operatorname{im}(Q) = G_\perp$ is finite-dimensional of dimension $m$ and $\ker(Q) = F_\perp$ is a closed subspace of $X^*$.
20. A linear projection onto a finite-dimensional subspace with closed kernel is $\sigma(X^*, X)$-continuous, because its kernel has finite codimension and is closed, so $Q$ is the adjoint $R^*$ of a bounded linear operator $R : X \to X$.
21. Since $(R^2)^* = (R^*)^2 = Q^2 = Q = R^*$ and the adjoint map is injective, $R^2 = R$ is a bounded projection on $X$.
22. Thus $X = \ker(R) \oplus \operatorname{im}(R)$.
23. For any $x \in X$, $x \in \ker(R)$ holds if and only if $\langle y, Rx \rangle = 0$ for all $y \in X^*$, equivalently $\langle Q y, x \rangle = 0$ for all $y \in X^*$, which means $x \in {^\perp(\operatorname{im} Q)} = {^\perp(G_\perp)} = U$.
24. Similarly, $x \in \operatorname{im}(R) = \ker(I - R)$ holds if and only if $\langle (I - Q) y, x \rangle = 0$ for all $y \in X^*$, which means $x \in {^\perp(\ker Q)} = {^\perp(F_\perp)} = V$.
25. Therefore $\ker(R) = U$ and $\operatorname{im}(R) = V$.
26. Combining steps 22-25 yields $X = V \oplus U$.
