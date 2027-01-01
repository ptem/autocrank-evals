+++
title = "Polydisk supremum bound for polynomials of pairwise commuting contractions"
kind = "claim"
deps = ["operator-norm-polydisk-def"]
+++

## Statement

Using the Euclidean operator norm and polydisk supremum from `operator-norm-polydisk-def`, let $m \ge 1$ and $n \ge 1$ be integers, and let $T_1, \dots, T_m \in \mathbb{C}^{n \times n}$ be pairwise commuting contractions ($T_i T_j = T_j T_i$ and $\|T_i\|_{\mathrm{op}} \le 1$ for all $1 \le i, j \le m$). Then for every complex polynomial $p \in \mathbb{C}[z_1, \dots, z_m]$,
$$\|p(T_1, \dots, T_m)\|_{\mathrm{op}} \le \|p\|_{\infty, \overline{\mathbb{D}}^m}.$$

## Proof
