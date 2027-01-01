+++
title = "Absorption inequality for a ratio-minimizing subset"
kind = "claim"
+++

## Statement

Let $(G, +)$ be an abelian group, let $A, B \subseteq G$ be finite nonempty subsets, and let $K \ge 1$ be a real constant such that $|A + B| \le K |A|$.
Let $X \subseteq A$ be a nonempty subset minimizing the ratio $|X + B| / |X|$ among all nonempty subsets of $A$, and set $K' := |X + B| / |X|$.
Then $K' \le K$, and for every finite subset $C \subseteq G$ we have $|X + B + C| \le K' |X + C|$.

## Proof

1. Since $A$ is finite and nonempty, the collection of nonempty subsets of $A$ is finite and nonempty, so a minimizing nonempty subset $X \subseteq A$ exists; because $A$ itself is a candidate, $K' = |X + B|/|X| \le |A + B|/|A| \le K$.
2. We prove $|X + B + C| \le K' |X + C|$ by induction on the cardinality $|C| \ge 0$.
3. Base case $|C| = 0$: $C = \emptyset$, so $X + B + C = \emptyset$ and $X + C = \emptyset$, giving $0 \le K' \cdot 0 = 0$.
4. Base case $|C| = 1$: write $C = \{c\}$. Translation by $c$ is a bijection on $G$, so $|X + B + \{c\}| = |X + B| = K' |X| = K' |X + \{c\}|$.
5. Inductive step: assume $|C| \ge 2$ and that the bound holds for all finite subsets of $G$ of cardinality $|C| - 1$.
6. Pick an arbitrary element $c \in C$ and set $C' := C \setminus \{c\}$, so $|C'| = |C| - 1 \ge 1$ and $C = C' \cup \{c\}$.
7. Define the overlap subset $Z := \{x \in X : x + c \in X + C'\} \subseteq X$.
8. First compute $|X + C|$ as the disjoint union $(X + C') \sqcup ((X + \{c\}) \setminus (X + C'))$.
9. Since $x \in X$ satisfies $x + c \in X + C'$ if and only if $x \in Z$, the map $x \mapsto x + c$ bijects $X \setminus Z$ onto $(X + \{c\}) \setminus (X + C')$, yielding $|X + C| = |X + C'| + |X| - |Z|$.
10. Next decompose $X + B + C = (X + B + C') \cup (X + B + \{c\})$ and observe that by commutativity of $(G, +)$, $Z + B + \{c\} = (Z + \{c\}) + B \subseteq (X + C') + B = X + B + C'$.
11. Therefore every element of $(X + B + C) \setminus (X + B + C')$ belongs to $(X + B + \{c\}) \setminus (Z + B + \{c\})$.
12. Because $Z + B + \{c\} \subseteq X + B + \{c\}$ and translation by $c$ preserves cardinalities, we obtain $|X + B + C| \le |X + B + C'| + |(X + B + \{c\}) \setminus (Z + B + \{c\})| = |X + B + C'| + |X + B| - |Z + B|$.
13. We claim that $|Z + B| \ge K' |Z|$ holds whether $Z$ is empty or nonempty.
14. If $Z = \emptyset$, then $Z + B = \emptyset$ and $|Z + B| = 0 = K' \cdot 0 = K' |Z|$.
15. If $Z \neq \emptyset$, then $Z$ is a nonempty subset of $X \subseteq A$, so minimality of $K' = |X + B|/|X|$ gives $|Z + B| / |Z| \ge K'$, i.e. $|Z + B| \ge K' |Z|$.
16. By the induction hypothesis applied to $C'$, $|X + B + C'| \le K' |X + C'|$.
17. Substituting step 16, $|X + B| = K' |X|$, and step 13 ($-|Z + B| \le -K' |Z|$) into step 12 yields $|X + B + C| \le K' |X + C'| + K' |X| - K' |Z| = K'(|X + C'| + |X| - |Z|) = K' |X + C|$ by step 9.
18. This completes the induction and proves $|X + B + C| \le K' |X + C|$ for all finite $C \subseteq G$.
