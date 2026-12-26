+++
title = "Chromatic symmetric function and Schur expansion"
kind = "definition"
+++

## Statement

For a finite simple graph $G = (V, E)$, define its chromatic symmetric function in commuting variables $x_1, x_2, \dots$ by
$$X_G(x_1, x_2, \dots) := \sum_{\substack{\kappa : V \to \mathbb{Z}_{>0} \\ uv \in E \Rightarrow \kappa(u) \neq \kappa(v)}} \prod_{v \in V} x_{\kappa(v)}.$$
Since $X_G$ is homogeneous of degree $|V|$ and symmetric, it expands uniquely in the basis of Schur functions $\{s_\lambda\}_{\lambda \vdash |V|}$ as $X_G = \sum_{\lambda \vdash |V|} c_\lambda s_\lambda$.
