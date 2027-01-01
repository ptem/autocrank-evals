+++
title = "Total-Variation Mixing Under Half-Holding Probabilities"
kind = "claim"
deps = ["main/reversible-kernel-contraction", "main/variational-sep-tv-bound"]
+++

## Statement
Assume in addition that the irreducible reversible kernel $P$ satisfies $P(x, x) \ge \frac{1}{2}$ for every $x \in S$. Then all eigenvalues of $P$ are nonnegative, $0 \le 1 - \gamma < 1$, and for every starting state $x \in S$ and every integer $t \ge 1$,
\[
\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} \le \frac{1}{2} \sqrt{\frac{1 - \pi(x)}{\pi(x)}}\, (1 - \gamma)^t.
\]

## Proof
Define the matrix $\tilde{P} := 2 P - I$. For every $x \in S$, $\tilde{P}(x, x) = 2 P(x, x) - 1 \ge 0$, and for $x \neq y$, $\tilde{P}(x, y) = 2 P(x, y) \ge 0$; each row sum equals $\sum_y (2 P(x, y) - \mathbf{1}_{y=x}) = 2 - 1 = 1$, and for all $x, y \in S$ we have $\pi(x) \tilde{P}(x, y) = 2 \pi(x) P(x, y) - \pi(x) \mathbf{1}_{x=y} = 2 \pi(y) P(y, x) - \pi(y) \mathbf{1}_{y=x} = \pi(y) \tilde{P}(y, x)$. Thus $\tilde{P}$ is a reversible transition kernel with respect to $\pi$. Let $u_1 = \mathbf{1}, u_2, \dots, u_N$ be an orthonormal eigenbasis of $P$ in $(\mathbb{R}^S, \langle \cdot, \cdot \rangle_\pi)$ with $P u_i = \lambda_i u_i$. Then $\tilde{P} u_i = (2\lambda_i - 1) u_i$, so Lemma~\ref{lemma:reversible-kernel-contraction} applied to $\tilde{P}$ gives $|2\lambda_i - 1| \le 1$, hence $\lambda_i \ge 0$ for every $1 \le i \le N$. In particular $0 \le \lambda_i \le \lambda_2 = 1 - \gamma < 1$ for all $2 \le i \le N$ by Lemma~\ref{lemma:variational-sep-tv-bound}(a). Expanding $h_x \in \mathbf{1}^\perp$ as $h_x = \sum_{i=2}^N c_i u_i$ gives $P^t h_x = \sum_{i=2}^N \lambda_i^t c_i u_i$; since $0 \le \lambda_i \le 1 - \gamma$ and $t \ge 1$, we have $0 \le \lambda_i^{2t} \le (1 - \gamma)^{2t}$ for all $2 \le i \le N$, whence
\[
\|P^t h_x\|_{2, \pi}^2 = \sum_{i=2}^N \lambda_i^{2t} c_i^2 \le (1 - \gamma)^{2t} \sum_{i=2}^N c_i^2 = (1 - \gamma)^{2t} \|h_x\|_{2, \pi}^2.
\]
Taking square roots and substituting into Lemma~\ref{lemma:variational-sep-tv-bound}(b) yields $\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} \le \frac{1}{2} \sqrt{\frac{1 - \pi(x)}{\pi(x)}}\, (1 - \gamma)^t$.
