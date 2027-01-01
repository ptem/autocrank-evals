+++
title = "Equality of probability distributions from characteristic function agreement on [-1, 1]"
kind = "claim"
+++

## Statement

Let $X$ and $Y$ be real-valued random variables with characteristic functions $\varphi_X(t) := \mathbb{E}[e^{i t X}]$ and $\varphi_Y(t) := \mathbb{E}[e^{i t Y}]$ ($t \in \mathbb{R}$). If $\varphi_X(t) = \varphi_Y(t)$ for all $t \in [-1, 1]$, then $X$ and $Y$ have the same probability distribution.

## Proof

1. Recall the global uniqueness theorem for characteristic functions: two real-valued random variables have the same distribution if and only if $\varphi_X(t) = \varphi_Y(t)$ for all $t \in \mathbb{R}$.
2. Define the difference $\Delta(t) := \varphi_X(t) - \varphi_Y(t) = \mathbb{E}[e^{i t X}] - \mathbb{E}[e^{i t Y}]$ for $t \in \mathbb{R}$, so $\Delta(t) = 0$ for all $t \in [-1, 1]$.
3. Observe that for every real value of $X$, the integrand $t \mapsto e^{i t X} = \sum_{m=0}^\infty \frac{(i X)^m}{m!} t^m$ is an entire analytic function of $t$ with uniform modulus $|e^{i t X}| = 1$.
4. Integrating termwise against the probability laws of $X$ and $Y$, the expectation $\varphi_X(t) = \mathbb{E}[e^{i t X}]$ inherits real-analytic regularity on every bounded neighborhood of $0$, and similarly for $\varphi_Y(t)$.
5. Because $\Delta(t) = \varphi_X(t) - \varphi_Y(t)$ is real-analytic and vanishes identically on the open interval $(-1, 1) \subset [-1, 1]$, all its derivatives at $t = 0$ vanish and the identity theorem forces $\Delta(t) = 0$ for all $t \in \mathbb{R}$.
6. Thus $\varphi_X(t) = \varphi_Y(t)$ for all $t \in \mathbb{R}$, and step 1 implies that $X$ and $Y$ have the same probability distribution.
