+++
title = "Graded r-differential {0,1}-incidence systems"
kind = "definition"
+++

## Statement

Let $r \ge 1$ and $m \ge 1$ be integers. A *finite graded $r$-differential $\{0, 1\}$-incidence system of rank $m$* consists of nonempty finite sets $P_0, P_1, \dots, P_m$ with $|P_0| = 1$ and $\{0, 1\}$-valued incidence matrices $U_k \in \{0, 1\}^{|P_{k+1}| \times |P_k|}$ with no all-zero rows (every row of $U_k$ contains at least one $1$) for $0 \le k \le m - 1$ (with transposes $D_{k+1} := U_k^{\top}$) satisfying the commutation identities
$$D_1 U_0 = r I_{|P_0|}, \qquad D_{k+1} U_k - U_{k-1} D_k = r I_{|P_k|} \quad (1 \le k \le m - 1).$$
(By the standard reflection construction, every such finite initial segment extends to an infinite $r$-differential poset.) Define the benchmark rank-size sequence $y_r(k)$ by the generating function $\sum_{k \ge 0} y_r(k) q^k := \prod_{j=1}^\infty (1 - q^j)^{-r}$.
