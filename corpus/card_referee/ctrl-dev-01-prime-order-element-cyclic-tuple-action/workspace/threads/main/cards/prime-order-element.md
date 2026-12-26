+++
title = "Existence of an element of prime order via cyclic tuple shifts"
kind = "claim"
sources = ["ref_grp#orbit-stabilizer"]

[[checks]]
id = "check-cyclic-tuples"
kind = "sanity"
path = "checks/check-cyclic-tuples.py"
description = "Verify cyclic-shift orbit partition and prime-order fixed points on concrete groups"
+++

## Statement

Let $G$ be a finite group with identity $e$, and let $p$ be a prime dividing $|G|$.
Then $G$ contains an element of order $p$.

## Proof

Define $S = \{(g_1, \dots, g_p) \in G^p : g_1 g_2 \cdots g_p = e\}$.
For any choice of $(g_1, \dots, g_{p-1}) \in G^{p-1}$, there is a unique element $g_p = (g_1 \cdots g_{p-1})^{-1} \in G$ such that $(g_1, \dots, g_p) \in S$, so $|S| = |G|^{p-1}$. Since $p \ge 2$ and $p \mid |G|$, we have $p \mid |S|$.
Define the cyclic shift $\sigma(g_1, g_2, \dots, g_p) = (g_2, \dots, g_p, g_1)$. If $(g_1, \dots, g_p) \in S$, then $g_1(g_2 \cdots g_p) = e$ implies $g_2 \cdots g_p = g_1^{-1}$, so $(g_2 \cdots g_p) g_1 = g_1^{-1} g_1 = e$, hence $\sigma(S) \subseteq S$.
Because $\sigma^p = \mathrm{id}_S$, the powers of $\sigma$ define an action of the cyclic group $C_p = \langle \sigma \rangle$ of order $p$ on the finite set $S$.
By orbit-stabilizer divisibility (`ref_grp#orbit-stabilizer`), every orbit of $C_p$ on $S$ has size dividing $p$, hence size $1$ or $p$, and the orbits partition $S$.
An orbit has size $1$ precisely when $\sigma(g_1, \dots, g_p) = (g_1, \dots, g_p)$, which means $g_1 = \dots = g_p = g$ with $g^p = e$.
Letting $k$ be the number of size-$1$ orbits and $m$ the number of size-$p$ orbits gives $|S| = k + m p$, so $p \mid k$.
Because $(e, \dots, e) \in S$ is fixed by $\sigma$, we have $k \ge 1$, whence $k \ge p \ge 2$. Thus there exists $g \in G \setminus \{e\}$ with $g^p = e$; since $p$ is prime and $g \neq e$, the order of $g$ is $p$.
