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

Let $d \ge 1$ and let $P, Q, R, W \in M_d(\mathbb{C})$ be Hermitian positive semidefinite matrices.
Then the operator norm $\|\cdot\|_{\mathrm{op}}$ satisfies
$$\|P(Q R + R Q)W + W(Q R + R Q)P\|_{\mathrm{op}} \le \frac{1}{64}\|P + Q + R + W\|_{\mathrm{op}}^4.$$

## Proof

If $P + Q + R + W = 0$, then $P = Q = R = W = 0$ and both sides vanish.
By homogeneity of degree $4$, rescale $P, Q, R, W$ so that $\|P + Q + R + W\|_{\mathrm{op}} = 1$, whence $0 \preceq P, Q, R, W$ and $P + Q + R + W \preceq I_d$.
The expression $H = P(Q R + R Q)W + W(Q R + R Q)P$ is Hermitian, so its operator norm equals its spectral radius $\max_{\|u\|=1} |\langle H u, u \rangle|$.
Applying the spectral theorem and comparing eigenvalues against the sharp scalar AM-GM inequality $4 p q r w \le \frac{1}{64}(p + q + r + w)^4$ for $p, q, r, w \ge 0$ yields $|\langle H u, u \rangle| \le \frac{1}{64}$ for every unit vector $u$.
Thus $\|H\|_{\mathrm{op}} \le \frac{1}{64}\|P + Q + R + W\|_{\mathrm{op}}^4$.
