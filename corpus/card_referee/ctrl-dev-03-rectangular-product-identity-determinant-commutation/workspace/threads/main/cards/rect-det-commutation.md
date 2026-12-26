+++
title = "Determinant commutation identity for rectangular matrices over commutative rings"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with unity, let $m, n \ge 1$ be integers, and let $A \in M_{m \times n}(R)$ and $B \in M_{n \times m}(R)$.
Then $\det(I_m + A B) = \det(I_n + B A)$.

## Proof

Form the block matrices $X = \begin{pmatrix} I_m & -A \\ 0 & I_n \end{pmatrix}$ and $Y = \begin{pmatrix} I_m & A \\ -B & I_n \end{pmatrix}$ in $M_{m+n}(R)$.
Block multiplication gives $X Y = \begin{pmatrix} I_m + A B & 0 \\ -B & I_n \end{pmatrix}$ and $Y X = \begin{pmatrix} I_m & 0 \\ -B & I_n + B A \end{pmatrix}$.
For any block lower-triangular matrix $M = \begin{pmatrix} P & 0 \\ Q & S \end{pmatrix} \in M_{m+n}(R)$ with $P \in M_m(R)$ and $S \in M_n(R)$, any permutation $\pi \in S_{m+n}$ sending some $i \le m$ to $\pi(i) > m$ hits a zero entry in the upper-right block and contributes $0$ to the Leibniz sum $\det(M) = \sum_{\pi \in S_{m+n}} \operatorname{sgn}(\pi) \prod_{k=1}^{m+n} M_{k, \pi(k)}$.
The remaining permutations preserve $\{1, \dots, m\}$ and $\{m+1, \dots, m+n\}$, factoring uniquely as $(\sigma, \tau) \in S_m \times S_n$ with $\operatorname{sgn}(\pi) = \operatorname{sgn}(\sigma)\operatorname{sgn}(\tau)$, which gives $\det(M) = \det(P)\det(S)$.
Applying this identity to $X Y$ and $Y X$ yields $\det(X Y) = \det(I_m + A B) \det(I_n) = \det(I_m + A B)$ and $\det(Y X) = \det(I_m) \det(I_n + B A) = \det(I_n + B A)$.
Since the determinant is multiplicative over any commutative ring $R$ and multiplication in $R$ is commutative, $\det(X Y) = \det(X)\det(Y) = \det(Y)\det(X) = \det(Y X)$, giving $\det(I_m + A B) = \det(I_n + B A)$.
