+++
title = "Strict positivity of the dominant eigenvector for nonnegative matrices with nonzero rows and columns"
kind = "claim"

[[checks]]
id = "check-positive-eigenvector"
kind = "falsification"
path = "checks/check-positive-eigenvector.py"
+++

## Statement

Let $A \in \mathbb{R}^{n \times n}_{\ge 0}$ ($n \ge 2$) be a nonnegative matrix with spectral radius $\rho(A) > 0$ such that every row of $A$ and every column of $A$ contains at least one strictly positive entry. Then $\rho(A)$ is an eigenvalue of $A$ possessing a strictly positive eigenvector $v \in \mathbb{R}^n$ ($v_i > 0$ for every $i = 1, \dots, n$).

## Proof

1. For each $\varepsilon > 0$, define the strictly positive matrix $A_\varepsilon := A + \varepsilon J$, where $J$ is the $n \times n$ all-ones matrix. Since all entries of $A_\varepsilon$ are strictly positive, $A_\varepsilon$ admits a unit-norm strictly positive eigenvector $v^{(\varepsilon)} \in \mathbb{R}^n_{> 0}$ satisfying $A_\varepsilon v^{(\varepsilon)} = \rho(A_\varepsilon) v^{(\varepsilon)}$ and $\|v^{(\varepsilon)}\|_2 = 1$.
2. As $\varepsilon \downarrow 0$, the unit sphere in $\mathbb{R}^n$ is compact, so there exists a sequence $\varepsilon_k \downarrow 0$ along which $v^{(\varepsilon_k)} \to v$ for some unit vector $v \in \mathbb{R}^n_{\ge 0}$. By continuity of eigenvalues, $\rho(A_{\varepsilon_k}) \to \rho(A)$, so passing to the limit gives $A v = \rho(A) v$ with $v \ge 0$ and $\|v\|_2 = 1$.
3. We claim $v_i > 0$ for every $i \in \{1, \dots, n\}$. Suppose for contradiction that the zero set $Z := \{i : v_i = 0\}$ is nonempty, and fix $i \in Z$. Then
   $$0 = \rho(A) v_i = (A v)_i = \sum_{j=1}^n A_{ij} v_j.$$
   Since $A_{ij} \ge 0$ and $v_j \ge 0$, every $j$ with $A_{ij} > 0$ must satisfy $v_j = 0$, i.e., $j \in Z$.
4. Because every row and every column of $A$ contains at least one strictly positive entry, propagating the implication $i \in Z \text{ and } A_{ij} > 0 \implies j \in Z$ across all rows forces $Z = \{1, \dots, n\}$, so $v = 0$, contradicting $\|v\|_2 = 1$. Hence $v_i > 0$ for all $i$.
