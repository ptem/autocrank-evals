+++
title = "Total-Variation Mixing Under Positive Holding Probabilities"
kind = "claim"
deps = ["main/reversible-kernel-contraction", "main/variational-sep-tv-bound"]
+++

## Statement
Assume in addition that the irreducible reversible kernel $P$ has strictly positive holding probabilities $P(x, x) > 0$ for every $x \in S$. Then for every starting state $x \in S$ and every integer $t \ge 1$,
\[
\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} \le \frac{1}{2} \sqrt{\frac{1 - \pi(x)}{\pi(x)}}\, (1 - \gamma)^t.
\]

## Proof
Let $u_1 = \mathbf{1}, u_2, \dots, u_N$ be an orthonormal eigenbasis of $P$ in $(\mathbb{R}^S, \langle \cdot, \cdot \rangle_\pi)$ with eigenvalues $1 = \lambda_1 > \lambda_2 \ge \dots \ge \lambda_N \ge -1$. First observe that the holding assumption $P(x, x) > 0$ rules out the eigenvalue $-1$: for any nonzero $f \in \mathbb{R}^S$,
\[
\langle (I + P) f, f \rangle_\pi = 2 \sum_{x \in S} \pi(x) P(x, x) f(x)^2 + \frac{1}{2} \sum_{x \neq y} \pi(x) P(x, y) \bigl(f(x) + f(y)\bigr)^2 > 0,
\]
so $\lambda_N > -1$ and every eigenvalue satisfies $-1 < \lambda_i \le 1 - \gamma$ for $2 \le i \le N$ by Lemma~\ref{lemma:variational-sep-tv-bound}(a). Expanding $h_x \in \mathbf{1}^\perp$ as $h_x = \sum_{i=2}^N c_i u_i$ gives $P^t h_x = \sum_{i=2}^N \lambda_i^t c_i u_i$, so
\[
\|P^t h_x\|_{2, \pi}^2 = \sum_{i=2}^N \lambda_i^{2t} c_i^2 \le (1 - \gamma)^{2t} \sum_{i=2}^N c_i^2 = (1 - \gamma)^{2t} \|h_x\|_{2, \pi}^2.
\]
Taking square roots and substituting into Lemma~\ref{lemma:variational-sep-tv-bound}(b) yields $\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} \le \frac{1}{2} \sqrt{\frac{1 - \pi(x)}{\pi(x)}}\, (1 - \gamma)^t$.
