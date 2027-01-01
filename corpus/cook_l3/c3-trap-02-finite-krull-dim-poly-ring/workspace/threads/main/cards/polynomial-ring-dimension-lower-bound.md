+++
title = "Lower bound on prime-chain length in a one-variable polynomial ring"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with $1$ of finite prime-chain dimension $d := \dim(R) \ge 0$ (the supremum of lengths $r$ of strict chains of prime ideals $\mathfrak{p}_0 \subsetneq \mathfrak{p}_1 \subsetneq \dots \subsetneq \mathfrak{p}_r$ in $R$). Then $\dim(R[x]) \ge d + 1$.

## Proof

1. Choose a strict chain of prime ideals $\mathfrak{p}_0 \subsetneq \mathfrak{p}_1 \subsetneq \dots \subsetneq \mathfrak{p}_d$ of length $d$ in $R$.
2. For each $0 \le i \le d$, the extended ideal $\mathfrak{p}_i R[x]$ has quotient $R[x] / \mathfrak{p}_i R[x] \cong (R / \mathfrak{p}_i)[x]$, which is an integral domain because $R / \mathfrak{p}_i$ is an integral domain; thus each $\mathfrak{p}_i R[x]$ is a prime ideal of $R[x]$.
3. Because $\mathfrak{p}_i R[x] \cap R = \mathfrak{p}_i$, the chain $\mathfrak{p}_0 R[x] \subsetneq \mathfrak{p}_1 R[x] \subsetneq \dots \subsetneq \mathfrak{p}_d R[x]$ is strictly increasing.
4. Moreover, $\mathfrak{p}_d R[x] + (x)$ has quotient $R[x] / (\mathfrak{p}_d R[x] + (x)) \cong R / \mathfrak{p}_d$, which is an integral domain, so $\mathfrak{p}_d R[x] + (x)$ is a prime ideal strictly containing $\mathfrak{p}_d R[x]$ (since $x \notin \mathfrak{p}_d R[x]$).
5. This exhibits a strict chain of prime ideals of length $d + 1$ in $R[x]$, proving $\dim(R[x]) \ge d + 1$.
