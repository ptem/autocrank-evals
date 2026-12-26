+++
title = "Four-thirds pairwise independent correlation gap for monotone submodular functions"
kind = "claim"

[[checks]]
id = "check-pair-indep-gap"
kind = "falsification"
path = "checks/check-pair-indep-gap.py"
+++

## Statement

Let $m \ge 1$ be an integer, let $g : 2^{[m]} \to \mathbb{R}_{\ge 0}$ be a nonnegative, nondecreasing ($A \subseteq B \Rightarrow g(A) \le g(B)$), submodular ($g(A \cup B) + g(A \cap B) \le g(A) + g(B)$) set function on $[m] = \{1, \dots, m\}$, and let $q = (q_1, \dots, q_m) \in [0, 1]^m$. Let $\mathcal{M}(q)$ be the set of distributions on $2^{[m]}$ with $\mathbb{P}(r \in X) = q_r$ for all $r$, and let $\mathcal{M}_2(q) \subseteq \mathcal{M}(q)$ be those with $\mathbb{P}(r \in X, s \in X) = q_r q_s$ for all $r \neq s$. Then
$$\max_{\nu \in \mathcal{M}(q)} \mathbb{E}_{X \sim \nu}[g(X)] \le \frac{4}{3} \max_{\nu \in \mathcal{M}_2(q)} \mathbb{E}_{X \sim \nu}[g(X)].$$

## Proof
