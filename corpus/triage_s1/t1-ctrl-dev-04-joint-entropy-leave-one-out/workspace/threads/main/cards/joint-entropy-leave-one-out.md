+++
title = "Leave-one-out marginal entropy upper bound on joint discrete entropy"
kind = "claim"
+++

## Statement

Let $n \ge 2$ be an integer, and let $(X_1, \dots, X_n)$ be a random vector taking values in a finite product set $\mathcal{X}_1 \times \dots \times \mathcal{X}_n$. For each $i \in \{1, \dots, n\}$, let $X_{\setminus i} := (X_1, \dots, X_{i-1}, X_{i+1}, \dots, X_n)$. Defining the discrete entropy of a finite-valued random variable $Z$ by $H(Z) := -\sum_z \mathbb{P}(Z = z)\ln \mathbb{P}(Z = z)$ (with $0 \ln 0 := 0$), we have
$$(n - 1)\, H(X_1, \dots, X_n) \le \sum_{i=1}^n H(X_{\setminus i}).$$

## Proof
