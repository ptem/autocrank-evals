+++
title = "Sharp quadratic total-variation lower bound for finite-alphabet relative entropy"
kind = "claim"
+++

## Statement

Let $\mathcal{X}$ be a nonempty finite set, and let $P, Q : \mathcal{X} \to [0, 1]$ be probability distributions ($\sum_{x \in \mathcal{X}} P(x) = \sum_{x \in \mathcal{X}} Q(x) = 1$) such that $Q(x) = 0$ implies $P(x) = 0$ for all $x \in \mathcal{X}$. Define the relative entropy $D(P \| Q) := \sum_{x \in \mathcal{X} : P(x) > 0} P(x) \ln\!\frac{P(x)}{Q(x)}$ and the $\ell^1$ distance $\|P - Q\|_1 := \sum_{x \in \mathcal{X}} |P(x) - Q(x)|$. Then $D(P \| Q) \ge \frac{1}{2} \|P - Q\|_1^2$.

## Proof

1. First observe that for every $t > 0$, $\ln(1/t) \ge 1 - t$, so multiplying by $P(x) > 0$ at $t = Q(x)/P(x)$ gives $P(x) \ln\!\frac{P(x)}{Q(x)} \ge P(x) - Q(x)$, and summing over $\mathcal{X}$ gives $D(P \| Q) \ge 0$.
2. In particular, if $P = Q$, then $\|P - Q\|_1 = 0$ and the inequality holds trivially.
3. For a sharper pointwise estimate, note that for all $p \ge 0$ and $q > 0$ (with $0 \ln 0 := 0$), one can verify $p \ln\!\frac{p}{q} - (p - q) \ge \frac{(p - q)^2}{2 \max(p, q)}$ by checking the derivative in $p$ at fixed $q$.
4. Summing step 3 over all $x \in \mathcal{X}$ with $Q(x) > 0$ and applying the Cauchy-Schwarz inequality yields $\|P - Q\|_1^2 \le \left(\sum_{Q(x) > 0} \frac{(P(x) - Q(x))^2}{\max(P(x), Q(x))}\right)\left(\sum_{Q(x) > 0} \max(P(x), Q(x))\right) \le 2 D(P \| Q) \cdot \left(1 + \frac{1}{2}\|P - Q\|_1\right)$.
5. Rearranging step 4 only yields $D(P \| Q) \ge \frac{\|P - Q\|_1^2}{2 + \|P - Q\|_1}$, which is strictly weaker than the target constant $\frac{1}{2} \|P - Q\|_1^2$ whenever $P \neq Q$.
6. Closing this gap to establish the sharp bound $D(P \| Q) \ge \frac{1}{2} \|P - Q\|_1^2$ without losing the factor $(1 + \frac{1}{2}\|P - Q\|_1)^{-1}$ remains to be completed.
