+++
title = "Cardinality bound for odd-size subsets with even pairwise intersections"
kind = "claim"
+++

## Statement

Let $n \ge 0$ be an integer, let $X$ be an $n$-element set, and let $\mathcal{F} \subseteq 2^X$ be a family of subsets such that $|A|$ is odd for every $A \in \mathcal{F}$ and $|A \cap B|$ is even for all distinct $A, B \in \mathcal{F}$.
Then $|\mathcal{F}| \le n$.

## Proof

If $\mathcal{F} = \emptyset$, then $|\mathcal{F}| = 0 \le n$ holds directly (covering $n = 0$, as the only subset of $\emptyset$ has even size $0$).
Assume $\mathcal{F} = \{A_1, \dots, A_m\}$ with $m \ge 1$, and label $X = \{1, \dots, n\}$. For each $i \in \{1, \dots, m\}$, let $v_i \in \mathbb{F}_2^n$ be the characteristic vector of $A_i$.
Equip $\mathbb{F}_2^n$ with the symmetric bilinear form $\langle u, w \rangle = \sum_{j=1}^n u_j w_j \in \mathbb{F}_2$.
For any $i, k \in \{1, \dots, m\}$, $\langle v_i, v_k \rangle = |A_i \cap A_k| \bmod 2$. By hypothesis, $\langle v_i, v_i \rangle = 1$ and $\langle v_i, v_k \rangle = 0$ for $i \neq k$.
Suppose $c_1, \dots, c_m \in \mathbb{F}_2$ satisfy $\sum_{i=1}^m c_i v_i = 0$ in $\mathbb{F}_2^n$. For each fixed $k \in \{1, \dots, m\}$, bilinearity gives $0 = \langle \sum_{i=1}^m c_i v_i, v_k \rangle = \sum_{i=1}^m c_i \langle v_i, v_k \rangle = c_k$.
Hence $c_1 = \dots = c_m = 0$, so $v_1, \dots, v_m$ are linearly independent over $\mathbb{F}_2$. Since $\dim_{\mathbb{F}_2}(\mathbb{F}_2^n) = n$, we conclude $m \le n$.
