+++
title = "Subnormality of the join of two subnormal subgroups in arbitrary groups"
kind = "claim"

[[checks]]
id = "check-subnormal-joins"
kind = "falsification"
path = "checks/check-subnormal-joins.py"
+++

## Statement

Let $G$ be an arbitrary group (not assumed finite), and let $H, K \le G$ be two subnormal subgroups of $G$ (meaning there exist finite chains $H = H_r \trianglelefteq \dots \trianglelefteq H_1 \trianglelefteq H_0 = G$ and $K = K_s \trianglelefteq \dots \trianglelefteq K_1 \trianglelefteq K_0 = G$). Then the join $J := \langle H, K \rangle$ is always a subnormal subgroup of $G$.

## Proof

1. Proceed by induction on the sum $r + s$ of the subnormal defects of $H$ and $K$ in $G$. When $r = 0$ or $s = 0$, $J = G$ is trivially subnormal. When $r = 1$ (so $H \trianglelefteq G$), $J = H K$, and intersecting or multiplying the subnormal series of $K$ by $H$ gives $H K = H K_s \trianglelefteq \dots \trianglelefteq H K_0 = G$, so $J$ is subnormal in $G$.
2. Assume $r, s \ge 2$ and that the result holds for smaller defect sums (and hence for finite joins of subnormal subgroups of smaller defects). Let $H_1 := H^G \trianglelefteq G$ be the normal closure of $H$ in $G$; since $H$ has defect $r$ in $G$, $H$ has defect $r - 1$ in $H_1$.
3. Consider the normal closure $N := H^K = \langle k H k^{-1} : k \in K \rangle$ of $H$ under conjugation by $K$. For every $k \in K$, since $H_1 \trianglelefteq G$, we have $k H k^{-1} \le k H_1 k^{-1} = H_1$, and each conjugate $k H k^{-1}$ is subnormal in $H_1$ of defect $r - 1$.
4. Because every conjugate $k H k^{-1}$ is subnormal in $H_1$ of defect $r - 1 < r$, applying the induction hypothesis repeatedly to the family $\{k H k^{-1} : k \in K\}$ shows that the join $N = \langle k H k^{-1} : k \in K \rangle$ is subnormal in $H_1$, hence subnormal in $G$.
5. Since $K$ normalizes $N$, we have $J = \langle H, K \rangle = N K$. Moreover, $K$ is subnormal in $\langle N, K \rangle = J$ and $N \trianglelefteq J$, while $N$ is subnormal in $H_1$ and $H_1 \trianglelefteq G$; combining the subnormal series $N \trianglelefteq\trianglelefteq H_1$ with $K \trianglelefteq\trianglelefteq G$ shows $J = N K$ is subnormal in $H_1 K$, which is subnormal in $G$ by Step 1 since $H_1 \trianglelefteq G$.
