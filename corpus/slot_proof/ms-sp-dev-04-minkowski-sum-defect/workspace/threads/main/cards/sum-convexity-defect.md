+++
title = "Dimension Bound on Non-Extreme Summands"
kind = "claim"
deps = ["main/hull-finite-rep", "main/polytope-support-bound"]
+++

## Statement
Let $S_1, \dots, S_m \subseteq \mathbb{R}^d$ be nonempty sets ($d \ge 1$, $m \ge 1$) and let $x \in \operatorname{conv}(S_1 + \dots + S_m)$. Then there exist points $x_i \in \operatorname{conv}(S_i)$ ($1 \le i \le m$) such that $x = \sum_{i=1}^m x_i$ and $|\{i \in \{1, \dots, m\} : x_i \notin S_i\}| \le d$.

## Proof
Since $\operatorname{conv}(\sum_i S_i) = \sum_i \operatorname{conv}(S_i)$, write $x = \sum_i y_i$ with $y_i \in \operatorname{conv}(S_i)$. Using finite representations, pick finite subsets $F_i \subseteq S_i$ with $y_i \in \operatorname{conv}(F_i)$. The linear constraints $\sum_{i,j} \lambda_{ij} s_{ij} = x$, $\sum_j \lambda_{ij} = 1$, $\lambda_{ij} \ge 0$ form a nonempty bounded polytope defined by $d + m$ equalities, so the support bound yields a solution with at most $d + m$ positive weights. Since each $i$ uses $k_i \ge 1$ weights, $\sum_i (k_i - 1) \le d$, so at most $d$ indices have $k_i \ge 2$.
