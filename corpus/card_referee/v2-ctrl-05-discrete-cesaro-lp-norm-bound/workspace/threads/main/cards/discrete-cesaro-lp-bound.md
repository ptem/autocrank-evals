+++
title = "Sharp L^p bound for discrete Cesaro averages of nonnegative sequences"
kind = "claim"

[[checks]]
id = "check-discrete-cesaro-lp"
kind = "sanity"
path = "checks/check-discrete-cesaro-lp.py"
description = "Verify pointwise step-6 inequality, telescoping step-7 bound with N*A_N^p/p remainder, final L^p bound across p in {1.05, 1.3, 2.0, 3.7, 8.5} and N in {1, 10, 500, 5000}, plus near-extremal sharpness"
+++

## Statement

Let $p > 1$ be a real number, let $N \ge 1$ be an integer, and let $a_1, \dots, a_N \ge 0$ be nonnegative real numbers. Define the running averages $A_n := \frac{1}{n} \sum_{k=1}^n a_k$ for $1 \le n \le N$.
Then $\sum_{n=1}^N A_n^p \le \left(\frac{p}{p - 1}\right)^p \sum_{n=1}^N a_n^p$.
Moreover, if $(a_n)_{n=1}^\infty$ is a sequence of nonnegative real numbers with $\sum_{n=1}^\infty a_n^p < \infty$, then $\sum_{n=1}^\infty A_n^p$ converges and satisfies $\sum_{n=1}^\infty A_n^p \le \left(\frac{p}{p - 1}\right)^p \sum_{n=1}^\infty a_n^p$.

## Proof

1. First prove Young's inequality: for all real $x, y \ge 0$, $x y^{p-1} \le \frac{1}{p} x^p + \frac{p-1}{p} y^p$. If $x = 0$ or $y = 0$, the left-hand side is $0$ (since $p - 1 > 0$) and the right-hand side is nonnegative. If $x > 0$ and $y > 0$, concavity of $\ln$ on $(0, \infty)$ (since $(\ln t)'' = -t^{-2} < 0$) with weights $\frac{1}{p}, \frac{p-1}{p} \in (0, 1)$ gives $\ln(x y^{p-1}) = \frac{1}{p}\ln(x^p) + \frac{p-1}{p}\ln(y^p) \le \ln\bigl(\frac{1}{p} x^p + \frac{p-1}{p} y^p\bigr)$, and exponentiating establishes the bound.
2. Define $A_0 := 0$. For every $n \in \{1, \dots, N\}$, $n A_n - (n - 1) A_{n-1} = \sum_{k=1}^n a_k - \sum_{k=1}^{n-1} a_k = a_n$ (for $n = 1$, $1 \cdot A_1 - 0 = a_1$).
3. Multiplying by $A_n^{p-1} \ge 0$ gives $a_n A_n^{p-1} = n A_n^p - (n - 1) A_{n-1} A_n^{p-1}$.
4. Applying step 1 with $x = A_{n-1} \ge 0$ and $y = A_n \ge 0$ and multiplying by $n - 1 \ge 0$ yields $(n - 1) A_{n-1} A_n^{p-1} \le \frac{n - 1}{p} A_{n-1}^p + \frac{(n - 1)(p - 1)}{p} A_n^p$.
5. Substituting step 4 into step 3 yields $a_n A_n^{p-1} \ge \left(n - \frac{(n - 1)(p - 1)}{p}\right) A_n^p - \frac{n - 1}{p} A_{n-1}^p$.
6. Simplifying the coefficient of $A_n^p$ gives $n - \frac{(n - 1)(p - 1)}{p} = \frac{np - (np - n - p + 1)}{p} = \frac{p - 1}{p} + \frac{n}{p}$, so $a_n A_n^{p-1} \ge \frac{p - 1}{p} A_n^p + \frac{1}{p}\bigl(n A_n^p - (n - 1) A_{n-1}^p\bigr)$.
7. Summing from $n = 1$ to $N$ telescopes the second term (using $0 \cdot A_0^p = 0$): $\sum_{n=1}^N a_n A_n^{p-1} \ge \frac{p - 1}{p} \sum_{n=1}^N A_n^p + \frac{N}{p} A_N^p \ge \frac{p - 1}{p} \sum_{n=1}^N A_n^p$, since $N A_N^p / p \ge 0$.
8. Set $S_N := \sum_{n=1}^N A_n^p \ge 0$ and $T_N := \sum_{n=1}^N a_n^p \ge 0$. If $S_N = 0$, the target inequality holds immediately.
9. Assume $S_N > 0$; then $T_N > 0$ as well (otherwise every $a_n = 0$, forcing every $A_n = 0$ and $S_N = 0$).
10. Set $u_n := a_n / T_N^{1/p} \ge 0$ and $v_n := A_n / S_N^{1/p} \ge 0$, so $\sum_{n=1}^N u_n^p = \sum_{n=1}^N v_n^p = 1$.
11. Summing step 1 for $(u_n, v_n)$ over $1 \le n \le N$ gives Holder's inequality: $\frac{\sum_{n=1}^N a_n A_n^{p-1}}{T_N^{1/p} S_N^{(p-1)/p}} = \sum_{n=1}^N u_n v_n^{p-1} \le \frac{1}{p}\sum_{n=1}^N u_n^p + \frac{p-1}{p}\sum_{n=1}^N v_n^p = 1$, hence $\sum_{n=1}^N a_n A_n^{p-1} \le T_N^{1/p} S_N^{(p-1)/p}$.
12. Combining steps 7 and 11 yields $\frac{p - 1}{p} S_N \le T_N^{1/p} S_N^{(p-1)/p}$. Dividing by $S_N^{(p-1)/p} > 0$ gives $S_N^{1/p} \le \frac{p}{p - 1} T_N^{1/p}$, and raising both nonnegative sides to the power $p > 1$ yields $S_N \le \left(\frac{p}{p - 1}\right)^p T_N$.
13. For an infinite nonnegative sequence with $T := \sum_{n=1}^\infty a_n^p < \infty$, every partial sum satisfies $S_N \le \left(\frac{p}{p - 1}\right)^p T_N \le \left(\frac{p}{p - 1}\right)^p T$. Because $(S_N)_{N=1}^\infty$ is nondecreasing and bounded above, it converges with $\sum_{n=1}^\infty A_n^p \le \left(\frac{p}{p - 1}\right)^p T$.
