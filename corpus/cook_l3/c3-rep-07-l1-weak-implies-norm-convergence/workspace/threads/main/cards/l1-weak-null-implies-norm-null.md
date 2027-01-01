+++
title = "Weak null sequences in l^1 converge to zero in norm"
kind = "claim"
+++

## Statement

Let $(x^{(n)})_{n=1}^\infty$ be a sequence in $\ell^1(\mathbb{N}, \mathbb{R})$ (so $\sum_{k=1}^\infty |x_k^{(n)}| < \infty$ for each $n$) such that $\lim_{n \to \infty} \sum_{k=1}^\infty y_k x_k^{(n)} = 0$ for every bounded real sequence $y = (y_k)_{k=1}^\infty \in \ell^\infty(\mathbb{N}, \mathbb{R})$. Then $\lim_{n \to \infty} \sum_{k=1}^\infty |x_k^{(n)}| = 0$.

## Proof

1. For each fixed coordinate index $k \in \mathbb{N}$, testing the hypothesis against the unit basis sequence $e^{(k)} \in \ell^\infty(\mathbb{N}, \mathbb{R})$ ($1$ in position $k$ and $0$ elsewhere) yields $\lim_{n \to \infty} x_k^{(n)} = 0$.
2. Consequently, for every fixed cutoff $N \ge 1$, the finite head sum converges to zero: $\lim_{n \to \infty} \sum_{k=1}^N |x_k^{(n)}| = 0$.
3. Notice that to conclude $\lim_{n \to \infty} \sum_{k=1}^\infty |x_k^{(n)}| = 0$, it would suffice to show that the tails decay uniformly in $n$, i.e., $\lim_{N \to \infty} \sup_{n \ge 1} \sum_{k > N} |x_k^{(n)}| = 0$.
4. However, coordinatewise convergence to zero and boundedness of $\sup_n \|x^{(n)}\|_1$ do not by themselves imply uniform tail decay (for instance the standard basis sequence $e^{(n)}$ has unit tail mass escaping to infinity), so proving norm convergence to zero using the full class of bounded test sequences $y \in \ell^\infty(\mathbb{N}, \mathbb{R})$ remains to be completed.
