+++
title = "Cyclicity of Groups of Order $pq$"
kind = "claim"
deps = ["main/prime-subgroup-count", "main/normal-direct-product"]
+++

## Statement
Let $p < q$ be prime numbers such that $q \not\equiv 1 \pmod{p}$. Then every group $G$ of order $pq$ is cyclic.

## Proof
By the prime-subgroup count, $n_q \mid p$ and $n_q \equiv 1 \pmod q$. Since $p < q$, $n_q = p$ is impossible, so $n_q = 1$ and the unique subgroup $Q$ of order $q$ is normal. Similarly $n_p \mid q$ and $n_p \equiv 1 \pmod p$; since $q \not\equiv 1 \pmod p$, $n_p = q$ is ruled out, forcing $n_p = 1$ and normality of the unique subgroup $P$ of order $p$. Since $P \cap Q = \{1\}$ and $|P||Q| = pq$, $G \cong P \times Q \cong C_p \times C_q \cong C_{pq}$.
