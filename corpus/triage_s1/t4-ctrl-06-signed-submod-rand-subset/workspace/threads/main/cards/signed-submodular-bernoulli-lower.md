+++
title = "Four-corner lower bound on random-subset expectations of signed submodular functions"
kind = "claim"

[[checks]]
id = "check-signed-submod-bernoulli"
kind = "falsification"
path = "checks/check-signed-submod-bernoulli.py"
+++

## Statement

Let $V$ be a finite set, and let $f : 2^V \to \mathbb{R}$ be any real-valued submodular set function, meaning $f(A) + f(B) \ge f(A \cup B) + f(A \cap B)$ for all $A, B \subseteq V$ ($f$ is not assumed nonnegative, monotone, symmetric, or normalized at $\emptyset$). Let $p \in [0, 1]$, and let $R_p \subseteq V$ be the random subset obtained by including each element of $V$ independently with probability $p$. Then for every subset $S \subseteq V$,
$$\mathbb{E}\big[f(R_p)\big] \ge (1 - p)^2 f(\emptyset) + p(1 - p)\big(f(S) + f(V \setminus S)\big) + p^2 f(V).$$

## Proof
