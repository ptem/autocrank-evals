+++
title = "Positive-Remainder Division"
kind = "claim"
deps = []
+++

## Statement
For any integers $m \ge 1$ and $n > m$, there exist unique integers $q \ge 1$ and $r \in \{1, \dots, m\}$ such that $n = qm + r$.

## Proof
Apply ordinary division to $n - 1 = qm + r_0$ with $0 \le r_0 \le m - 1$; since $n > m$, $q \ge 1$, and setting $r = r_0 + 1 \in \{1, \dots, m\}$ gives $n = qm + r$.
