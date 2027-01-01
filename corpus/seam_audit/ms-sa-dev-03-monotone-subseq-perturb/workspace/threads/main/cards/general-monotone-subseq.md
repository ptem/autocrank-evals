+++
title = "Monotone Subsequences With Repeated Values"
kind = "claim"
deps = ["main/distinct-monotone-subseq"]
+++

## Statement
Let $r, s \ge 1$ be integers, and let $x_1, x_2, \dots, x_{rs+1}$ be arbitrary real numbers (not necessarily distinct). Then the sequence contains either a nondecreasing subsequence of length $r + 1$ or a strictly decreasing subsequence of length $s + 1$.

## Proof
Set $N := rs + 1$. If all values $x_1, \dots, x_N$ are equal, set $\varepsilon := 1$; otherwise let $g := \min\{|x_a - x_b| : 1 \le a, b \le N,\; x_a \neq x_b\} > 0$ and choose $\varepsilon > 0$ satisfying $N \varepsilon < g$. Define $y_k := x_k + k \varepsilon$ for $1 \le k \le N$. We verify first that $y_1, \dots, y_N$ are pairwise distinct: for any $1 \le j < k \le N$, if $x_j = x_k$ then $y_k - y_j = (k - j)\varepsilon > 0$, while if $x_j \neq x_k$ then $|y_k - y_j| \ge |x_k - x_j| - (k - j)\varepsilon > g - N\varepsilon > 0$. Moreover, for $1 \le j < k \le N$: if $y_j < y_k$, we cannot have $x_j > x_k$ (for that would give $y_j - y_k = (x_j - x_k) - (k - j)\varepsilon \ge g - N\varepsilon > 0$), so $x_j \le x_k$; and if $y_j > y_k$, we cannot have $x_j \le x_k$ (for that would give $y_k - y_j = (x_k - x_j) + (k - j)\varepsilon > 0$), so $x_j > x_k$. Applying Lemma~\ref{lemma:distinct-monotone-subseq} to the distinct sequence $y_1, \dots, y_N$ yields either indices $k_1 < \dots < k_{r+1}$ with $y_{k_1} < \dots < y_{k_{r+1}}$ (hence $x_{k_1} \le \dots \le x_{k_{r+1}}$) or indices $\ell_1 < \dots < \ell_{s+1}$ with $y_{\ell_1} > \dots > y_{\ell_{s+1}}$ (hence $x_{\ell_1} > \dots > x_{\ell_{s+1}}$).
