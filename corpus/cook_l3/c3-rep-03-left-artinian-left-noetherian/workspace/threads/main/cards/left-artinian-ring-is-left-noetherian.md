+++
title = "Every left Artinian associative ring with unity is left Noetherian"
kind = "claim"
+++

## Statement

Let $R$ be an associative (not necessarily commutative) ring with unity $1$. If $R$ is left Artinian (every descending chain $I_1 \supseteq I_2 \supseteq \dots$ of left ideals of $R$ stabilizes), then $R$ is left Noetherian (every ascending chain $I_1 \subseteq I_2 \subseteq \dots$ of left ideals of $R$ stabilizes).

## Proof

1. If $1 = 0$, then $R = \{0\}$ is trivially left Noetherian; assume $1 \neq 0$.
2. Let $J \subseteq R$ be the intersection of all maximal left ideals of $R$ (which exist by Zorn's lemma since $1 \in R$ ensures every proper left ideal lies in a maximal one).
3. Verify that $J$ is a two-sided ideal: for any simple left $R$-module $V$ and any $v \in V$, $\operatorname{ann}_R(v)$ is either $R$ or a maximal left ideal, so $J v = 0$; hence for every $r \in R$ and $v \in V$, $(J r) v = J (r v) = 0$, forcing $J r$ into every maximal left ideal and thus $J r \subseteq J$.
4. Prove $J$ is nilpotent: because $R$ is left Artinian, the descending chain $J \supseteq J^2 \supseteq J^3 \supseteq \dots$ stabilizes at some $I := J^m = J^{m+1}$ ($m \ge 1$).
5. If $I \neq 0$, the nonempty set of left ideals $L \subseteq R$ with $I L \neq 0$ (containing $R$) has a minimal element $L_0$ by the descending chain condition; choose $x \in L_0$ with $I x \neq 0$.
6. Because $I(Ix) = I^2 x = I x \neq 0$ and $I x \subseteq L_0$, minimality of $L_0$ forces $I x = L_0$, so $a x = x$ for some $a \in I \subseteq J$, meaning $(1 - a) x = 0$.
7. Yet $R(1 - a) = R$: otherwise $R(1 - a)$ lies in some maximal left ideal $\mathfrak{m}$, which also contains $a \in J \subseteq \mathfrak{m}$, forcing $1 = (1 - a) + a \in \mathfrak{m}$, impossible; thus $1 - a$ is left-invertible, forcing $x = 0$, contradiction. Hence $J^m = 0$.
8. Form the quotient ring $S := R / J$ and the finite descending chain of left $R$-modules $R = J^0 \supseteq J^1 \supseteq \dots \supseteq J^m = 0$, where each successive quotient $J^k / J^{k+1}$ is annihilated by $J$ and therefore carries a well-defined left $S$-module structure.
9. Because $R$ is left Artinian, each quotient $J^k / J^{k+1}$ is an Artinian left $S$-module; if we prove that every Artinian left $S$-module is also Noetherian, then repeated use of the short exact sequences $0 \to J^{k+1} \to J^k \to J^k / J^{k+1} \to 0$ shows by downward induction from $k = m - 1$ to $k = 0$ that $R = J^0$ is left Noetherian.
10. When $R$ is commutative, every maximal ideal of $S = R/J$ is two-sided, and a finite intersection $0 = \mathfrak{m}_1 \cap \dots \cap \mathfrak{m}_r$ splits $S$ as a finite product of fields, making every Artinian $S$-module finite-dimensional hence Noetherian.
11. However, in a general noncommutative ring $R$, maximal left ideals of $S = R/J$ need not be two-sided ideals; proving directly that every Artinian left $S$-module is Noetherian without assuming commutativity remains to be completed.
