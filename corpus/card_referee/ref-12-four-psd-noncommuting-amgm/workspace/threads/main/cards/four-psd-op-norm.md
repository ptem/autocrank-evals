+++
title = "Operator-norm arithmetic-geometric mean inequality for four positive semidefinite matrices"
kind = "claim"

[[checks]]
id = "check-four-psd-amgm"
kind = "falsification"
path = "checks/check-four-psd-amgm.py"
description = "Check the four-matrix symmetrized AM-GM operator-norm inequality on PSD quadruples"
+++

## Statement

Let $n \ge 1$ and let $A, B, C, D \in M_n(\mathbb{C})$ be Hermitian positive semidefinite matrices.
Then the operator norm $\|\cdot\|_{\mathrm{op}}$ satisfies
$$\|A(BC + CB)D + D(BC + CB)A\|_{\mathrm{op}} \le \frac{1}{64}\|A + B + C + D\|_{\mathrm{op}}^4.$$

## Proof

If $A + B + C + D = 0$, then $A = B = C = D = 0$ and both sides vanish.
By homogeneity of degree $4$, rescale $A, B, C, D$ so that $\|A + B + C + D\|_{\mathrm{op}} = 1$, whence $0 \preceq A, B, C, D$ and $A + B + C + D \preceq I_n$.
The expression $S = A(BC + CB)D + D(BC + CB)A$ is Hermitian, so its operator norm equals its spectral radius $\max_{\|v\|=1} |\langle S v, v \rangle|$.
Applying the spectral theorem and comparing eigenvalues against the sharp scalar AM-GM inequality $4abcd \le \frac{1}{64}(a + b + c + d)^4$ for $a, b, c, d \ge 0$ yields $|\langle S v, v \rangle| \le \frac{1}{64}$ for every unit vector $v$.
Thus $\|S\|_{\mathrm{op}} \le \frac{1}{64}\|A + B + C + D\|_{\mathrm{op}}^4$.
