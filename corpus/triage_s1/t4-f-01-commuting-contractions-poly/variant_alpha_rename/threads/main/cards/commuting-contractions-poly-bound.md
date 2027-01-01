+++
title = "Polydisk supremum bound for polynomials of pairwise commuting contractions"
kind = "claim"
deps = ["operator-norm-polydisk-def"]
+++

## Statement

Using the Euclidean operator norm and polydisk supremum from `operator-norm-polydisk-def`, let $r \ge 1$ and $d \ge 1$ be integers, and let $S_1, \dots, S_r \in \mathbb{C}^{d \times d}$ be pairwise commuting contractions ($S_a S_b = S_b S_a$ and $\|S_a\|_{\mathrm{op}} \le 1$ for all $1 \le a, b \le r$). Then for every complex polynomial $q \in \mathbb{C}[w_1, \dots, w_r]$,
$$\|q(S_1, \dots, S_r)\|_{\mathrm{op}} \le \|q\|_{\infty, \overline{\mathbb{D}}^r}.$$

## Proof
