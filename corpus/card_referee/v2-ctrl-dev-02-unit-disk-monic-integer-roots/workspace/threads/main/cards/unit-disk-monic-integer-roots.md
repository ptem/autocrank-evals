+++
title = "Roots of monic integer polynomials lying inside the closed unit disk are roots of unity"
kind = "claim"

[[checks]]
id = "check-unit-disk-roots"
kind = "sanity"
path = "checks/check-unit-disk-roots.py"
description = "Verify companion-matrix characteristic polynomial powers, binomial coefficient bounds, pigeonhole repetition, and sharpness against non-cyclotomic polynomials (x^3-x-1 and Lehmer's degree-10 polynomial)"
+++

## Statement

Let $d \ge 1$ be an integer and let $f(X) = X^d + c_{d-1} X^{d-1} + \dots + c_1 X + c_0 \in \mathbb{Z}[X]$ be a monic polynomial with $c_0 \neq 0$ whose complex roots $\alpha_1, \dots, \alpha_d \in \mathbb{C}$ (counted with algebraic multiplicity) all satisfy $|\alpha_j| \le 1$.
Then there exists an integer $N \ge 1$ such that $\alpha_j^N = 1$ for every $j \in \{1, \dots, d\}$.

## Proof

1. Construct the $d \times d$ integer companion matrix $C \in M_d(\mathbb{Z})$ with entries $C_{i+1, i} = 1$ for $1 \le i \le d - 1$, $C_{r, d} = -c_{r-1}$ for $1 \le r \le d$, and $0$ elsewhere (when $d = 1$, $C = (-c_0)$).
2. Verify $\det(X I_d - C) = f(X)$. For $d = 1$, $\det(X I_1 - C) = X + c_0 = f(X)$. For $d \ge 2$, expand $\det(X I_d - C)$ along column $d$: for $1 \le r \le d - 1$, the $(r, d)$-entry is $c_{r-1}$ with cofactor sign $(-1)^{r+d}$, and deleting row $r$ and column $d$ leaves a block-diagonal matrix with an $(r-1) \times (r-1)$ lower-triangular top-left block having $X$ on its diagonal (determinant $X^{r-1}$) and a $(d-r) \times (d-r)$ upper-triangular bottom-right block having $-1$ on its diagonal (determinant $(-1)^{d-r}$); since $(-1)^{r+d}(-1)^{d-r} = (-1)^{2d} = 1$, row $r$ contributes $c_{r-1} X^{r-1}$.
3. Row $d$ has entry $X + c_{d-1}$ with sign $(-1)^{2d} = 1$ and minor $X^{d-1}$, contributing $X^d + c_{d-1} X^{d-1}$. Summing yields $\det(X I_d - C) = f(X)$.
4. Because $\mathbb{C}$ is algebraically closed, $C$ is similar over $\mathbb{C}$ to an upper-triangular matrix $T = P C P^{-1}$ whose diagonal entries are the roots $\alpha_1, \dots, \alpha_d$ of $\det(X I_d - C) = f(X)$ with their algebraic multiplicities.
5. For every integer $k \ge 1$, $C^k \in M_d(\mathbb{Z})$ is similar to $T^k$, which is upper-triangular with diagonal entries $\alpha_1^k, \dots, \alpha_d^k$.
6. Define $f_k(X) := \det(X I_d - C^k) = \det(X I_d - T^k) = \prod_{j=1}^d (X - \alpha_j^k)$. Because $C^k$ has integer entries, expanding $\det(X I_d - C^k)$ shows $f_k(X) = X^d + \sum_{r=1}^d a_{k, r} X^{d-r} \in \mathbb{Z}[X]$ for every $k \ge 1$.
7. Comparing coefficients of $X^{d-r}$ gives $a_{k, r} = (-1)^r \sum_{1 \le j_1 < \dots < j_r \le d} \alpha_{j_1}^k \cdots \alpha_{j_r}^k$ for each $1 \le r \le d$.
8. Since $|\alpha_j| \le 1$ implies $|\alpha_j|^k \le 1$, the triangle inequality yields $|a_{k, r}| \le \binom{d}{r}$ for all $k \ge 1$ and $1 \le r \le d$.
9. Because each $a_{k, r}$ is an integer in $[-\binom{d}{r}, \binom{d}{r}]$, the set $\{f_k : k \ge 1\}$ has cardinality at most $\prod_{r=1}^d (2\binom{d}{r} + 1) < \infty$.
10. By the pigeonhole principle, there exist integers $1 \le k < m$ such that $f_k(X) = f_m(X)$.
11. By unique factorization in $\mathbb{C}[X]$, $\prod_{j=1}^d (X - \alpha_j^m) = \prod_{j=1}^d (X - \alpha_j^k)$ implies equality of the multisets of roots, so there exists a permutation $\sigma \in S_d$ satisfying $\alpha_j^m = \alpha_{\sigma(j)}^k$ for all $j \in \{1, \dots, d\}$.
12. Prove by induction on $s \ge 1$ that $\alpha_j^{m^s} = \alpha_{\sigma^s(j)}^{k^s}$ for all $j \in \{1, \dots, d\}$. The base $s = 1$ holds by choice of $\sigma$; assuming it for $s$, we obtain $\alpha_j^{m^{s+1}} = (\alpha_j^{m^s})^m = (\alpha_{\sigma^s(j)}^{k^s})^m = (\alpha_{\sigma^s(j)}^m)^{k^s} = (\alpha_{\sigma^{s+1}(j)}^k)^{k^s} = \alpha_{\sigma^{s+1}(j)}^{k^{s+1}}$.
13. Since $S_d$ is finite, $\sigma$ has finite order $r \ge 1$, so $\sigma^r = \mathrm{id}$. Setting $s = r$ yields $\alpha_j^{m^r} = \alpha_j^{k^r}$ for all $1 \le j \le d$.
14. Finally, $(-1)^d \prod_{j=1}^d \alpha_j = f(0) = c_0 \neq 0$, so every $\alpha_j \neq 0$. Dividing by $\alpha_j^{k^r} \neq 0$ gives $\alpha_j^{m^r - k^r} = 1$. Since $1 \le k < m$ and $r \ge 1$, $N := m^r - k^r$ is a positive integer independent of $j$.
