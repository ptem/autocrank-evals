+++
title = "Inner regularity on arbitrary open sets for outer-regular measures on locally compact spaces"
kind = "claim"
sources = ["ref-an#measure-regularity"]
+++

## Statement

Let $X$ be a locally compact Hausdorff space (not assumed $\sigma$-compact or second-countable), and let $\mu$ be a positive Borel measure on $X$ that is finite on every compact subset $K \subseteq X$ and outer regular on every Borel set $E \subseteq X$ (meaning $\mu(E) = \inf\{\mu(V) : V \supseteq E \text{ open}\}$). Then $\mu$ is inner regular on every open set $U \subseteq X$: $\mu(U) = \sup\{\mu(K) : K \subseteq U \text{ compact}\}$.

## Proof

1. Fix an open set $U \subseteq X$. Clearly $\sup\{\mu(K) : K \subseteq U \text{ compact}\} \le \mu(U)$ by monotonicity of $\mu$.
2. Because $X$ is locally compact Hausdorff, every point $x \in U$ admits an open neighborhood $W_x$ with compact closure $\overline{W_x} \subseteq U$.
3. Thus the family $\{\overline{W_x} : x \in U\}$ of compact subsets of $U$ covers $U$. Extracting a countable subfamily $\{K_n\}_{n \ge 1}$ of these compact neighborhoods whose union covers $U$, set $C_N := \bigcup_{n=1}^N K_n$ for each $N \ge 1$.
4. Each $C_N$ is a finite union of compact subsets of $U$, hence compact and contained in $U$, and $C_1 \subseteq C_2 \subseteq \dots$ with $\bigcup_{N=1}^\infty C_N = U$.
5. By Lemma 1.0 of `ref-an#measure-regularity` (continuity from below), $\mu(U) = \lim_{N \to \infty} \mu(C_N) \le \sup\{\mu(K) : K \subseteq U \text{ compact}\}$, establishing equality.
