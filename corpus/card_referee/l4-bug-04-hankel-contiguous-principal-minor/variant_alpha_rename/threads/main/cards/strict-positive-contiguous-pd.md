+++
title = "Strict positivity of contiguous minors implies positive definiteness"
kind = "claim"
deps = ["anti-diagonal-constant-submatrix-def", "psd-principal-minors-and-schur"]
+++

## Statement

Let $G = (b_{i+j})_{0 \le i,j \le N-1}$ be a real $N \times N$ anti-diagonal-constant matrix and fix $1 \le d \le N$. If every contiguous minor $\det(G^{(s)}_k)$ with $1 \le k \le d$ and $0 \le s \le 2(N-k)$ is strictly positive, then every contiguous submatrix $G^{(s)}_m$ of order $m \le d$ is positive definite.

## Proof

1. Fix $s$ and $m$ with $1 \le m \le d$ and $0 \le s \le 2(N-m)$, and write $S := G^{(s)}_m$.
2. For each $k \in \{1, \dots, m\}$, the leading $k \times k$ principal submatrix of $S$ is $S[\{0, \dots, k-1\}, \{0, \dots, k-1\}] = (b_{s+u+v})_{0 \le u,v \le k-1} = G^{(s)}_k$.
3. Because $s + 2(k-1) \le s + 2(m-1) \le 2N - 2$, we have $0 \le s \le 2(N-k)$, so $\det(G^{(s)}_k)$ is a contiguous minor of $G$ of order $k \le m \le d$.
4. By hypothesis, $\det(G^{(s)}_k) > 0$ for every $k = 1, \dots, m$.
5. We prove $G^{(s)}_k \succ 0$ by induction on $k = 1, \dots, m$.
6. For $k = 1$, $G^{(s)}_1 = (b_s)$ with $b_s > 0$, so $G^{(s)}_1 \succ 0$.
7. Assuming $G^{(s)}_{k-1} \succ 0$ for some $2 \le k \le m$, write $G^{(s)}_k = \begin{pmatrix} G^{(s)}_{k-1} & f \\ f^T & b_{s+2k-2} \end{pmatrix}$ and apply the congruence in `psd-principal-minors-and-schur` part (3) to obtain $\gamma_k := b_{s+2k-2} - f^T (G^{(s)}_{k-1})^{-1} f = \det(G^{(s)}_k) / \det(G^{(s)}_{k-1}) > 0$.
8. Hence $G^{(s)}_k$ is congruent to $\operatorname{diag}(G^{(s)}_{k-1}, \gamma_k) \succ 0$, so $G^{(s)}_k \succ 0$.
9. Setting $k = m$ gives $S = G^{(s)}_m \succ 0$.
