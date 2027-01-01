+++
title = "Weak majorization subadditivity of nonnegative concave functions on PSD sums"
kind = "claim"
deps = ["psd-functional-calculus-top-eigs"]
+++

## Statement

Using the functional calculus and ordered eigenvalues from `psd-functional-calculus-top-eigs`, for every integer $n \ge 1$, every concave function $f : [0, \infty) \to [0, \infty)$ (meaning $f((1 - t) u + t v) \ge (1 - t) f(u) + t f(v)$ for all $u, v \ge 0$ and $t \in [0, 1]$; $f$ is not assumed operator concave or differentiable), all $n \times n$ complex self-adjoint positive semidefinite matrices $A, B \in \mathbb{C}^{n \times n}$, and every integer $k \in \{1, \dots, n\}$,
$$\sum_{j=1}^k \lambda_j\big(f(A + B)\big) \le \sum_{j=1}^k \lambda_j\big(f(A) + f(B)\big).$$

## Proof
