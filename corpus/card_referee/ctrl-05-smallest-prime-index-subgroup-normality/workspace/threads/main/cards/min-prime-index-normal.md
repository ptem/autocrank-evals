+++
title = "Normality of subgroups of smallest prime index"
kind = "claim"

[[checks]]
id = "check-min-prime-index"
kind = "sanity"
path = "checks/check-min-prime-index.py"
description = "Check normality of smallest-prime-index subgroups in S_4, D_10, C_7 x| C_3 (p=3), and C_11 x| C_5 (p=5), plus non-normal larger-prime-index witnesses"
+++

## Statement

Let $G$ be a finite group with $|G| > 1$, let $p$ be the smallest prime divisor of $|G|$, and let $H \le G$ be a subgroup of index $[G : H] = p$.
Then $H$ is a normal subgroup of $G$.

## Proof

Let $X = G / H$ be the set of left cosets of $H$ in $G$, so $|X| = [G : H] = p$.
Left multiplication $g \cdot (a H) = (g a) H$ defines a group action of $G$ on $X$, giving a homomorphism $\varphi : G \to \operatorname{Sym}(X) \cong S_p$.
Let $K = \ker(\varphi) = \{g \in G : g a H = a H \text{ for all } a \in G\}$. Taking $a = e$ shows that every $g \in K$ satisfies $g H = H$, hence $g \in H$; thus $K \le H \le G$.
By the first isomorphism theorem, $G / K$ embeds into $S_p$, so $[G : K] = |G / K|$ divides $|S_p| = p!$.
Since $[G : K] = [G : H][H : K] = p [H : K]$, dividing $p [H : K] \mid p!$ by $p$ yields $[H : K] \mid (p - 1)!$.
Meanwhile $[H : K]$ divides $[G : K]$, which divides $|G|$, so $[H : K] \mid |G|$.
If $[H : K] > 1$, let $q$ be a prime divisor of $[H : K]$. Then $q \mid (p - 1)!$ forces $q \le p - 1 < p$, yet $q \mid |G|$, contradicting minimality of $p$.
Hence $[H : K] = 1$, so $H = K = \ker(\varphi)$ is normal in $G$.
