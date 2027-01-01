+++
title = "Orthogonal-sum spectral-norm bound for unitary upper-triangular decompositions"
kind = "claim"

[[checks]]
id = "check-triangular-norm-bound"
kind = "sanity"
path = "checks/check-triangular-norm-bound.py"
+++

## Statement

Let $A \in \mathbb{C}^{n \times n}$ ($n \ge 2$) be a complex square matrix, and let $U^* A U = D + N$ be a unitary upper-triangularization of $A$, where $U \in U(n)$ is unitary, $D = \operatorname{diag}(\lambda_1, \dots, \lambda_n)$ holds the eigenvalues of $A$, and $N$ is strictly upper triangular. Then the Euclidean operator norm $\|\cdot\|_2$ and spectral radius $\rho(A) = \max_i |\lambda_i|$ satisfy
$$\|A\|_2^2 \le \rho(A)^2 + \|N\|_2^2.$$

## Proof

1. Because the Euclidean operator norm is unitarily invariant, $\|A\|_2^2 = \|U^* A U\|_2^2 = \|D + N\|_2^2$.
2. Expand the Hermitian product $(D + N)^* (D + N) = D^* D + N^* N + D^* N + N^* D$. For any unit vector $x \in \mathbb{C}^n$ ($\|x\|_2 = 1$), we have
   $$\|(D + N) x\|_2^2 = x^* D^* D x + x^* N^* N x + 2 \operatorname{Re}(x^* D^* N x).$$
3. Notice that $D$ is diagonal while $N$ is strictly upper triangular, so $D$ and $N$ have completely disjoint nonzero entry supports and are orthogonal in the matrix inner product: $\operatorname{tr}(D^* N) = 0$. Consequently, the Hermitian cross-term $D^* N + N^* D$ vanishes on quadratic forms, leaving $\|(D + N) x\|_2^2 = \|D x\|_2^2 + \|N x\|_2^2$ for all unit vectors $x$.
4. Taking the supremum over all unit vectors $x \in \mathbb{C}^n$ and noting that $\|D\|_2 = \max_{1 \le i \le n} |\lambda_i| = \rho(A)$ gives
   $$\|A\|_2^2 = \sup_{\|x\|_2 = 1} (\|D x\|_2^2 + \|N x\|_2^2) \le \|D\|_2^2 + \|N\|_2^2 = \rho(A)^2 + \|N\|_2^2.$$
