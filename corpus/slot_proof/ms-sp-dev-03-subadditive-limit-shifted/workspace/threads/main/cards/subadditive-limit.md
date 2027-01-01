+++
title = "Convergence of Subadditive Averages"
kind = "claim"
deps = ["main/subadditive-iteration", "main/euclid-positive-rem"]
+++

## Statement
Let $(a_n)_{n \ge 1}$ be a real sequence such that $a_{u+v} \le a_u + a_v$ for all $u, v \ge 1$. Then $\lim_{n \to \infty} \frac{a_n}{n}$ exists in $[-\infty, \infty)$ and equals $L := \inf_{m \ge 1} \frac{a_m}{m}$.

## Proof
Set $a_0 := 0$. For fixed $m \ge 1$ and every $n \ge 1$, write $n = qm + r$ with $q \ge 0$ and $0 \le r < m$. Subadditivity yields $a_n \le q a_m + a_r$, so $a_n/n \le (qm/n)(a_m/m) + \max_{0 \le r < m}|a_r|/n$. Letting $n \to \infty$ gives $\limsup a_n/n \le a_m/m$, and taking the infimum over $m$ yields $\limsup a_n/n \le L \le \liminf a_n/n$.
