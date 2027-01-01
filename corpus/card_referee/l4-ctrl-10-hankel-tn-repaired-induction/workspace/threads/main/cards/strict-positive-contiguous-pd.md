+++
title = "Strict positivity of contiguous minors implies positive definiteness"
kind = "lemma"
deps = ["anti-diagonal-constant-submatrix-def", "psd-principal-minors-and-schur"]
+++

## Statement

Let $H = (a_{i+j})_{0 \le i,j \le n-1}$ be a real $n \times n$ anti-diagonal-constant matrix and fix $1 \le r \le n$. If every contiguous minor $\det(H^{(s)}_k)$ with $1 \le k \le r$ and $0 \le s \le 2(n-k)$ is strictly positive, then every contiguous submatrix $H^{(s)}_m$ of order $m \le r$ is positive definite.

## Proof

1. Fix $s$ and $m$ with $1 \le m \le r$ and $0 \le s \le 2(n-m)$, and write $M := H^{(s)}_m$.
2. For each $k \in \{1, \dots, m\}$, the leading $k \times k$ principal submatrix of $M$ is $M[\{0, \dots, k-1\}, \{0, \dots, k-1\}] = (a_{s+u+v})_{0 \le u,v \le k-1} = H^{(s)}_k$.
3. Because $s + 2(k-1) \le s + 2(m-1) \le 2n - 2$, we have $0 \le s \le 2(n-k)$, so $\det(H^{(s)}_k)$ is a contiguous minor of $H$ of order $k \le m \le r$.
4. By hypothesis, $\det(H^{(s)}_k) > 0$ for every $k = 1, \dots, m$.
5. We prove $H^{(s)}_k \succ 0$ by induction on $k = 1, \dots, m$.
6. For $k = 1$, $H^{(s)}_1 = (a_s)$ with $a_s > 0$, so $H^{(s)}_1 \succ 0$.
7. Assuming $H^{(s)}_{k-1} \succ 0$ for some $2 \le k \le m$, write $H^{(s)}_k = \begin{pmatrix} H^{(s)}_{k-1} & w \\ w^T & a_{s+2k-2} \end{pmatrix}$ and apply the congruence in `psd-principal-minors-and-schur` part (3) to obtain $\gamma_k := a_{s+2k-2} - w^T (H^{(s)}_{k-1})^{-1} w = \det(H^{(s)}_k) / \det(H^{(s)}_{k-1}) > 0$.
8. Hence $H^{(s)}_k$ is congruent to $\operatorname{diag}(H^{(s)}_{k-1}, \gamma_k) \succ 0$, so $H^{(s)}_k \succ 0$.
9. Setting $k = m$ gives $M = H^{(s)}_m \succ 0$.
