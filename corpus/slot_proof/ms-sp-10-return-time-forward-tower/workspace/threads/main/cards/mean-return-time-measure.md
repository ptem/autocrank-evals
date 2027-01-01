+++
title = "Integral of the First Return Time"
kind = "claim"
deps = ["main/finite-return-ae", "main/preimage-sweep-recursion", "main/tail-sum-integral"]
+++

## Statement
For any measurable set $A \in \mathcal{B}$, $\int_A n_A\,d\mu = \mu\Bigl(\bigcup_{k=0}^{\infty} T^{-k}(A)\Bigr)$.

## Proof
By the preimage sweeping-set recursion and induction on $k$, $\mu(B_k) = \mu(A) - \sum_{m=1}^k \mu(A_m) = \mu(\{x \in A : n_A(x) > k\})$ using $\mu(A_\infty) = 0$. Summing over $k \ge 0$ yields $\mu(\bigcup_{k \ge 0} T^{-k}(A)) = \sum_{k=0}^\infty \mu(B_k) = \sum_{k=0}^\infty \mu(\{x \in A : n_A > k\}) = \int_A n_A\,d\mu$.
