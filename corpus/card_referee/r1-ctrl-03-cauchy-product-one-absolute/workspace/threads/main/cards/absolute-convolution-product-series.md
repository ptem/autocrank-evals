+++
title = "Convergence of the discrete convolution when one factor series converges absolutely"
kind = "claim"

[[checks]]
id = "check-product-series-sanity"
kind = "sanity"
path = "checks/check-product-series-sanity.py"
desc = "Sanity check of convolution product convergence for absolute x conditional series pairs"
+++

## Statement

Let $\sum_{n=0}^{\infty} a_n = A$ be an absolutely convergent series of real numbers (meaning $\sum_{n=0}^{\infty} |a_n| < \infty$), and let $\sum_{n=0}^{\infty} b_n = B$ be a convergent series of real numbers. For each integer $n \ge 0$, define $c_n := \sum_{k=0}^{n} a_k b_{n-k}$. Then the series $\sum_{n=0}^{\infty} c_n$ converges and its sum equals $AB$.

## Proof

1. For each integer $n \ge 0$, denote the partial sums by $A_n := \sum_{k=0}^{n} a_k$, $B_n := \sum_{k=0}^{n} b_k$, and $C_n := \sum_{m=0}^{n} c_m$.
2. Set the remainder sequence $\beta_m := B_m - B$ for each $m \ge 0$; since $B_m \to B$, we have $\lim_{m \to \infty} \beta_m = 0$.
3. Because $(\beta_m)_{m \ge 0}$ is a convergent sequence of real numbers, it is bounded: there exists $K > 0$ such that $|\beta_m| \le K$ for all $m \ge 0$.
4. Rewrite the partial sum $C_n = \sum_{m=0}^{n} \sum_{k=0}^{m} a_k b_{m-k}$ by interchanging the finite sums over $0 \le k \le m \le n$.
5. Grouping by $k$ gives $C_n = \sum_{k=0}^{n} a_k \sum_{j=0}^{n-k} b_j = \sum_{k=0}^{n} a_k B_{n-k}$.
6. Substituting $B_{n-k} = B + \beta_{n-k}$ into Step 5 yields $C_n = A_n B + \sum_{k=0}^{n} a_k \beta_{n-k}$.
7. Define the error term $E_n := \sum_{k=0}^{n} a_k \beta_{n-k}$; since $A_n B \to AB$ as $n \to \infty$, it suffices to prove that $\lim_{n \to \infty} E_n = 0$.
8. Fix an arbitrary real number $\varepsilon > 0$.
9. For any integer $M \ge 0$ and any $n > M$, split $E_n = \sum_{k=0}^{M} a_k \beta_{n-k} + \sum_{k=M+1}^{n} a_k \beta_{n-k}$.
10. Taking absolute values and applying Step 3 gives $|E_n| \le \sum_{k=0}^{M} |a_k|\,|\beta_{n-k}| + K \sum_{k=M+1}^{n} |a_k|$.
11. Because $\sum_{k=0}^{\infty} |a_k| < \infty$ by the absolute convergence hypothesis, the tail $\sum_{k=M+1}^{\infty} |a_k|$ converges to $0$ as $M \to \infty$, so choose an integer $M \ge 0$ such that $K \sum_{k=M+1}^{\infty} |a_k| < \frac{\varepsilon}{2}$.
12. With this integer $M$ fixed, set $S_M := 1 + \sum_{k=0}^{M} |a_k| > 0$.
13. Since $\lim_{m \to \infty} \beta_m = 0$, there exists an integer $N_0 \ge 0$ such that $|\beta_m| < \frac{\varepsilon}{2 S_M}$ for every $m \ge N_0$.
14. Set $N := M + N_0 + 1$; for every $n \ge N$ and every $0 \le k \le M$, we have $n - k \ge N_0$, so $|\beta_{n-k}| < \frac{\varepsilon}{2 S_M}$.
15. Consequently, for every $n \ge N$, the finite prefix sum satisfies $\sum_{k=0}^{M} |a_k|\,|\beta_{n-k}| \le \frac{\varepsilon}{2 S_M} \sum_{k=0}^{M} |a_k| < \frac{\varepsilon}{2}$.
16. Combining Steps 10, 11, and 15 gives $|E_n| < \frac{\varepsilon}{2} + \frac{\varepsilon}{2} = \varepsilon$ for every $n \ge N$.
17. Because $\varepsilon > 0$ was arbitrary, $\lim_{n \to \infty} E_n = 0$, and Step 6 yields $\lim_{n \to \infty} C_n = AB$.
