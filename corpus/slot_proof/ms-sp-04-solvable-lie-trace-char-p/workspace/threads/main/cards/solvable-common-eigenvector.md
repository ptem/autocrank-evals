+++
title = "Common Eigenvector for Solvable Subalgebras"
kind = "claim"
deps = ["main/solvable-codim-one-ideal", "main/ideal-weight-invariance"]
+++

## Statement
Let $k$ be an algebraically closed field of characteristic $0$, $V$ a nonzero finite-dimensional $k$-vector space, and $\mathfrak{g} \subseteq \operatorname{End}_k(V)$ a solvable bracket subalgebra. Then there exists a nonzero vector $v \in V$ that is a common eigenvector for all $x \in \mathfrak{g}$.

## Proof
Induct on $\dim \mathfrak{g}$. If $\dim \mathfrak{g} = 0$ any nonzero vector works. Otherwise choose a codimension-$1$ ideal $I \trianglelefteq \mathfrak{g}$ and write $\mathfrak{g} = I \oplus kx$. By induction $I$ has a nonzero joint eigenspace $W$ for some linear functional $\lambda : I \to k$. By weight-space invariance (using $\operatorname{char}(k) = 0$), $W$ is $\mathfrak{g}$-invariant, hence $x$-invariant. Since $k$ is algebraically closed and $W \neq 0$, $x|_W$ has an eigenvector $v \in W$, which is a common eigenvector for all of $\mathfrak{g}$.
