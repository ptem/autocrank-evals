+++
title = "Exterior chain complex and exterior-acyclic sequences"
kind = "definition"
+++

## Statement

Let $S$ be a commutative ring with $1$ and let $k = (k_1, \dots, k_n)$ be a finite sequence of elements of $S$ ($n \ge 1$).
Let $P := S^n$ with standard basis $e_1, \dots, e_n$. The **exterior chain complex** $L_\bullet(S; k_1, \dots, k_n)$ has degree-$p$ module $L_p := \bigwedge^p P$ for $0 \le p \le n$ (and $L_p = 0$ otherwise) and $S$-linear differential $d_p : L_p \to L_{p-1}$ defined on wedges by
$$d_p(e_{i_1} \wedge \dots \wedge e_{i_p}) := \sum_{q=1}^p (-1)^{q-1} k_{i_q} \, e_{i_1} \wedge \dots \wedge \widehat{e_{i_q}} \wedge \dots \wedge e_{i_p}.$$
Note that $d_1(e_j) = k_j \in L_0 = S$, so $\operatorname{im}(d_1) = (k_1, \dots, k_n)$ and $H_0(L_\bullet(S; k)) = S/(k_1, \dots, k_n)$. Moreover, $d$ is a graded derivation of the exterior algebra: for homogeneous $\alpha \in L_p$ and $\beta \in L_q$, $d(\alpha \wedge \beta) = d(\alpha) \wedge \beta + (-1)^p \alpha \wedge d(\beta)$, and $d \circ d = 0$.
The sequence $k_1, \dots, k_n$ is called **exterior-acyclic** if $H_i(L_\bullet(S; k_1, \dots, k_n)) = 0$ for every integer $i > 0$.
