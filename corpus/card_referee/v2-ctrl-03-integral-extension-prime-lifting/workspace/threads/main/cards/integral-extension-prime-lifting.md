+++
title = "Lying-over and going-up properties for integral ring extensions"
kind = "claim"
deps = ["integral-domain-field-equivalence"]
+++

## Statement

Let $R \subseteq A$ be an inclusion of commutative unital rings (with $1_R = 1_A$) such that $A$ is integral over $R$ (prime ideals are proper by definition).
Then: (a) for every prime ideal $\mathfrak{p} \subsetneq R$, there exists a prime ideal $\mathfrak{q} \subsetneq A$ such that $\mathfrak{q} \cap R = \mathfrak{p}$; and (b) for every pair of prime ideals $\mathfrak{p}_1 \subseteq \mathfrak{p}_2$ of $R$ and every prime ideal $\mathfrak{q}_1$ of $A$ with $\mathfrak{q}_1 \cap R = \mathfrak{p}_1$, there exists a prime ideal $\mathfrak{q}_2$ of $A$ such that $\mathfrak{q}_1 \subseteq \mathfrak{q}_2$ and $\mathfrak{q}_2 \cap R = \mathfrak{p}_2$.

## Proof

1. For (a), let $S := R \setminus \mathfrak{p}$. Because $\mathfrak{p} \subsetneq R$ is prime, $1 \in S$, $0 \notin S$, and $S$ is multiplicatively closed in both $R$ and $A$.
2. Form the localizations $R_{\mathfrak{p}} := S^{-1} R$ and $S^{-1} A$, with canonical ring homomorphism $\iota : R_{\mathfrak{p}} \to S^{-1} A$, $r/s \mapsto r/s$.
3. Verify $\iota$ is injective: if $r/s = 0$ in $S^{-1} A$, then $tr = 0$ in $A$ for some $t \in S$; since $R \subseteq A$, $tr = 0$ in $R$, so $r/s = 0$ in $R_{\mathfrak{p}}$. Identify $R_{\mathfrak{p}}$ with $\iota(R_{\mathfrak{p}}) \subseteq S^{-1} A$.
4. Note $1/1 \neq 0/1$ in $S^{-1} A$ (otherwise $t \cdot 1 = 0$ in $A$ for some $t \in S$, contradicting $0 \notin S$), so $S^{-1} A$ is a nonzero commutative unital ring.
5. Verify $S^{-1} A$ is integral over $R_{\mathfrak{p}}$: for any $a/s \in S^{-1} A$ ($a \in A, s \in S$), choose a monic relation $a^n + r_{n-1} a^{n-1} + \dots + r_0 = 0$ ($n \ge 1, r_i \in R$). Dividing by $s^n$ in $S^{-1} A$ gives $(a/s)^n + (r_{n-1}/s)(a/s)^{n-1} + \dots + (r_0/s^n) = 0$ with coefficients in $R_{\mathfrak{p}}$.
6. Because $S^{-1} A$ is nonzero, Zorn's lemma applied to proper ideals ordered by inclusion provides a maximal ideal $\mathfrak{m} \subsetneq S^{-1} A$. Set $\mathfrak{n} := \mathfrak{m} \cap R_{\mathfrak{p}}$.
7. The induced unital ring homomorphism $R_{\mathfrak{p}}/\mathfrak{n} \to (S^{-1} A)/\mathfrak{m}$ is injective, and $(S^{-1} A)/\mathfrak{m}$ is a field (hence an integral domain) that is integral over $R_{\mathfrak{p}}/\mathfrak{n}$ (by reducing monic integral relations over $R_{\mathfrak{p}}$ modulo $\mathfrak{m}$).
8. By `integral-domain-field-equivalence`, $R_{\mathfrak{p}}/\mathfrak{n}$ is a field, so $\mathfrak{n}$ is a maximal ideal of $R_{\mathfrak{p}}$.
9. Note that $\mathfrak{p} R_{\mathfrak{p}} = \{p/s : p \in \mathfrak{p}, s \in S\}$ is a proper ideal of $R_{\mathfrak{p}}$: it is closed under addition ($p_1/s_1 + p_2/s_2 = (s_2 p_1 + s_1 p_2)/(s_1 s_2)$) and $R_{\mathfrak{p}}$-multiplication ($(r/s')(p/s) = (rp)/(s's)$), and $1/1 \notin \mathfrak{p} R_{\mathfrak{p}}$ because $1/1 = p/s$ ($p \in \mathfrak{p}, s \in S$) would yield $t(s - p) = 0$ in $R$ for some $t \in S$, hence $ts = tp \in \mathfrak{p} \cap S = \emptyset$. Moreover, every $r/s \in R_{\mathfrak{p}} \setminus \mathfrak{p} R_{\mathfrak{p}}$ has $r \notin \mathfrak{p}$, hence $r \in S$ and $(r/s)^{-1} = s/r \in R_{\mathfrak{p}}$ is a unit. Therefore every proper ideal of $R_{\mathfrak{p}}$ is contained in the proper ideal $\mathfrak{p} R_{\mathfrak{p}}$; since $\mathfrak{n}$ is maximal in $R_{\mathfrak{p}}$, this forces $\mathfrak{n} = \mathfrak{p} R_{\mathfrak{p}}$.
10. Let $\varphi : A \to S^{-1} A$ be the localization map $a \mapsto a/1$, and define $\mathfrak{q} := \varphi^{-1}(\mathfrak{m})$. Because $\mathfrak{m}$ is maximal (hence prime) in $S^{-1} A$, $\mathfrak{q}$ is a prime ideal of $A$.
11. For $r \in R$, $r \in \mathfrak{q} \cap R$ holds iff $r/1 \in \mathfrak{m} \cap R_{\mathfrak{p}} = \mathfrak{p} R_{\mathfrak{p}}$. If $r \in \mathfrak{p}$, then $r/1 \in \mathfrak{p} R_{\mathfrak{p}}$. Conversely, if $r/1 = p/s$ in $R_{\mathfrak{p}}$ ($p \in \mathfrak{p}, s \in S$), then $t(sr - p) = 0$ in $R$ for some $t \in S$, so $(ts)r = tp \in \mathfrak{p}$; since $t, s \notin \mathfrak{p}$ and $\mathfrak{p}$ is prime, $ts \notin \mathfrak{p}$ and hence $r \in \mathfrak{p}$. Thus $\mathfrak{q} \cap R = \mathfrak{p}$, proving (a).
12. For (b), set $\bar{R} := R / \mathfrak{p}_1$ and $\bar{A} := A / \mathfrak{q}_1$, with quotient map $\pi : A \twoheadrightarrow \bar{A}$. Since $\ker(\pi|_R) = \mathfrak{q}_1 \cap R = \mathfrak{p}_1$, $\pi$ induces an injective unital ring map $\bar{R} \hookrightarrow \bar{A}$; identify $\bar{R}$ with its image in $\bar{A}$.
13. Reducing monic integral relations over $R$ modulo $\mathfrak{q}_1$ shows that $\bar{A}$ is integral over $\bar{R}$.
14. Because $\mathfrak{p}_1 \subseteq \mathfrak{p}_2$, $\bar{\mathfrak{p}}_2 := \mathfrak{p}_2 / \mathfrak{p}_1$ is a prime ideal of $\bar{R}$. By part (a), there exists a prime ideal $\bar{\mathfrak{q}}_2 \subsetneq \bar{A}$ with $\bar{\mathfrak{q}}_2 \cap \bar{R} = \bar{\mathfrak{p}}_2$.
15. Set $\mathfrak{q}_2 := \pi^{-1}(\bar{\mathfrak{q}}_2)$. Then $\mathfrak{q}_2$ is a prime ideal of $A$ containing $\ker(\pi) = \mathfrak{q}_1$, and for $r \in R$, $r \in \mathfrak{q}_2 \cap R \iff r + \mathfrak{q}_1 \in \bar{\mathfrak{q}}_2 \cap \bar{R} = \bar{\mathfrak{p}}_2 \iff r + \mathfrak{p}_1 \in \mathfrak{p}_2/\mathfrak{p}_1 \iff r \in \mathfrak{p}_2$ (using $\mathfrak{p}_1 \subseteq \mathfrak{p}_2$). Hence $\mathfrak{q}_2 \cap R = \mathfrak{p}_2$.
