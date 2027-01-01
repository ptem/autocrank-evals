+++
title = "Log-concavity of element position counts in linear extensions of a finite poset"
kind = "claim"
deps = ["poset-linear-extension-def"]
+++

## Statement

Using the linear-extension position counts $N_k(x)$ from `poset-linear-extension-def`, for every finite partially ordered set $(P, \le_P)$ with $n = |P| \ge 3$ elements, every element $x \in P$, and every integer $k \in \{2, \dots, n - 1\}$, the sequence $(N_1(x), \dots, N_n(x))$ is log-concave:
$$N_k(x)^2 \ge N_{k-1}(x)\, N_{k+1}(x).$$

## Proof
