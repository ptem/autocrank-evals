+++
title = "Four-thirds pairwise independent correlation gap for monotone submodular functions"
kind = "claim"

[[checks]]
id = "check-pair-indep-gap"
kind = "falsification"
path = "checks/check-pair-indep-gap.py"
+++

## Statement

Let $n \ge 1$ be an integer, let $f : 2^{[n]} \to \mathbb{R}_{\ge 0}$ be a nonnegative, monotone ($S \subseteq T \Rightarrow f(S) \le f(T)$), submodular ($f(S \cup T) + f(S \cap T) \le f(S) + f(T)$) set function on $[n] = \{1, \dots, n\}$, and let $p = (p_1, \dots, p_n) \in [0, 1]^n$ be a marginal probability vector. Let $\mathcal{D}(p)$ denote the set of probability distributions on $2^{[n]}$ with $\mathbb{P}(i \in S) = p_i$ for all $i \in [n]$, and let $\mathcal{D}_{\mathrm{pair}}(p) \subseteq \mathcal{D}(p)$ denote the subset of pairwise independent distributions ($\mathbb{P}(i \in S, j \in S) = p_i p_j$ for all distinct $i, j$). Then
$$\max_{\mu \in \mathcal{D}(p)} \mathbb{E}_{S \sim \mu}[f(S)] \le \frac{4}{3} \max_{\mu \in \mathcal{D}_{\mathrm{pair}}(p)} \mathbb{E}_{S \sim \mu}[f(S)].$$

## Proof
