+++
title = "Existence of a strictly positive stationary mode for positive linear feedback matrices"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer and let $M = (m_{ij}) \in M_n(\mathbb{R})$ be a matrix with strictly positive entries ($m_{ij} > 0$ for all $1 \le i, j \le n$).
Then there exist a scalar $\lambda > 0$ and a vector $v \in \mathbb{R}_{>0}^n$ such that $M v = \lambda v$.

## Proof

Let $\Delta = \{x \in \mathbb{R}_{\ge 0}^n : \sum_{i=1}^n x_i = 1\}$. Since $n \ge 1$, $\Delta$ is nonempty, closed, and bounded in $\mathbb{R}^n$, hence compact.
For every $x \in \Delta$, at least one coordinate $x_j$ is strictly positive, so $(M x)_i = \sum_{k=1}^n m_{ik} x_k \ge m_{ij} x_j > 0$ for every $i = 1, \dots, n$. Thus $K = M(\Delta)$ is a compact subset of $\mathbb{R}_{>0}^n$.
For any nonzero $x \in \mathbb{R}_{\ge 0}^n$, define $r(x) = \min_{i : x_i > 0} \frac{(M x)_i}{x_i} = \max\{\rho \ge 0 : M x \ge \rho x \text{ entrywise}\}$; note $r(c x) = r(x)$ for every $c > 0$.
On $K \subseteq \mathbb{R}_{>0}^n$, every coordinate $y_i$ is positive, so $r(y) = \min_{1 \le i \le n} \frac{(M y)_i}{y_i}$ is continuous on the compact set $K$ and attains a maximum $\lambda = r(v)$ at some $v \in K \subseteq \mathbb{R}_{>0}^n$, with $\lambda > 0$.
For any $x \in \Delta$, $M x \ge r(x) x$ entrywise; left-multiplying by the strictly positive matrix $M$ yields $M(M x) \ge r(x)(M x)$, so $r(x) \le r(M x) \le \lambda$ because $M x \in K$.
Suppose for contradiction that $M v \neq \lambda v$. Since $M v \ge \lambda v$ entrywise, $w = M v - \lambda v$ is nonnegative and nonzero, so $M w$ has strictly positive entries: $(M(M v))_i > \lambda (M v)_i$ for all $1 \le i \le n$.
Putting $\varepsilon = \min_{1 \le i \le n} \frac{(M(M v))_i - \lambda (M v)_i}{(M v)_i} > 0$ gives $M(M v) \ge (\lambda + \varepsilon) M v$ entrywise, hence $r(M v) \ge \lambda + \varepsilon$.
Normalizing $u = (\sum_{i=1}^n (M v)_i)^{-1} M v \in \Delta$ gives $r(u) = r(M v) \ge \lambda + \varepsilon > \lambda$, contradicting $r(x) \le \lambda$ on $\Delta$. Thus $M v = \lambda v$.
