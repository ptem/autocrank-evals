+++
title = "Anti-diagonal-constant matrices and contiguous submatrices"
kind = "definition"
+++

## Statement

Let $n \ge 1$ be an integer and let $a = (a_0, a_1, \dots, a_{2n-2}) \in \mathbb{R}^{2n-1}$ be a finite real sequence. The associated $n \times n$ **anti-diagonal-constant matrix** is $H = (a_{i+j})_{0 \le i,j \le n-1}$.
For any integer $1 \le k \le n$ and index subsets $I, J \subseteq \{0, \dots, n-1\}$ with $|I| = |J| = k$, let $H[I, J]$ denote the $k \times k$ submatrix with rows $I$ and columns $J$ in increasing order.
A $k \times k$ submatrix $H[I, J]$ is called **contiguous** if $I = \{i_0, i_0+1, \dots, i_0+k-1\}$ and $J = \{j_0, j_0+1, \dots, j_0+k-1\}$ are blocks of consecutive integers. Because $H_{i_0+u,\, j_0+v} = a_{(i_0+j_0)+u+v}$, every contiguous $k \times k$ submatrix of $H$ depends only on $s := i_0 + j_0 \in \{0, 1, \dots, 2(n-k)\}$ and equals the symmetric $k \times k$ anti-diagonal-constant matrix
$$H^{(s)}_k := (a_{s+u+v})_{0 \le u, v \le k-1}.$$
Its determinant $\det(H^{(s)}_k)$ is called a **contiguous minor of order $k$** of $H$.
A $k \times k$ submatrix $M[I, I]$ of any symmetric matrix $M$ is called a **principal submatrix**, and $\det(M[I, I])$ is a **principal minor**; it is a **leading principal submatrix** if $I = \{0, 1, \dots, k-1\}$.
