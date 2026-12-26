+++
title = "Cardinality bound for odd-size subsets with even pairwise intersections"
kind = "claim"
+++

## Statement

Let $d \ge 0$ be an integer, let $\Omega$ be a $d$-element set, and let $\mathcal{C} \subseteq 2^\Omega$ be a family of subsets such that $|E|$ is odd for every $E \in \mathcal{C}$ and $|E \cap F|$ is even for all distinct $E, F \in \mathcal{C}$.
Then $|\mathcal{C}| \le d$.

## Proof

If $\mathcal{C} = \emptyset$, then $|\mathcal{C}| = 0 \le d$ holds directly (covering $d = 0$, as the only subset of $\emptyset$ has even size $0$).
Assume $\mathcal{C} = \{E_1, \dots, E_r\}$ with $r \ge 1$, and label $\Omega = \{1, \dots, d\}$. For each $i \in \{1, \dots, r\}$, let $w_i \in \mathbb{F}_2^d$ be the characteristic vector of $E_i$.
Equip $\mathbb{F}_2^d$ with the symmetric bilinear form $\langle u, v \rangle = \sum_{j=1}^d u_j v_j \in \mathbb{F}_2$.
For any $i, k \in \{1, \dots, r\}$, $\langle w_i, w_k \rangle = |E_i \cap E_k| \bmod 2$. By hypothesis, $\langle w_i, w_i \rangle = 1$ and $\langle w_i, w_k \rangle = 0$ for $i \neq k$.
Suppose $\alpha_1, \dots, \alpha_r \in \mathbb{F}_2$ satisfy $\sum_{i=1}^r \alpha_i w_i = 0$ in $\mathbb{F}_2^d$. For each fixed $k \in \{1, \dots, r\}$, bilinearity gives $0 = \langle \sum_{i=1}^r \alpha_i w_i, w_k \rangle = \sum_{i=1}^r \alpha_i \langle w_i, w_k \rangle = \alpha_k$.
Hence $\alpha_1 = \dots = \alpha_r = 0$, so $w_1, \dots, w_r$ are linearly independent over $\mathbb{F}_2$. Since $\dim_{\mathbb{F}_2}(\mathbb{F}_2^d) = d$, we conclude $r \le d$.
