+++
title = "Stationarity of cluster points under exact cyclic coordinate minimization"
kind = "claim"
+++

## Statement

Let $f : \mathbb{R}^n \to \mathbb{R}$ ($n \ge 3$) be a continuously differentiable ($C^1$) function whose sublevel set $S_0 = \{x \in \mathbb{R}^n : f(x) \le f(x^{(0)})\}$ is compact for a given starting point $x^{(0)} \in \mathbb{R}^n$.
Define the cyclic coordinate minimization sequence $\{x^{(k)}\}_{k \ge 0}$ iteratively: given $x^{(k)} \in \mathbb{R}^n$, set $y^{(k, 0)} = x^{(k)}$, and for $i = 1, \dots, n$ sequentially choose a global 1D minimizer $t_{k, i} \in \arg\min_{t \in \mathbb{R}} f(y^{(k, i-1)} + t e_i)$ and set $y^{(k, i)} = y^{(k, i-1)} + t_{k, i} e_i$ (where $e_1, \dots, e_n$ is the standard basis of $\mathbb{R}^n$), then set $x^{(k+1)} = y^{(k, n)}$.
Then every cluster point $\bar{x}$ of the sequence $\{x^{(k)}\}_{k \ge 0}$ is a stationary point of $f$ (i.e., $\nabla f(\bar{x}) = 0$).

## Proof

1. By construction, each coordinate step cannot increase the objective value, so for every $k \ge 0$:
2. $f(x^{(k+1)}) = f(y^{(k, n)}) \le f(y^{(k, n-1)}) \le \dots \le f(y^{(k, 1)}) \le f(y^{(k, 0)}) = f(x^{(k)}) \le f(x^{(0)})$.
3. Consequently, all intermediate points $y^{(k, i)}$ ($k \ge 0$, $0 \le i \le n$) belong to the compact sublevel set $S_0$.
4. Since $f$ is continuous on the compact set $S_0$, $f$ is bounded below on $S_0$, so the nonincreasing sequence $\{f(x^{(k)})\}$ converges to a finite limit $f^* = \lim_{k \to \infty} f(x^{(k)})$.
5. By the sandwich inequalities in step 2, we also have $\lim_{k \to \infty} f(y^{(k, i)}) = f^*$ for every coordinate index $i \in \{0, 1, \dots, n\}$.
6. Let $\bar{x} \in S_0$ be any cluster point of $\{x^{(k)}\}$, and pick a subsequence $\{x^{(k_j)}\}_{j \ge 1}$ converging to $\bar{x}$.
7. By continuity of $f$, $f(\bar{x}) = \lim_{j \to \infty} f(x^{(k_j)}) = f^*$.
8. We first prove that $\frac{\partial f}{\partial x_1}(\bar{x}) = 0$.
9. For every $j \ge 1$ and every $t \in \mathbb{R}$, the optimality of $y^{(k_j, 1)}$ along $e_1$ gives $f(y^{(k_j, 1)}) \le f(x^{(k_j)} + t e_1)$.
10. Letting $j \to \infty$, step 5 and continuity of $f$ yield $f(\bar{x}) = f^* = \lim_{j \to \infty} f(y^{(k_j, 1)}) \le \lim_{j \to \infty} f(x^{(k_j)} + t e_1) = f(\bar{x} + t e_1)$ for all $t \in \mathbb{R}$.
11. Hence $t = 0$ is a global minimizer of the $C^1$ function $t \mapsto f(\bar{x} + t e_1)$, which implies $\frac{\partial f}{\partial x_1}(\bar{x}) = 0$.
12. Next we verify that $\frac{\partial f}{\partial x_2}(\bar{x}) = 0$.
13. Since $\{y^{(k_j, 1)}\}_{j \ge 1}$ lies in the compact set $S_0$, passing to a further subsequence (still indexed by $k_j$) we may assume $y^{(k_j, 1)} \to \bar{y}^{(1)} \in S_0$.
14. Because $y^{(k_j, 1)} = x^{(k_j)} + t_{k_j, 1} e_1$ and $x^{(k_j)} \to \bar{x}$, the scalar sequence $\{t_{k_j, 1}\}$ converges to some $\bar{t}_1 \in \mathbb{R}$ with $\bar{y}^{(1)} = \bar{x} + \bar{t}_1 e_1$.
15. By step 5 and continuity of $f$, $f(\bar{y}^{(1)}) = \lim_{j \to \infty} f(y^{(k_j, 1)}) = f^* = f(\bar{x})$.
16. Moreover, step 10 shows that $t = 0$ minimizes $t \mapsto f(\bar{x} + t e_1)$ with minimum value $f(\bar{x})$, and since $f(\bar{x} + \bar{t}_1 e_1) = f(\bar{x})$ while $f(y^{(k_j, 1)}) \le f(x^{(k_j)})$, the step length along $e_1$ vanishes in the limit: $\bar{t}_1 = 0$, so $\bar{y}^{(1)} = \bar{x}$.
17. For every $j \ge 1$ and every $t \in \mathbb{R}$, optimality of $y^{(k_j, 2)}$ along $e_2$ gives $f(y^{(k_j, 2)}) \le f(y^{(k_j, 1)} + t e_2)$.
18. Letting $j \to \infty$ and using $\lim_{j \to \infty} f(y^{(k_j, 2)}) = f^* = f(\bar{x})$ together with $y^{(k_j, 1)} \to \bar{x}$ yields $f(\bar{x}) \le f(\bar{x} + t e_2)$ for all $t \in \mathbb{R}$.
19. Therefore $t = 0$ minimizes $t \mapsto f(\bar{x} + t e_2)$, giving $\frac{\partial f}{\partial x_2}(\bar{x}) = 0$.
20. Repeating the same compactness-and-limit induction for $i = 3, \dots, n$, we obtain $y^{(k_j, i-1)} \to \bar{x}$ and $f(\bar{x}) \le f(\bar{x} + t e_i)$ for all $t \in \mathbb{R}$.
21. Thus $\frac{\partial f}{\partial x_i}(\bar{x}) = 0$ for every $i = 1, \dots, n$, so $\nabla f(\bar{x}) = 0$.
