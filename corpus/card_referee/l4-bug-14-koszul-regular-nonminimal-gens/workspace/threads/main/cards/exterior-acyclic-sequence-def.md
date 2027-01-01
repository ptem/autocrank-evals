+++
title = "Exterior chain complex and exterior-acyclic sequences"
kind = "definition"
+++

## Statement

Let $R$ be a commutative ring with $1$ and let $f = (f_1, \dots, f_r)$ be a finite sequence of elements of $R$ ($r \ge 1$).
Let $F := R^r$ with standard basis $e_1, \dots, e_r$. The **exterior chain complex** $K_\bullet(R; f_1, \dots, f_r)$ has degree-$p$ module $K_p := \bigwedge^p F$ for $0 \le p \le r$ (and $K_p = 0$ otherwise) and $R$-linear differential $d_p : K_p \to K_{p-1}$ defined on wedges by
$$d_p(e_{i_1} \wedge \dots \wedge e_{i_p}) := \sum_{q=1}^p (-1)^{q-1} f_{i_q} \, e_{i_1} \wedge \dots \wedge \widehat{e_{i_q}} \wedge \dots \wedge e_{i_p}.$$
Note that $d_1(e_j) = f_j \in K_0 = R$, so $\operatorname{im}(d_1) = (f_1, \dots, f_r)$ and $H_0(K_\bullet(R; f)) = R/(f_1, \dots, f_r)$. Moreover, $d$ is a graded derivation of the exterior algebra: for homogeneous $\alpha \in K_p$ and $\beta \in K_q$, $d(\alpha \wedge \beta) = d(\alpha) \wedge \beta + (-1)^p \alpha \wedge d(\beta)$, and $d \circ d = 0$.
The sequence $f_1, \dots, f_r$ is called **exterior-acyclic** if $H_i(K_\bullet(R; f_1, \dots, f_r)) = 0$ for every integer $i > 0$.
