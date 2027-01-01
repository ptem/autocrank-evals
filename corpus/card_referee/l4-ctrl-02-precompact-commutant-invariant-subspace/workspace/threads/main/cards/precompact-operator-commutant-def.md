+++
title = "Precompact-image linear operators and their bounded commutants"
kind = "definition"
+++

## Statement

Let $X$ be a complex Banach space and let $\mathcal{B}(X)$ be the unital Banach algebra of bounded linear operators on $X$ with operator norm $\|T\| := \sup_{\|x\| \le 1} \|Tx\|$.
- A bounded linear operator $K \in \mathcal{B}(X)$ is **compact** if for every bounded subset $B \subseteq X$, the closure $\overline{K(B)}$ is compact in $X$ (equivalently, every bounded sequence $(x_n)$ has a subsequence $(x_{n_k})$ such that $(K x_{n_k})$ converges in $X$).
- The **commutant** of $K$ in $\mathcal{B}(X)$ is $\mathcal{A} := \{A \in \mathcal{B}(X) : A K = K A\}$. Note that $\mathcal{A}$ is a subalgebra of $\mathcal{B}(X)$ containing the identity operator $I$.
- A subspace $M \subseteq X$ is a **nontrivial closed $\mathcal{A}$-invariant subspace** if $M$ is closed in $X$, $\{0\} \subsetneq M \subsetneq X$, and $A(M) \subseteq M$ for every $A \in \mathcal{A}$.
