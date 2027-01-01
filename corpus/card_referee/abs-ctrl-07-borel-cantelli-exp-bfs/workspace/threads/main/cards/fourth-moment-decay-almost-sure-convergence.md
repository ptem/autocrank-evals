+++
title = "Almost sure convergence from summable tail probabilities and quadratic fourth-moment decay"
kind = "claim"
sources = ["ref-pr#tail-summability", "ref-aux#bg-measure", "ref-aux#independence-notes"]
+++

## Statement

Let $(X_n)_{n \ge 1}$ be a sequence of real-valued random variables on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$.
(a) If $\sum_{n=1}^\infty \mathbb{P}(|X_n| > \varepsilon) < \infty$ for every $\varepsilon > 0$, then $X_n \to 0$ almost surely as $n \to \infty$.
(b) In particular, if there exists a constant $C > 0$ such that $\mathbb{E}[X_n^4] \le C / n^2$ for all $n \ge 1$, then $X_n \to 0$ almost surely.

## Proof

1. For part (a), define for each pair of positive integers $n, k \ge 1$ the event $E_{n, k} := \{\omega \in \Omega : |X_n(\omega)| > 1/k\} \in \mathcal{F}$.
2. A sample point $\omega \in \Omega$ satisfies $X_n(\omega) \to 0$ if and only if for every integer $k \ge 1$ there exists $m \ge 1$ such that $|X_n(\omega)| \le 1/k$ for all $n \ge m$. Taking complements gives
   $$\{\omega \in \Omega : X_n(\omega) \not\to 0\} = \bigcup_{k=1}^\infty \bigcap_{m=1}^\infty \bigcup_{n=m}^\infty E_{n, k} = \bigcup_{k=1}^\infty \limsup_{n \to \infty} E_{n, k}.$$
3. Fix any integer $k \ge 1$. Applying the hypothesis of (a) with $\varepsilon = 1/k > 0$ yields $\sum_{n=1}^\infty \mathbb{P}(E_{n, k}) < \infty$. By Lemma 1.1 of `ref-pr#tail-summability`, it follows that $\mathbb{P}(\limsup_{n \to \infty} E_{n, k}) = 0$.
4. By countable subadditivity of $\mathbb{P}$,
   $$0 \le \mathbb{P}(X_n \not\to 0) \le \sum_{k=1}^\infty \mathbb{P}(\limsup_{n \to \infty} E_{n, k}) = 0,$$
   so $\mathbb{P}(X_n \to 0) = 1$, proving part (a).
5. For part (b), fix any $\varepsilon > 0$ and any $n \ge 1$. Since $X_n^4 \ge \varepsilon^4 \mathbf{1}_{\{|X_n| > \varepsilon\}}$ pointwise, taking expectations yields $\mathbb{P}(|X_n| > \varepsilon) \le \varepsilon^{-4} \mathbb{E}[X_n^4] \le C \varepsilon^{-4} n^{-2}$.
6. Since $n^{-2} \le \frac{1}{n(n - 1)} = \frac{1}{n - 1} - \frac{1}{n}$ for every $n \ge 2$, telescoping gives $\sum_{n=1}^\infty n^{-2} \le 1 + \sum_{n=2}^\infty \left(\frac{1}{n - 1} - \frac{1}{n}\right) = 2 < \infty$. Thus $\sum_{n=1}^\infty \mathbb{P}(|X_n| > \varepsilon) \le 2 C \varepsilon^{-4} < \infty$ for every $\varepsilon > 0$, so part (a) implies $X_n \to 0$ almost surely.
