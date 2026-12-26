+++
title = "Grid nonvanishing of multivariate polynomials with a nonzero top-degree monomial"
kind = "claim"

[[checks]]
id = "check-poly-grid-nonvanishing"
kind = "sanity"
path = "checks/check-poly-grid-nonvanishing.py"
description = "Verify sequential Psi_i remainder invariants (I1)-(I4) over GF(5), GF(7), GF(11), and QQ on non-symmetric 4-variable polynomials with t_i = 0 and competing max-degree monomials, plus sharpness when |S_i| = t_i"
+++

## Statement

Let $\mathbb{F}$ be an arbitrary field, $n \ge 1$ an integer, and $f \in \mathbb{F}[x_1, \dots, x_n]$ a polynomial of total degree $D = \sum_{i=1}^n t_i$, where $t_1, \dots, t_n \ge 0$ are nonnegative integers, such that the coefficient of $\prod_{i=1}^n x_i^{t_i}$ in $f$ is nonzero.
Let $S_1, \dots, S_n \subseteq \mathbb{F}$ be finite subsets satisfying $|S_i| > t_i$ for every $i \in \{1, \dots, n\}$.
Then there exists $(s_1, \dots, s_n) \in S_1 \times \dots \times S_n$ such that $f(s_1, \dots, s_n) \neq 0$.

## Proof

1. For each $i \in \{1, \dots, n\}$, since $|S_i| \ge t_i + 1$, choose a subset $S'_i \subseteq S_i$ of cardinality $|S'_i| = t_i + 1$, and define the monic univariate polynomial $g_i(x_i) := \prod_{s \in S'_i} (x_i - s) \in \mathbb{F}[x_i]$ of degree $t_i + 1$.
2. For each $i$ and each integer $m \ge 0$, let $\rho_i(x_i^m) \in \mathbb{F}[x_i]$ be the unique remainder of $x_i^m$ upon Euclidean division by $g_i(x_i)$ in $\mathbb{F}[x_i]$ (taking $\deg(0) := -\infty$). Then $\deg(\rho_i(x_i^m)) \le t_i$, $\rho_i(x_i^m) = x_i^m$ whenever $0 \le m \le t_i$, and $x_i^m - \rho_i(x_i^m) \in g_i(x_i)\mathbb{F}[x_i]$.
3. Set $R_i := \mathbb{F}[x_j : j \neq i]$ (with $R_1 := \mathbb{F}$ when $n = 1$), so $\mathbb{F}[x_1, \dots, x_n] = R_i[x_i]$. Define the $R_i$-linear map $\Psi_i : R_i[x_i] \to R_i[x_i]$ by $\Psi_i(M \cdot x_i^m) := M \cdot \rho_i(x_i^m)$ ($M \in R_i$, $m \ge 0$), and recursively set $r_0 := f$ and $r_i := \Psi_i(r_{i-1})$ for $i = 1, \dots, n$.
4. Prove by induction on $i \in \{0, 1, \dots, n\}$ four invariants: (I1) $r_i(s) = f(s)$ for all $s \in S'_1 \times \dots \times S'_n$; (I2) $\deg_{x_j}(r_i) \le t_j$ for all $1 \le j \le i$; (I3) total degree $\deg(r_i) \le D$; and (I4) the coefficient of $x_1^{t_1} \cdots x_n^{t_n}$ in $r_i$ equals its coefficient in $f$.
5. Base $i = 0$: $r_0 = f$ satisfies (I1), (I3), (I4) by hypothesis and (I2) vacuously.
6. Inductive step ($i - 1 \to i$, $1 \le i \le n$): by $R_i$-linearity and step 2, $r_{i-1} - r_i \in g_i(x_i) R_i[x_i]$. Since $g_i(s_i) = 0$ on $S'_1 \times \dots \times S'_n$, we get $r_i(s) = r_{i-1}(s) = f(s)$, proving (I1).
7. Expand $r_{i-1} = \sum_\alpha c_\alpha x_1^{\alpha_1} \cdots x_n^{\alpha_n}$ with $|\alpha| := \sum_{k=1}^n \alpha_k \le D$ and $\alpha_j \le t_j$ for all $1 \le j < i$. Applying $\Psi_i$ maps each term $c_\alpha (\prod_{k \neq i} x_k^{\alpha_k}) x_i^{\alpha_i}$ to $c_\alpha (\prod_{k \neq i} x_k^{\alpha_k}) \rho_i(x_i^{\alpha_i})$.
8. Every $x_j$-exponent ($j < i$) is unchanged (hence $\le t_j$) and $\deg(\rho_i(x_i^{\alpha_i})) \le t_i$, proving (I2).
9. If $\alpha_i \le t_i$, then $\rho_i(x_i^{\alpha_i}) = x_i^{\alpha_i}$ leaves the monomial unchanged (total degree $|\alpha| \le D$). If $\alpha_i \ge t_i + 1$, every monomial in $(\prod_{k \neq i} x_k^{\alpha_k}) \rho_i(x_i^{\alpha_i})$ has total degree at most $(\sum_{k \neq i} \alpha_k) + t_i < |\alpha| \le D$, strictly below $D$.
10. Hence $\deg(r_i) \le D$ (proving (I3)), and no term with $\alpha_i \ge t_i + 1$ affects any monomial of total degree $D$. Because $x_1^{t_1} \cdots x_n^{t_n}$ has total degree $D$ and $x_i$-exponent $t_i$, its coefficient in $r_i$ equals its coefficient in $r_{i-1}$ and hence in $f$ (proving (I4)).
11. Next prove by induction on $m \ge 1$ that if $h \in \mathbb{F}[x_1, \dots, x_m]$ has $\deg_{x_j}(h) < |S'_j|$ for all $1 \le j \le m$ and vanishes on $S'_1 \times \dots \times S'_m$, then $h = 0$.
12. Base $m = 1$: a nonzero univariate polynomial over $\mathbb{F}$ of degree $< |S'_1|$ has at most $\deg(h) < |S'_1|$ roots in $\mathbb{F}$, forcing $h = 0$.
13. Step $m - 1 \to m$ ($m \ge 2$): write $h = \sum_{k=0}^{t_m} h_k(x_1, \dots, x_{m-1}) x_m^k$ with $\deg_{x_j}(h_k) < |S'_j|$ for $j < m$. For every fixed $(s_1, \dots, s_{m-1}) \in S'_1 \times \dots \times S'_{m-1}$, $x_m \mapsto h(s_1, \dots, s_{m-1}, x_m)$ has degree $\le t_m < |S'_m|$ and vanishes on $S'_m$, so by the base case $h_k(s_1, \dots, s_{m-1}) = 0$ for all $k$. By the induction hypothesis each $h_k = 0$, hence $h = 0$.
14. By (I4), $r_n \neq 0$, and by (I2), $\deg_{x_i}(r_n) \le t_i < |S'_i|$ for all $i$. By step 11 there exists $s \in S'_1 \times \dots \times S'_n \subseteq S_1 \times \dots \times S_n$ with $r_n(s) \neq 0$, and by (I1), $f(s) = r_n(s) \neq 0$.
