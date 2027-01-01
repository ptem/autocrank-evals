+++
title = "Descending chain condition for a Noetherian ring with a unique prime ideal"
kind = "claim"
+++

## Statement

Let $S$ be a commutative Noetherian ring with $1 \neq 0$ having a unique prime ideal $\mathfrak{m}$. Then $S$ is Artinian: every descending chain of ideals $I_1 \supseteq I_2 \supseteq I_3 \supseteq \dots$ of $S$ stabilizes (there exists $N \ge 1$ such that $I_n = I_N$ for all $n \ge N$).

## Proof

1. We first construct a finite filtration $0 = M_0 \subsetneq M_1 \subsetneq \dots \subsetneq M_k = S$ of $S$ by $S$-submodules (ideals) such that each successive quotient $M_i / M_{i-1}$ is isomorphic as an $S$-module to $S / \mathfrak{p}_i$ for some prime ideal $\mathfrak{p}_i$ of $S$.
2. Let $\mathcal{F}$ be the set of all ideals $J \subseteq S$ that admit such a finite prime filtration. Note $(0) \in \mathcal{F}$ (with length $k = 0$), so $\mathcal{F}$ is nonempty.
3. Because $S$ is Noetherian, $\mathcal{F}$ contains a maximal element $J_* \in \mathcal{F}$; we claim $J_* = S$.
4. Suppose for contradiction that $J_* \subsetneq S$, so the quotient $S$-module $N := S / J_*$ is nonzero.
5. Consider the nonempty collection $\Sigma := \{\operatorname{Ann}_S(x) : x \in N \setminus \{0\}\}$ of annihilator ideals of nonzero elements of $N$, and choose a maximal element $\mathfrak{p} = \operatorname{Ann}_S(x_0) \in \Sigma$ (which exists because $S$ is Noetherian).
6. Verify that $\mathfrak{p}$ is a prime ideal of $S$: clearly $1 \notin \mathfrak{p}$ since $x_0 \neq 0$; if $a b \in \mathfrak{p}$ and $b \notin \mathfrak{p}$, then $b x_0 \neq 0$ and $\mathfrak{p} \subseteq \operatorname{Ann}_S(b x_0)$, so maximality of $\mathfrak{p}$ in $\Sigma$ forces $\operatorname{Ann}_S(b x_0) = \mathfrak{p}$, whence $a \in \operatorname{Ann}_S(b x_0) = \mathfrak{p}$.
7. Let $J' \subseteq S$ be the preimage in $S$ of the cyclic submodule $S x_0 \subseteq N = S / J_*$. Then $J_* \subsetneq J'$ and $J' / J_* \cong S x_0 \cong S / \mathfrak{p}$.
8. Appending $J'$ to a finite prime filtration of $J_*$ shows $J' \in \mathcal{F}$, contradicting the maximality of $J_*$; hence $J_* = S$ and $S$ admits a finite prime filtration $0 = M_0 \subsetneq M_1 \subsetneq \dots \subsetneq M_k = S$ with $M_i / M_{i-1} \cong S / \mathfrak{p}_i$.
9. Because $\mathfrak{m}$ is the unique prime ideal of $S$, every $\mathfrak{p}_i$ equals $\mathfrak{m}$, and $\mathfrak{m}$ is maximal, so $K := S / \mathfrak{m}$ is a field.
10. Thus each quotient $M_i / M_{i-1} \cong K$ is a simple $S$-module (its only $S$-submodules are $0$ and itself), so $S$ has a composition series of finite length $k$ as an $S$-module.
11. For any ideal $I \subseteq S$, intersecting with $M_j$ yields a filtration whose successive quotients $(I \cap M_j)/(I \cap M_{j-1}) \hookrightarrow M_j / M_{j-1} \cong K$ are either $0$ or $K$, defining an integer length $\ell(I) := |\{j \in \{1, \dots, k\} : (I \cap M_j)/(I \cap M_{j-1}) \neq 0\}| \in \{0, \dots, k\}$. Whenever $I_2 \subsetneq I_1$ are ideals of $S$, the image of $I_2 \cap M_j$ in $M_j / M_{j-1}$ lies inside the image of $I_1 \cap M_j$ for every $j \in \{1, \dots, k\}$ (so the $j$-th contribution of $I_2$ is at most that of $I_1$), while at the smallest index $i$ with $I_2 \cap M_i \subsetneq I_1 \cap M_i$ we have $I_2 \cap M_{i-1} = I_1 \cap M_{i-1}$ and hence $(I_2 \cap M_i)/(I_2 \cap M_{i-1}) = 0$ whereas $(I_1 \cap M_i)/(I_1 \cap M_{i-1}) \cong K$, forcing $\ell(I_2) < \ell(I_1)$.
12. Consequently, any descending chain $I_1 \supseteq I_2 \supseteq \dots$ has nonincreasing integer lengths $k \ge \ell(I_1) \ge \ell(I_2) \ge \dots \ge 0$, which must stabilize at some index $N$, forcing $I_n = I_N$ for all $n \ge N$.
