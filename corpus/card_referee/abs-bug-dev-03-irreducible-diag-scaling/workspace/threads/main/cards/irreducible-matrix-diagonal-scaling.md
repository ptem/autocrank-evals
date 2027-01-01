+++
title = "Doubly stochastic diagonal scaling of irreducible nonnegative matrices"
kind = "claim"

[[checks]]
id = "check-matrix-scaling"
kind = "sanity"
path = "checks/check-matrix-scaling.py"
+++

## Statement

Let $A \in \mathbb{R}^{n \times n}_{\ge 0}$ ($n \ge 2$) be an irreducible nonnegative matrix (meaning its directed support graph on $\{1, \dots, n\}$ with edges $\{(i, j) : A_{ij} > 0\}$ is strongly connected). Then there exist strictly positive diagonal matrices $D_1, D_2$ such that $D_1 A D_2$ is doubly stochastic.

## Proof

1. Consider the smooth convex objective $f(x, y) = \sum_{(i,j): A_{ij} > 0} A_{ij} e^{x_i + y_j}$ on the hyperplane $H = \{(x, y) \in \mathbb{R}^n \times \mathbb{R}^n : \sum_{i=1}^n x_i + \sum_{j=1}^n y_j = 0\}$.
2. Note that $f$ is invariant under the $1$-dimensional translation symmetry $(x, y) \mapsto (x + c\mathbf{1}, y - c\mathbf{1})$ for $c \in \mathbb{R}$, so we may restrict to the subspace $H_0 = \{(x, y) \in H : \sum_{i=1}^n x_i = \sum_{j=1}^n y_j = 0\}$.
3. If $(x^*, y^*) \in H_0$ is a critical point of $f|_{H_0}$, the Lagrange multiplier equations yield constants $\lambda, \mu > 0$ such that $\sum_j A_{ij} e^{x^*_i + y^*_j} = \lambda$ for all $i$ and $\sum_i A_{ij} e^{x^*_i + y^*_j} = \mu$ for all $j$. Summing over $i$ and $j$ gives $n\lambda = f(x^*, y^*) = n\mu$, so $\lambda = \mu > 0$; setting $D_1 = \lambda^{-1/2} \operatorname{diag}(e^{x^*_i})$ and $D_2 = \lambda^{-1/2} \operatorname{diag}(e^{y^*_j})$ makes $D_1 A D_2$ doubly stochastic.
4. To show $f|_{H_0}$ attains a global minimum, observe that because $A$ is irreducible, its directed support graph is strongly connected, so every row and column contains a positive entry and no proper subset of indices disconnects the support. Consequently, along any sequence $(x^{(k)}, y^{(k)}) \in H_0$ with $\|(x^{(k)}, y^{(k)})\| \to \infty$, some positive entry $(i, j)$ satisfies $x^{(k)}_i + y^{(k)}_j \to +\infty$, forcing $f(x^{(k)}, y^{(k)}) \to +\infty$.
5. Because $f|_{H_0}$ is continuous and coercive on $H_0$, it attains a global minimum $(x^*, y^*) \in H_0$, which by Step 3 produces the required strictly positive diagonal scaling matrices $D_1, D_2$.
