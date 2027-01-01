+++
title = "Anti-diagonal-constant matrices and contiguous submatrices"
kind = "definition"
+++

## Statement

Let $N \ge 1$ be an integer and let $b = (b_0, b_1, \dots, b_{2N-2}) \in \mathbb{R}^{2N-1}$ be a finite real sequence. The associated $N \times N$ **anti-diagonal-constant matrix** is $G = (b_{i+j})_{0 \le i,j \le N-1}$.
For any integer $1 \le k \le N$ and index subsets $K, L \subseteq \{0, \dots, N-1\}$ with $|K| = |L| = k$, let $G[K, L]$ denote the $k \times k$ submatrix with rows $K$ and columns $L$ in increasing order.
A $k \times k$ submatrix $G[K, L]$ is called **contiguous** if $K = \{i_0, i_0+1, \dots, i_0+k-1\}$ and $L = \{j_0, j_0+1, \dots, j_0+k-1\}$ are blocks of consecutive integers. Because $G_{i_0+u,\, j_0+v} = b_{(i_0+j_0)+u+v}$, every contiguous $k \times k$ submatrix of $G$ depends only on $s := i_0 + j_0 \in \{0, 1, \dots, 2(N-k)\}$ and equals the symmetric $k \times k$ anti-diagonal-constant matrix
$$G^{(s)}_k := (b_{s+u+v})_{0 \le u, v \le k-1}.$$
Its determinant $\det(G^{(s)}_k)$ is called a **contiguous minor of order $k$** of $G$.
A $k \times k$ submatrix $S[K, K]$ of any symmetric matrix $S$ is called a **principal submatrix**, and $\det(S[K, K])$ is a **principal minor**; it is a **leading principal submatrix** if $K = \{0, 1, \dots, k-1\}$.
