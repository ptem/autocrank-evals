+++
title = "Irrationality of pi via iterated-derivative polynomial integrals"
kind = "claim"
+++

## Statement

The real number $\pi$ is irrational.

## Proof

Suppose for contradiction that $\pi = a / b$ for positive integers $a$ and $b$.
For any integer $n \ge 1$, define $f(x) = \frac{x^n(a - b x)^n}{n!}$ (a polynomial of degree $2n$) and $F(x) = \sum_{j=0}^n (-1)^j f^{(2j)}(x)$.
Since $f^{(2n+2)} \equiv 0$, differentiating twice and reindexing $k = j + 1$ gives $F''(x) = \sum_{k=1}^n (-1)^{k-1} f^{(2k)}(x) = f(x) - F(x)$, so $F''(x) + F(x) = f(x)$.
Consequently $\frac{d}{dx}(F'(x) \sin x - F(x) \cos x) = (F''(x) + F(x)) \sin x = f(x) \sin x$, and the fundamental theorem of calculus yields $I_n := \int_0^\pi f(x) \sin x\,dx = F(\pi) + F(0)$.
Expanding $x^n(a - b x)^n = \sum_{m=n}^{2n} c_m x^m$ with $c_m \in \mathbb{Z}$ gives $f^{(k)}(0) = 0$ for $k < n$ or $k > 2n$, and $f^{(k)}(0) = \frac{k!}{n!} c_k \in \mathbb{Z}$ for $n \le k \le 2n$; hence $F(0) \in \mathbb{Z}$.
Because $f(\pi - x) = f(a/b - x) = f(x)$, differentiating $k$ times gives $f^{(k)}(\pi) = (-1)^k f^{(k)}(0) \in \mathbb{Z}$, so $F(\pi) \in \mathbb{Z}$ and thus $I_n \in \mathbb{Z}$.
On $(0, \pi)$, $x > 0$, $a - b x > 0$, and $\sin x > 0$, so $I_n > 0$; meanwhile $0 \le f(x)\sin x \le \frac{(\pi a)^n}{n!}$ on $[0, \pi]$ gives $0 < I_n \le \frac{\pi (\pi a)^n}{n!}$.
Because $\lim_{n \to \infty} \frac{(\pi a)^n}{n!} = 0$ (each step beyond $n > 2\pi a$ multiplies the ratio by less than $1/2$), choosing $n$ large enough gives $0 < I_n < 1$, contradicting $I_n \in \mathbb{Z}$.
