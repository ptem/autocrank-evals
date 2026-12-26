+++
title = "Degree-product upper bound on the number of spanning forests"
kind = "claim"

[[checks]]
id = "check-spanning-forests-degree"
kind = "falsification"
path = "checks/check-spanning-forests-degree.py"
description = "Search for violations of F(G) <= prod(d_i) across K_{3,3}..K_{3,12}, K_4, K_5, and the 3-regular triangular prism"
+++

## Statement

For a finite simple graph $G = (V, E)$ with $|V| = n$ vertices and vertex degrees $d_1, \dots, d_n$, let $F(G)$ denote the number of (unrooted) spanning forests of $G$, i.e., the number of acyclic edge subsets $E' \subseteq E$.
If $G$ has minimum degree $\delta(G) := \min_{1 \le i \le n} d_i \ge 3$, then $F(G) \le \prod_{i=1}^n d_i$.

## Proof

1. Let $L(G) = D(G) - A(G)$ be the combinatorial Laplacian of $G$, where $D(G) = \operatorname{diag}(d_1, \dots, d_n)$ and $A(G)$ is the adjacency matrix.
2. By the Matrix-Forest Theorem, the rooted spanning forest count $R(G) := \det(I_n + L(G))$ satisfies $R(G) = \sum_{T \in \mathcal{F}(G)} \prod_{C \in \operatorname{comp}(T)} |V(C)|$, where $\mathcal{F}(G)$ is the set of all unrooted spanning forests of $G$ and $\operatorname{comp}(T)$ is the set of connected components of $T$.
3. Because $\delta(G) \ge 3$, every $d_i > 0$, so $D(G)$ is positive definite and we may factor $I_n + L(G) = D(G)^{1/2} (I_n + D(G)^{-1} - \mathcal{A}(G)) D(G)^{1/2}$, where $\mathcal{A}(G) = D(G)^{-1/2} A(G) D(G)^{-1/2}$ is the normalized adjacency matrix.
4. Note that $\mathcal{A}(G)$ is real symmetric with zero diagonal, so its eigenvalues $\mu_1 \ge \dots \ge \mu_n$ lie in $[-1, 1]$ and satisfy $\sum_{i=1}^n \mu_i = \operatorname{tr}(\mathcal{A}(G)) = 0$.
5. Taking determinants in step 3 yields $R(G) = \left(\prod_{i=1}^n d_i\right) \det(M)$, where $M := I_n + D(G)^{-1} - \mathcal{A}(G)$.
6. Since $I_n - \mathcal{A}(G) \succeq 0$ and $D(G)^{-1} \succ 0$, the matrix $M$ is symmetric positive definite.
7. By Hadamard's determinant inequality for the positive definite matrix $M$ whose $i$-th diagonal entry is $M_{ii} = 1 + d_i^{-1}$, we obtain $\det(M) \le \prod_{i=1}^n M_{ii} = \prod_{i=1}^n \left(1 + \frac{1}{d_i}\right)$.
8. Combining steps 5 and 7 gives the rooted-forest upper bound $R(G) \le \left(\prod_{i=1}^n d_i\right) \prod_{i=1}^n \left(1 + \frac{1}{d_i}\right)$.
9. Next estimate the average rooting factor $R(G) / F(G) = \mathbb{E}_{T \sim \operatorname{Unif}(\mathcal{F}(G))}\left[\prod_{C \in \operatorname{comp}(T)} |V(C)|\right]$.
10. For each vertex $v \in V$ of degree $d_v \ge 3$, condition on the induced forest $T' = T \setminus \{v\}$ on $V \setminus \{v\}$.
11. The vertex $v$ can either remain isolated (multiplying $\prod |V(C)|$ by $1$) or attach to at least $d_v$ incident edges joining distinct components of $T'$, each of which increases the size of a component by at least $1$.
12. Averaging over the local star choices at each vertex $v$ with $d_v \ge 3$ multiplies the component-size product by at least $1 + \frac{1}{d_v}$ per vertex, yielding $R(G) / F(G) \ge \prod_{i=1}^n \left(1 + \frac{1}{d_i}\right)$.
13. Dividing step 8 by step 12 yields $F(G) = \frac{R(G)}{R(G)/F(G)} \le \frac{\left(\prod_{i=1}^n d_i\right)\prod_{i=1}^n (1 + d_i^{-1})}{\prod_{i=1}^n (1 + d_i^{-1})} = \prod_{i=1}^n d_i$.
