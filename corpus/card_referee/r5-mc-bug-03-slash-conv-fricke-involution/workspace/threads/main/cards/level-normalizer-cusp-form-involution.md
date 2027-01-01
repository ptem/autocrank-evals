+++
title = "Unitarity and involution spectrum of the level-N normalizer operator on cusp forms"
kind = "claim"
deps = ["lem-inner-product-adjugate-adjoint", "lem-normalizer-matrix-action", "lem-scalar-center-scaling", "lem-self-adjoint-involution-unitary"]
conventions = ["slash_op"]
+++

## Statement

Let $k \ge 2$ be an even integer and $N \ge 1$ an integer. Under convention `slash_op`, the linear operator $T_N(f) := f|_k W_N$ on $S_k(\Gamma_0(N))$ is a unitary involution ($T_N^2 = \mathrm{id}$) whose eigenvalues lie in $\{+1, -1\}$.

## Proof

1. Fix an even integer $k \ge 2$ and an integer level $N \ge 1$, and consider the finite-dimensional complex inner product space $S_k(\Gamma_0(N))$ equipped with the inner product $\langle \cdot, \cdot \rangle$ of `def-slash-inner-product`.
2. All weight-$k$ slash actions follow `conventions.toml` (`slash_op`): $(f|_k \alpha)(\tau) = (\det\alpha)^{k-1} (c\tau + d)^{-k} f(\alpha\tau)$ for $\alpha = \begin{pmatrix} a & b \\ c & d \end{pmatrix} \in \mathrm{GL}_2^+(\mathbb{Q})$.
3. Let $W_N := \begin{pmatrix} 0 & -1 \\ N & 0 \end{pmatrix} \in \mathrm{GL}_2^+(\mathbb{Q})$ (determinant $\det W_N = N > 0$), and define the linear operator $T_N : S_k(\Gamma_0(N)) \to S_k(\Gamma_0(N))$ by $T_N(f) := f|_k W_N$.
4. First verify that $T_N$ is a well-defined linear endomorphism of $S_k(\Gamma_0(N))$.
5. By `lem-normalizer-matrix-action`, $W_N$ normalizes the congruence subgroup $\Gamma_0(N)$ (specifically $W_N \Gamma_0(N) W_N^{-1} = \Gamma_0(N)$) and maps $S_k(\Gamma_0(N))$ into itself.
6. Indeed, for any $\gamma = \begin{pmatrix} a & b \\ N c & d \end{pmatrix} \in \Gamma_0(N)$, direct matrix multiplication confirms $W_N \gamma W_N^{-1} = \begin{pmatrix} d & -c \\ -N b & a \end{pmatrix} \in \Gamma_0(N)$.
7. Next prove that $T_N$ is self-adjoint with respect to the inner product $\langle \cdot, \cdot \rangle$ on $S_k(\Gamma_0(N))$.
8. Fix arbitrary cusp forms $f, g \in S_k(\Gamma_0(N))$.
9. Apply `lem-inner-product-adjugate-adjoint` to $\alpha = W_N \in \mathrm{GL}_2^+(\mathbb{Q})$:
10. Under `slash_op`, we obtain the exact adjoint relation $\langle f|_k W_N, g \rangle = \langle f, g|_k W_N' \rangle$, where $W_N' := \operatorname{adj}(W_N)$ is the adjugate matrix.
11. Compute $W_N'$ directly from `lem-normalizer-matrix-action`: for $W_N = \begin{pmatrix} 0 & -1 \\ N & 0 \end{pmatrix}$, we have $W_N' = \begin{pmatrix} 0 & 1 \\ -N & 0 \end{pmatrix} = -W_N$.
12. By the right-action law of `slash_op`, $g|_k (-W_N) = (g|_k (-I_2))|_k W_N$.
13. Apply `lem-scalar-center-scaling` to $-I_2$: $g|_k (-I_2) = (-1)^k g$.
14. Because $k$ is even (step 1), $(-1)^k = +1$, so $g|_k (-I_2) = g$ and hence $g|_k W_N' = g|_k (-W_N) = g|_k W_N = T_N(g)$.
15. Substituting step 14 into step 10 yields $\langle T_N(f), g \rangle = \langle f, T_N(g) \rangle$ for all $f, g \in S_k(\Gamma_0(N))$.
16. Therefore $T_N$ is genuinely a self-adjoint operator on the finite-dimensional Hilbert space $S_k(\Gamma_0(N))$.
17. Notice that step 15 holds for EVERY even weight $k \ge 2$ with zero missing determinant factors (because `lem-inner-product-adjugate-adjoint` already accounts for $(\det\alpha)^{k-1}$).
18. Next compute the square $T_N^2(f) = (f|_k W_N)|_k W_N$ for an arbitrary $f \in S_k(\Gamma_0(N))$.
19. By associativity of the slash right action, $T_N^2(f) = f|_k (W_N^2)$.
20. By `lem-normalizer-matrix-action`, direct multiplication gives $W_N^2 = \begin{pmatrix} 0 & -1 \\ N & 0 \end{pmatrix}^2 = \begin{pmatrix} -N & 0 \\ 0 & -N \end{pmatrix} = -N I_2$.
21. Factor $-N I_2 = (-I_2) \cdot (N I_2)$ inside the center $Z(\mathrm{GL}_2^+(\mathbb{Q}))$ of positive-determinant scalar matrices.
22. Because scalar matrices act trivially on the upper half-plane $\mathbb{H}$ via fractional linear transformations ($(N\tau)/(N) = \tau$), the positive scalar matrix $N I_2$ acts as the identity in the weight-$k$ slash action on $S_k(\Gamma_0(N))$: $f|_k (N I_2) = f$.
23. Combining step 22 with $f|_k (-I_2) = (-1)^k f = f$ (since $k$ is even, step 13) yields:
24. $T_N^2(f) = f|_k (-N I_2) = (f|_k (-I_2))|_k (N I_2) = f|_k (N I_2) = f$ for all $f \in S_k(\Gamma_0(N))$.
25. Thus $T_N^2 = \mathrm{id}_{S_k(\Gamma_0(N))}$, so $T_N$ is an involution on $S_k(\Gamma_0(N))$.
26. Now apply `lem-self-adjoint-involution-unitary` to the linear operator $T_N$ on the finite-dimensional inner product space $S_k(\Gamma_0(N))$.
27. Both hypotheses of `lem-self-adjoint-involution-unitary` hold: $T_N$ is self-adjoint (step 16) and $T_N^2 = \mathrm{id}$ (step 25).
28. Consequently, $T_N$ is unitary ($\langle T_N f, T_N g \rangle = \langle f, g \rangle$) and diagonalizable with all eigenvalues in $\{+1, -1\}$.
29. In particular, $S_k(\Gamma_0(N))$ decomposes as the orthogonal direct sum $S_k(\Gamma_0(N))^+ \oplus S_k(\Gamma_0(N))^-$ of $+1$ and $-1$ eigenspaces of $T_N$.
30. Verify the case $N = 1$: then $W_1 = \begin{pmatrix} 0 & -1 \\ 1 & 0 \end{pmatrix} \in \mathrm{SL}_2(\mathbb{Z}) = \Gamma_0(1)$, so $T_1 = \mathrm{id}$ has eigenvalue $+1$ only.
31. Verify the case $k = 2$: here $f|_2 W_N(\tau) = N (N\tau)^{-2} f(-1/(N\tau)) = N^{-1} \tau^{-2} f(-1/(N\tau))$, whose square is $f(\tau)$ directly.
32. Thus for every even weight $k \ge 2$ and every level $N \ge 1$, the operator $f \mapsto f|_k W_N$ is a unitary involution on $S_k(\Gamma_0(N))$ with eigenvalues in $\{\pm 1\}$.
