+++
title = "Existence of a real symmetric matrix with prescribed eigenvalues and majorized diagonal"
kind = "claim"
deps = ["lem-two-by-two-rotation-diagonal", "lem-bracketing-majorization-reduction", "lem-block-orthogonal-diagonal-fix", "lem-diagonal-block-after-single-rotation"]

[[checks]]
id = "check-plane-rotation-realization"
kind = "falsification"
path = "checks/check-plane-rotation-realization.py"
desc = "Test recursive plane-rotation realization across boundary, repeated-eigenvalue, non-orthostochastic, and random unsorted majorized pairs"
+++

## Statement

Let $d, \lambda \in \mathbb{R}^n$ ($n \ge 1$) be real vectors such that $d$ is majorized by $\lambda$ ($d \prec \lambda$). Then there exists a real symmetric matrix $A \in \mathbb{R}^{n \times n}$ with eigenvalues $\lambda_1, \dots, \lambda_n$ (counted with multiplicity) and diagonal entries $d_1, \dots, d_n$.

## Proof

1. We prove by induction on $n \ge 1$ that for any nonincreasing vectors $d, \lambda \in \mathbb{R}^n$ with $d \prec \lambda$, there exists $Q \in O(n)$ such that $A := Q^\top \operatorname{diag}(\lambda_1, \dots, \lambda_n) Q$ has diagonal $d$.
2. Base case $n = 1$: the majorization equality $d_1 = \lambda_1$ holds directly, so taking $Q = (1) \in O(1)$ gives $A = (\lambda_1) = (d_1)$.
3. Inductive hypothesis: assume $n \ge 2$ and that the result holds for all nonincreasing pairs $(d', \mu) \in \mathbb{R}^{n-1} \times \mathbb{R}^{n-1}$ satisfying $d' \prec \mu$.
4. Fix nonincreasing $d = (d_1, \dots, d_n)$ and $\lambda = (\lambda_1, \dots, \lambda_n)$ in $\mathbb{R}^n$ with $d \prec \lambda$.
5. By `def-majorization-plane-rotations`, we have $\sum_{j=1}^m d_j \le \sum_{j=1}^m \lambda_j$ for all $1 \le m \le n - 1$ and $\sum_{j=1}^n d_j = \sum_{j=1}^n \lambda_j$.
6. First establish the bracketing inequality $\lambda_n \le d_1 \le \lambda_1$.
7. The upper bound $d_1 \le \lambda_1$ is simply the $m = 1$ majorization inequality of step 5.
8. For the lower bound, if $d_1 < \lambda_n$, then $d_j \le d_1 < \lambda_n \le \lambda_j$ for all $1 \le j \le n$, forcing $\sum_{j=1}^n d_j < \sum_{j=1}^n \lambda_j$, contradicting step 5.
9. Thus $\lambda_n \le d_1 \le \lambda_1$.
10. Because $\lambda_1 \ge \lambda_2 \ge \dots \ge \lambda_n$, there exists an index $k \in \{1, \dots, n - 1\}$ such that $\lambda_k \ge d_1 \ge \lambda_{k+1}$.
11. Explicitly, let $k := \max\{i \in \{1, \dots, n - 1\} : \lambda_i \ge d_1\}$ (the set is nonempty since $1$ belongs to it by step 7).
12. If $k < n - 1$, maximality of $k$ implies $\lambda_{k+1} < d_1 \le \lambda_k$; if $k = n - 1$, step 8 gives $\lambda_n \le d_1 \le \lambda_{n-1}$.
13. In both cases we have $\lambda_k \ge d_1 \ge \lambda_{k+1}$ with $1 \le k \le n - 1$.
14. Define the real scalar $\tilde{\lambda} := \lambda_k + \lambda_{k+1} - d_1$, and form the $(n - 1)$-tuple $\mu := (\lambda_1, \dots, \lambda_{k-1}, \tilde{\lambda}, \lambda_{k+2}, \dots, \lambda_n) \in \mathbb{R}^{n-1}$.
15. Check directly that $\lambda_k \ge \tilde{\lambda} \ge \lambda_{k+1}$: $\lambda_k - \tilde{\lambda} = d_1 - \lambda_{k+1} \ge 0$ and $\tilde{\lambda} - \lambda_{k+1} = \lambda_k - d_1 \ge 0$.
16. Apply `lem-bracketing-majorization-reduction` to $(d, \lambda)$ and our bracketing index $k$:
17. It guarantees that $\mu$ is nonincreasing and that the truncated vector $d' := (d_2, \dots, d_n) \in \mathbb{R}^{n-1}$ satisfies $d' \prec \mu$.
18. Next construct an orthogonal transformation placing $d_1$ in the $(1, 1)$-entry while leaving the trailing $(n - 1) \times (n - 1)$ principal block diagonal with entries $\mu$.
19. Set $D_0 := \operatorname{diag}(\lambda_1, \dots, \lambda_n) \in \mathbb{R}^{n \times n}$.
20. Observe that the pair $(\lambda_k, \lambda_{k+1})$ and target pair $(d_1, \tilde{\lambda})$ satisfy $\lambda_k \ge d_1, \tilde{\lambda} \ge \lambda_{k+1}$ and $d_1 + \tilde{\lambda} = \lambda_k + \lambda_{k+1}$.
21. By `lem-two-by-two-rotation-diagonal`, there exists an angle $\theta \in [0, \pi / 2]$ such that the $2 \times 2$ plane rotation $G(\theta) = \begin{pmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{pmatrix}$ satisfies $\operatorname{diag}(G(\theta)^\top \operatorname{diag}(\lambda_k, \lambda_{k+1}) G(\theta)) = (d_1, \tilde{\lambda})$.
22. Embed $G(\theta)$ into the $(k, k + 1)$ coordinate plane as the orthogonal matrix $G_{k, k+1}(\theta) \in O(n)$ (`def-majorization-plane-rotations`).
23. Let $P_{1, k} \in O(n)$ be the permutation matrix swapping coordinates $1$ and $k$ (equal to $I_n$ if $k = 1$), and set $Q_1 := G_{k, k+1}(\theta) P_{1, k} \in O(n)$.
24. Apply `lem-diagonal-block-after-single-rotation` to $D_0$, $k$, and $\theta$:
25. The symmetric matrix $B := Q_1^\top D_0 Q_1$ takes the exact block form $B = \begin{pmatrix} d_1 & v^\top \\ v & M \end{pmatrix}$, where $v \in \mathbb{R}^{n-1}$ and $M \in \mathbb{R}^{(n-1) \times (n-1)}$ is DIAGONAL with diagonal entries forming a permutation of $\mu = (\mu_1, \dots, \mu_{n-1})$.
26. Let us double-check step 25 explicitly so no off-diagonal entry hides inside $M$:
27. In $G_{k, k+1}(\theta)^\top D_0 G_{k, k+1}(\theta)$, the ONLY nonzero off-diagonal entries lie at positions $(k, k + 1)$ and $(k + 1, k)$.
28. Conjugating by $P_{1, k}$ moves coordinate $k$ to coordinate $1$ (keeping all other coordinates in $\{2, \dots, n\}$).
29. Consequently, the unique off-diagonal entries move to row $1$ and column $1$ (specifically positions $(1, k + 1)$ and $(k + 1, 1)$).
30. Every off-diagonal entry $(i, j)$ with $2 \le i \neq j \le n$ therefore remains $0$, confirming $M$ is strictly diagonal!
31. Moreover, the diagonal entries of $M$ are $\lambda_1, \dots, \lambda_{k-1}, \tilde{\lambda}, \lambda_{k+2}, \dots, \lambda_n$ in some permutation of positions $2, \dots, n$ (specifically $\lambda_1$ sits at position $k$ when $k > 1$).
32. Let $P_2 \in O(n - 1)$ be the permutation matrix sorting the diagonal entries of $M$ into nonincreasing order $\mu_1 \ge \dots \ge \mu_{n-1}$, so $P_2^\top M P_2 = \operatorname{diag}(\mu)$.
33. Since $d' = (d_2, \dots, d_n)$ and $\mu$ are nonincreasing in $\mathbb{R}^{n-1}$ with $d' \prec \mu$ (step 17), apply the inductive hypothesis (step 3) to $(d', \mu)$.
34. This yields an orthogonal matrix $U_0 \in O(n - 1)$ such that $U_0^\top \operatorname{diag}(\mu) U_0$ has diagonal $(d_2, \dots, d_n)$.
35. Set $U := P_2 U_0 \in O(n - 1)$; then $U^\top M U = U_0^\top (P_2^\top M P_2) U_0 = U_0^\top \operatorname{diag}(\mu) U_0$ has diagonal $(d_2, \dots, d_n)$.
36. Now define the block-diagonal orthogonal matrix $\widetilde{U} := \operatorname{diag}(1, U) \in O(n)$ and set $Q := Q_1 \widetilde{U} \in O(n)$.
37. Apply `lem-block-orthogonal-diagonal-fix` to $B = \begin{pmatrix} d_1 & v^\top \\ v & M \end{pmatrix}$ and $U \in O(n - 1)$:
38. The matrix $A := Q^\top D_0 Q = \widetilde{U}^\top B \widetilde{U} = \begin{pmatrix} d_1 & v^\top U \\ U^\top v & U^\top M U \end{pmatrix}$ is real symmetric.
39. Because $Q \in O(n)$, $A = Q^\top \operatorname{diag}(\lambda) Q$ has exact eigenvalue vector $\lambda$ (with multiplicities).
40. Its $(1, 1)$-entry is $d_1$, and its remaining diagonal entries are those of $U^\top M U$, namely $(d_2, \dots, d_n)$ (step 35).
41. Hence $\operatorname{diag}(A) = (d_1, d_2, \dots, d_n) = d$, closing the induction.
42. Finally, if $d$ or $\lambda$ are given unsorted with $d \prec \lambda$, pick permutation matrices $P_d, P_\lambda \in O(n)$ satisfying $P_d d = d^\downarrow$ and $P_\lambda \lambda = \lambda^\downarrow$. By step 41 there exists $Q_0 \in O(n)$ such that $A_0 := Q_0^\top \operatorname{diag}(\lambda^\downarrow) Q_0$ has $\operatorname{diag}(A_0) = d^\downarrow$. Setting $Q := P_\lambda^\top Q_0 P_d \in O(n)$ gives the real symmetric matrix $A := P_d^\top A_0 P_d = Q^\top \operatorname{diag}(\lambda) Q$, which has eigenvalues $\lambda_1, \dots, \lambda_n$ (with multiplicity) and exact ordered diagonal $\operatorname{diag}(A) = P_d^\top d^\downarrow = d$.
