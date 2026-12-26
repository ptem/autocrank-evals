+++
title = "Existence of conflict-free injective channel assignments under subset union bounds"
kind = "claim"
+++

## Statement

Let $n \ge 0$ be an integer, let $T = \{1, \dots, n\}$ be a set of transmitters, let $\Omega$ be a finite pool of frequency channels, and for each $i \in T$ let $F_i \subseteq \Omega$ be the set of admissible channels for transmitter $i$.
Suppose that for every subset $S \subseteq T$, we have $|\bigcup_{i \in S} F_i| \ge |S|$.
Then there exists an injective map $\phi : T \to \Omega$ such that $\phi(i) \in F_i$ for every $i \in T$.

## Proof

We proceed by strong induction on $n = |T| \ge 0$. For $n = 0$, the empty map $\emptyset \to \Omega$ is injective and vacuously satisfies the condition; for $n = 1$, $|F_1| \ge 1$ supplies an element $\omega \in F_1$ and setting $\phi(1) = \omega$ suffices.
Assume $n \ge 2$ and that the result holds for every transmitter set of size strictly less than $n$.
Case 1: every proper nonempty subset $S \subsetneq T$ satisfies $|\bigcup_{i \in S} F_i| \ge |S| + 1$. Because $|F_n| \ge 1$, pick $\omega_n \in F_n$, set $T' = \{1, \dots, n-1\}$, and put $F'_i = F_i \setminus \{\omega_n\}$ for $i \in T'$.
For every nonempty $S \subseteq T'$, we have $|\bigcup_{i \in S} F'_i| \ge |\bigcup_{i \in S} F_i| - 1 \ge |S|$ (and $S = \emptyset$ satisfies $0 \ge 0$). By induction on $T'$, there is an injective $\phi' : T' \to \Omega \setminus \{\omega_n\}$ with $\phi'(i) \in F'_i$; extending by $\phi(n) = \omega_n$ yields the required injection.
Case 2: there exists a proper nonempty subset $S_0 \subsetneq T$ with $|\bigcup_{i \in S_0} F_i| = |S_0|$. Let $U = \bigcup_{i \in S_0} F_i$, so $|U| = |S_0| < n$.
The subfamily $\{F_i : i \in S_0\}$ satisfies the union bound on all subsets of $S_0$, so strong induction yields an injective map $\phi_1 : S_0 \to U$ with $\phi_1(i) \in F_i$.
Set $T_2 = T \setminus S_0$ ($1 \le |T_2| < n$) and $F'_i = F_i \setminus U$ for $i \in T_2$. For any $R \subseteq T_2$, disjointness of $R$ and $S_0$ gives $\bigcup_{i \in R \cup S_0} F_i = (\bigcup_{i \in R} F'_i) \sqcup U$, so $|\bigcup_{i \in R} F'_i| = |\bigcup_{i \in R \cup S_0} F_i| - |U| \ge |R \cup S_0| - |S_0| = |R|$.
By strong induction on $T_2$, there is an injective $\phi_2 : T_2 \to \Omega \setminus U$ with $\phi_2(i) \in F'_i \subseteq F_i$. Since $\phi_1(S_0) \subseteq U$ and $\phi_2(T_2) \subseteq \Omega \setminus U$ are disjoint, combining $\phi_1$ and $\phi_2$ yields an injective map $\phi : T \to \Omega$ with $\phi(i) \in F_i$ for all $i \in T$.
