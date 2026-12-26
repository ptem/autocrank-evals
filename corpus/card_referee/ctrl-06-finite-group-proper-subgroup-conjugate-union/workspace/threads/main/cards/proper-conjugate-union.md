+++
title = "A finite group is never the union of conjugates of a proper subgroup"
kind = "claim"

[[checks]]
id = "check-conjugate-union"
kind = "sanity"
path = "checks/check-conjugate-union.py"
description = "Directly compute unions of conjugates for proper subgroups of S_3, S_4, and A_4"
+++

## Statement

Let $G$ be a finite group and let $H$ be a proper subgroup of $G$.
Then $G \neq \bigcup_{g \in G} g H g^{-1}$.

## Proof

Because $H$ is a proper subgroup of $G$, its index $m = [G : H]$ satisfies $m \ge 2$.
Let $N = N_G(H) = \{g \in G : g H g^{-1} = H\}$ be the normalizer of $H$ in $G$. Two elements $g_1, g_2 \in G$ yield the same conjugate $g_1 H g_1^{-1} = g_2 H g_2^{-1}$ if and only if $g_2^{-1} g_1 \in N$, i.e., $g_1 N = g_2 N$.
Hence the number of distinct conjugates of $H$ in $G$ is $[G : N]$. Since $H \le N \le G$, we have $[G : N] \le [G : H] = m$.
Each conjugate $g H g^{-1}$ has cardinality $|H|$ and contains the identity $e \in G$, so it contains $|H| - 1$ elements of $G \setminus \{e\}$.
Counting $e$ once and summing over all distinct conjugates gives $|\bigcup_{g \in G} g H g^{-1}| \le 1 + [G : N](|H| - 1) \le 1 + m(|H| - 1) = m|H| - m + 1 = |G| - (m - 1)$.
Because $m \ge 2$, we have $|G| - (m - 1) \le |G| - 1 < |G|$, so the union of all conjugates of $H$ is strictly smaller than $G$.
