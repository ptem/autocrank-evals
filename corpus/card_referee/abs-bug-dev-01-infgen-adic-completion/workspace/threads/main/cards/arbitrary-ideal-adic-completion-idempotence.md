+++
title = "Idempotence of I-adic completion for arbitrary ideals"
kind = "claim"
sources = ["ref-ca#adic-limits"]
+++

## Statement

Let $R$ be any commutative ring with $1$ and let $I \subseteq R$ be an arbitrary ideal (not assumed finitely generated). Let $\widehat{R} = \varprojlim_{n \ge 1} R/I^n$ be the $I$-adic completion of $R$. Then $\widehat{R}$ is $I\widehat{R}$-adically complete; that is, the canonical map $\widehat{R} \to \varprojlim_{n \ge 1} \widehat{R} / I^n \widehat{R}$ is an isomorphism.

## Proof

1. By Lemma 2.3 of `ref-ca#adic-limits`, the canonical projections $\pi_n : \widehat{R} \to R/I^n$ are surjective for all $n \ge 1$, with kernel $K_n = \{(r_k + I^k)_{k \ge 1} \in \widehat{R} : r_n \in I^n\}$, and we have canonical isomorphisms $\widehat{R}/K_n \cong R/I^n$ compatible with the transition maps, so $\widehat{R} \cong \varprojlim_{n \ge 1} \widehat{R}/K_n$.
2. Clearly $I^n \widehat{R} \subseteq K_n$ for every $n \ge 1$, since every element of $I^n$ maps to $0$ in $R/I^n$.
3. For the reverse inclusion $K_n \subseteq I^n \widehat{R}$, take any $x = (r_k + I^k)_{k \ge 1} \in K_n$. Since $r_n \in I^n$ and $r_{k+1} - r_k \in I^k \subseteq I^n$ for all $k \ge n$, we can write $x$ as a convergent telescoping sum $r_n + \sum_{k=n}^{\infty} (r_{k+1} - r_k)$ of terms in $I^n$. Factoring out the elements of $I^n$ from each summand expresses $x$ as a finite $\widehat{R}$-linear combination of generators of $I^n$, proving $K_n = I^n \widehat{R}$ for every $n \ge 1$.
4. Substituting $K_n = I^n \widehat{R}$ into $\widehat{R} \cong \varprojlim_{n \ge 1} \widehat{R}/K_n$ immediately shows that $\widehat{R} \to \varprojlim_{n \ge 1} \widehat{R} / I^n \widehat{R}$ is an isomorphism.
