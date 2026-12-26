+++
title = "Duality between absence of loose submodular tangles and k-branched decompositions"
kind = "claim"
+++

## Statement

Let $V$ be a finite nonempty set and let $f : 2^V \to \mathbb{Z}_{\ge 0}$ be a symmetric submodular function with $f(\emptyset) = 0$ (i.e., $f(X) = f(V \setminus X)$ and $f(X) + f(Y) \ge f(X \cap Y) + f(X \cup Y)$ for all $X, Y \subseteq V$). Fix an integer $k \ge 0$.
Call a subset $X \subseteq V$ $k$-branched inductively if $f(X) \le k$ and either $|X| \le 1$, or $X$ can be partitioned into two nonempty disjoint $k$-branched subsets $X_1, X_2$.
Define a loose $f$-tangle of order $k+1$ to be a family $\mathcal{T} \subseteq 2^V$ such that: (L1) if $A \subseteq V$ satisfies $|A| \le 1$ and $f(A) \le k$, then $A \in \mathcal{T}$; (L2) if $A, B \in \mathcal{T}$, $C \subseteq A \cup B$, and $f(C) \le k$, then $C \in \mathcal{T}$; and (L3) $V \notin \mathcal{T}$.
If no loose $f$-tangle of order $k+1$ exists, then $V$ is $k$-branched.

## Proof

1. Define the family $\mathcal{B}_0 = \{C \subseteq V : f(C) \le k \text{ and there exists a } k\text{-branched set } A \subseteq V \text{ with } C \subseteq A\}$.
2. First verify a hereditary stability lemma: if $X \subseteq V$ is $k$-branched and $S \subseteq V$ satisfies $f(Y \cap S) \le f(Y)$ for every $Y \subseteq X$, then $X \cap S$ is $k$-branched.
3. Prove this claim by induction on $|X|$.
4. If $|X| \le 1$, then $|X \cap S| \le 1$ and $f(X \cap S) \le f(X) \le k$, so $X \cap S$ is $k$-branched.
5. Otherwise, $X = X_1 \sqcup X_2$ for nonempty disjoint $k$-branched sets $X_1, X_2$.
6. Since every subset of $X_i$ is a subset of $X$, the induction hypothesis implies that $X_1 \cap S$ and $X_2 \cap S$ are $k$-branched.
7. Moreover $f(X \cap S) \le f(X) \le k$.
8. If either $X_1 \cap S$ or $X_2 \cap S$ is empty, then $X \cap S$ equals the other and is $k$-branched; otherwise $X \cap S = (X_1 \cap S) \sqcup (X_2 \cap S)$ partitions into two nonempty disjoint $k$-branched sets with $f(X \cap S) \le k$, so $X \cap S$ is $k$-branched.
9. Similarly, if $X$ is $k$-branched and $S \subseteq V$ satisfies $f(Y \setminus S) \le f(Y)$ for all $Y \subseteq X$, then applying the claim to $V \setminus S$ shows $X \setminus S$ is $k$-branched.
10. We now check that $\mathcal{B}_0$ satisfies axioms (L1) and (L2) of a loose $f$-tangle of order $k+1$.
11. For (L1), if $|C| \le 1$ and $f(C) \le k$, then $C$ itself is $k$-branched, so taking $A = C$ gives $C \in \mathcal{B}_0$.
12. For (L2), let $A', B' \in \mathcal{B}_0$ and let $C \subseteq A' \cup B'$ satisfy $f(C) \le k$.
13. By definition of $\mathcal{B}_0$, there exist $k$-branched sets $A, B \subseteq V$ with $A' \subseteq A$ and $B' \subseteq B$, so $C \subseteq A \cup B$.
14. Consider the collection $\mathcal{F} = \{Z \subseteq V : A \setminus B \subseteq Z \subseteq A\}$, which is nonempty because $A \in \mathcal{F}$.
15. Choose $Z \in \mathcal{F}$ minimizing $f(Z)$.
16. For any subset $Y \subseteq A$, we have $A \setminus B \subseteq Z \subseteq Y \cup Z \subseteq A$, so $Y \cup Z \in \mathcal{F}$.
17. By minimality of $f(Z)$, we have $f(Y \cup Z) \ge f(Z)$.
18. By submodularity of $f$, $f(Y \cap Z) + f(Y \cup Z) \le f(Y) + f(Z)$, which combines with step 17 to give $f(Y \cap Z) \le f(Y)$ for all $Y \subseteq A$.
19. Applying step 2 with $X = A$ and $S = Z$, we deduce that $A \cap Z = Z$ is $k$-branched.
20. Next, let $Y \subseteq B$ be arbitrary.
21. Since $Y \subseteq B$ is disjoint from $A \setminus B$ and $Z \subseteq A$, we have $A \setminus B \subseteq Z \setminus Y \subseteq A$, so $Z \setminus Y \in \mathcal{F}$.
22. By minimality of $f(Z)$, $f(Z \setminus Y) \ge f(Z)$.
23. Applying submodularity to $Y$ and $V \setminus Z$ and using symmetry $f(V \setminus U) = f(U)$, we obtain:
24. $f(Y) + f(Z) = f(Y) + f(V \setminus Z) \ge f(Y \cap (V \setminus Z)) + f(Y \cup (V \setminus Z)) = f(Y \setminus Z) + f(V \setminus (Z \setminus Y)) = f(Y \setminus Z) + f(Z \setminus Y)$.
25. Combining steps 22 and 24 yields $f(Y \setminus Z) \le f(Y)$ for all $Y \subseteq B$.
26. By step 9 applied to $X = B$ and $S = Z$, the set $B \setminus Z$ is $k$-branched.
27. Notice that $Z$ and $B \setminus Z$ are disjoint, and since $A \setminus B \subseteq Z \subseteq A$, their union is $Z \cup (B \setminus Z) = Z \cup B = A \cup B$.
28. Because $Z$ and $B \setminus Z$ are disjoint $k$-branched subsets, their union $A \cup B = Z \cup (B \setminus Z)$ is also $k$-branched.
29. Since $C \subseteq A \cup B$ and $f(C) \le k$, it follows by definition of $\mathcal{B}_0$ that $C \in \mathcal{B}_0$, verifying (L2).
30. Now, if $V \notin \mathcal{B}_0$, then $\mathcal{B}_0$ would satisfy (L1), (L2), and (L3), contradicting the hypothesis that no loose $f$-tangle of order $k+1$ exists.
31. Therefore $V \in \mathcal{B}_0$.
32. By definition of $\mathcal{B}_0$, there is a $k$-branched set $W \subseteq V$ containing $V$, so $W = V$ is $k$-branched.
