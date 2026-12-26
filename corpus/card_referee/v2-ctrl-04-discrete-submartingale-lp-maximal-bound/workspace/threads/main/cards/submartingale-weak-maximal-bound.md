+++
title = "Weak-type maximal inequality for finite nonnegative submartingales"
kind = "claim"
+++

## Statement

Let $(\Omega, \mathcal{F}, (\mathcal{F}_k)_{k=0}^n, \mathbb{P})$ be a filtered probability space with $n \ge 0$, and let $(X_k)_{k=0}^n$ be a nonnegative submartingale. Set $X_n^* := \max_{0 \le k \le n} X_k$.
Then for every real $\lambda > 0$, $\lambda\,\mathbb{P}(X_n^* \ge \lambda) \le \mathbb{E}[X_n \mathbf{1}_{\{X_n^* \ge \lambda\}}]$.

## Proof

1. Set $A := \{X_n^* \ge \lambda\}$, $A_0 := \{X_0 \ge \lambda\}$, and $A_k := \{X_0 < \lambda, \dots, X_{k-1} < \lambda, X_k \ge \lambda\}$ for $1 \le k \le n$.
2. Each $A_k \in \mathcal{F}_k$, the sets $A_0, \dots, A_n$ are pairwise disjoint, and their union equals $A$.
3. On $A_k$ we have $\lambda \le X_k$, so $\lambda \mathbb{P}(A_k) \le \mathbb{E}[X_k \mathbf{1}_{A_k}]$.
4. Since $X_k \le \mathbb{E}[X_n \mid \mathcal{F}_k]$ a.s. and $\mathbf{1}_{A_k} \ge 0$ is bounded and $\mathcal{F}_k$-measurable, $\mathbb{E}[X_k \mathbf{1}_{A_k}] \le \mathbb{E}[\mathbb{E}[X_n \mid \mathcal{F}_k]\mathbf{1}_{A_k}] = \mathbb{E}[X_n \mathbf{1}_{A_k}]$.
5. Summing over $k = 0, \dots, n$ yields $\lambda\,\mathbb{P}(A) = \sum_{k=0}^n \lambda\,\mathbb{P}(A_k) \le \sum_{k=0}^n \mathbb{E}[X_n \mathbf{1}_{A_k}] = \mathbb{E}[X_n \mathbf{1}_A]$.
