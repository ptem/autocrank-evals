+++
title = "Strong L^1 convergence from nonnegative weak convergence and norm convergence"
kind = "claim"
+++

## Statement

Let $(f_n)_{n=1}^\infty$ and $f$ be nonnegative measurable functions in $L^1([0, 1])$ such that $f_n \rightharpoonup f$ weakly in $L^1([0, 1])$ (meaning $\int_0^1 f_n(x) g(x)\,dx \to \int_0^1 f(x) g(x)\,dx$ for every $g \in L^\infty([0, 1])$) and $\|f_n\|_{L^1([0, 1])} \to \|f\|_{L^1([0, 1])}$. Then $\|f_n - f\|_{L^1([0, 1])} \to 0$.

## Proof

1. For every $x \in [0, 1]$ and $n \ge 1$, write the pointwise identity $|f_n(x) - f(x)| = f_n(x) - f(x) + 2 (f(x) - f_n(x))_+$, where $u_+ := \max(u, 0)$.
2. Integrating both sides over $[0, 1]$ gives $\|f_n - f\|_{L^1} = \int_0^1 f_n(x)\,dx - \int_0^1 f(x)\,dx + 2 \int_0^1 (f(x) - f_n(x))_+\,dx$.
3. Because $f_n \ge 0$ and $f \ge 0$, we have $\int_0^1 f_n\,dx = \|f_n\|_{L^1} \to \|f\|_{L^1} = \int_0^1 f\,dx$, so the first difference $\int_0^1 f_n\,dx - \int_0^1 f\,dx \to 0$ as $n \to \infty$.
4. Thus it suffices to show $\int_0^1 (f(x) - f_n(x))_+\,dx \to 0$ as $n \to \infty$.
5. Notice that because $f_n \ge 0$ and $f \ge 0$, the nonnegative functions $h_n := (f - f_n)_+$ satisfy the uniform integrable bound $0 \le h_n(x) \le f(x)$ for every $x \in [0, 1]$ and every $n \ge 1$.
6. Because $f - f_n \rightharpoonup 0$ weakly in $L^1([0, 1])$ and the positive-part map $u \mapsto u_+$ is continuous and $1$-Lipschitz on $\mathbb{R}$, the uniformly dominated sequence $h_n = (f - f_n)_+$ converges weakly to $0$ in $L^1([0, 1])$.
7. Testing $h_n \rightharpoonup 0$ against the constant function $g \equiv 1 \in L^\infty([0, 1])$ yields $\int_0^1 (f(x) - f_n(x))_+\,dx \to 0$.
8. Substituting steps 3 and 7 into step 2 yields $\|f_n - f\|_{L^1([0, 1])} \to 0$.
