+++
title = "Height bound for minimal primes over a principal ideal in a Noetherian ring"
kind = "claim"
deps = ["local-fg-annihilation-lemma", "zero-dim-noetherian-local-artinian", "symbolic-power-localization-contraction"]
+++

## Statement

Let $R$ be a commutative Noetherian ring with $1$, let $x \in R$, and let $\mathfrak{p} \in \operatorname{Spec}(R)$ be a minimal prime ideal containing the principal ideal $(x)$. Then $\operatorname{ht}(\mathfrak{p}) \le 1$: there does not exist a strictly increasing chain of prime ideals $\mathfrak{q}_0 \subsetneq \mathfrak{q} \subsetneq \mathfrak{p}$ in $R$.

## Proof

1. Localize $R$ at the prime ideal $\mathfrak{p}$, setting $A := R_\mathfrak{p}$ with unique maximal ideal $\mathfrak{m} := \mathfrak{p} R_\mathfrak{p}$ and image element $x_1 := x/1 \in \mathfrak{m}$ (since $x \in \mathfrak{p}$).
2. Recall that localization at $\mathfrak{p}$ induces an inclusion-preserving bijection between prime ideals of $R$ contained in $\mathfrak{p}$ and prime ideals of $A$, and preserves the Noetherian property, so $A$ is a Noetherian local ring with maximal ideal $\mathfrak{m}$.
3. Moreover, $1/1 \notin \mathfrak{m}$ (so $A \neq 0$), and $\mathfrak{m}$ is the unique prime ideal of $A$ containing $(x_1)$: if $\mathfrak{P} \in \operatorname{Spec}(A)$ contained $x_1$, its contraction $\mathfrak{P}^c \in \operatorname{Spec}(R)$ would satisfy $(x) \subseteq \mathfrak{P}^c \subseteq \mathfrak{p}$, forcing $\mathfrak{P}^c = \mathfrak{p}$ by minimality of $\mathfrak{p}$ over $(x)$ and hence $\mathfrak{P} = \mathfrak{m}$.
4. Consider the quotient ring $S := A / (x_1)$. Because $x_1 \in \mathfrak{m} \subsetneq A$, we have $1 \neq 0$ in $S$; since $A$ is Noetherian, $S$ is Noetherian.
5. By the correspondence theorem for ideals, the prime ideals of $S = A / (x_1)$ correspond bijectively to the prime ideals of $A$ containing $(x_1)$, so by step 3, $\mathfrak{m} / (x_1)$ is the unique prime ideal of $S$.
6. Applying `zero-dim-noetherian-local-artinian` to $S = A / (x_1)$ shows that $S$ is Artinian.
7. Now let $\mathfrak{q} \subsetneq \mathfrak{p}$ be any prime ideal of $R$ strictly contained in $\mathfrak{p}$, and set $\mathfrak{Q} := \mathfrak{q} R_\mathfrak{p} \subsetneq \mathfrak{m}$ in $A$.
8. To prove $\operatorname{ht}(\mathfrak{p}) \le 1$, it suffices to show that no prime ideal of $A$ is strictly contained in $\mathfrak{Q}$ (equivalently, $\mathfrak{Q} A_\mathfrak{Q}$ is the unique prime ideal of $A_\mathfrak{Q}$).
9. First note that $x_1 \notin \mathfrak{Q}$, because by step 3 the only prime ideal of $A$ containing $x_1$ is $\mathfrak{m}$, whereas $\mathfrak{Q} \subsetneq \mathfrak{m}$.
10. For each integer $n \ge 1$, form the $n$-th symbolic power $\mathfrak{Q}^{(n)} := \phi^{-1}(\mathfrak{Q}^n A_\mathfrak{Q}) \subseteq A$ as in `symbolic-power-localization-contraction`.
11. By part (1) of `symbolic-power-localization-contraction`, $\mathfrak{Q}^{(1)} \supseteq \mathfrak{Q}^{(2)} \supseteq \dots$ is a descending chain of ideals of $A$.
12. Passing to the quotient $S = A / (x_1)$ produces a descending chain of ideals $\big(\mathfrak{Q}^{(1)} + (x_1)\big)/(x_1) \supseteq \big(\mathfrak{Q}^{(2)} + (x_1)\big)/(x_1) \supseteq \dots$ in $S$.
13. Because $S$ is Artinian (step 6), this descending chain stabilizes: there exists an integer $n \ge 1$ such that $\mathfrak{Q}^{(n)} + (x_1) = \mathfrak{Q}^{(n+1)} + (x_1)$ in $A$.
14. In particular, $\mathfrak{Q}^{(n)} \subseteq \mathfrak{Q}^{(n+1)} + (x_1)$.
15. We claim that in fact $\mathfrak{Q}^{(n)} \subseteq \mathfrak{Q}^{(n+1)} + x_1 \mathfrak{Q}^{(n)}$.
16. Take any element $y \in \mathfrak{Q}^{(n)}$. By step 14, write $y = z + r x_1$ for some $z \in \mathfrak{Q}^{(n+1)}$ and $r \in A$.
17. Since $z \in \mathfrak{Q}^{(n+1)} \subseteq \mathfrak{Q}^{(n)}$, subtracting gives $r x_1 = y - z \in \mathfrak{Q}^{(n)}$.
18. Because $x_1 \notin \mathfrak{Q}$ (step 9), applying part (3) of `symbolic-power-localization-contraction` forces $r \in \mathfrak{Q}^{(n)}$.
19. Hence $y = z + r x_1 \in \mathfrak{Q}^{(n+1)} + x_1 \mathfrak{Q}^{(n)}$, establishing step 15.
20. Because $x_1 \in \mathfrak{m}$, step 15 implies $\mathfrak{Q}^{(n)} \subseteq \mathfrak{Q}^{(n+1)} + \mathfrak{m} \mathfrak{Q}^{(n)}$, so the quotient $A$-module $M := \mathfrak{Q}^{(n)} / \mathfrak{Q}^{(n+1)}$ satisfies $M = \mathfrak{m} M$.
21. Since $A$ is Noetherian, the ideal $\mathfrak{Q}^{(n)}$ is finitely generated over $A$, so its quotient $M = \mathfrak{Q}^{(n)} / \mathfrak{Q}^{(n+1)}$ is a finitely generated $A$-module.
22. Applying `local-fg-annihilation-lemma` to $M$ over the local ring $(A, \mathfrak{m})$ gives $M = 0$, i.e., $\mathfrak{Q}^{(n)} = \mathfrak{Q}^{(n+1)}$.
23. Now localize the equality $\mathfrak{Q}^{(n)} = \mathfrak{Q}^{(n+1)}$ at $\mathfrak{Q}$ using part (2) of `symbolic-power-localization-contraction`: $\mathfrak{Q}^n A_\mathfrak{Q} = (\mathfrak{Q}^{(n)})_\mathfrak{Q} = (\mathfrak{Q}^{(n+1)})_\mathfrak{Q} = \mathfrak{Q}^{n+1} A_\mathfrak{Q} = (\mathfrak{Q} A_\mathfrak{Q})(\mathfrak{Q}^n A_\mathfrak{Q}).$
24. Because $A_\mathfrak{Q}$ is a Noetherian local ring with maximal ideal $\mathfrak{Q} A_\mathfrak{Q}$, the ideal $\mathfrak{Q}^n A_\mathfrak{Q}$ is a finitely generated $A_\mathfrak{Q}$-module, so applying `local-fg-annihilation-lemma` a second time (now over $(A_\mathfrak{Q}, \mathfrak{Q} A_\mathfrak{Q})$) yields $\mathfrak{Q}^n A_\mathfrak{Q} = 0$.
25. Therefore every element of $\mathfrak{Q} A_\mathfrak{Q}$ is nilpotent (its $n$-th power is $0$), so every prime ideal of $A_\mathfrak{Q}$ contains $\mathfrak{Q} A_\mathfrak{Q}$ and thus equals $\mathfrak{Q} A_\mathfrak{Q}$.
26. Consequently no prime ideal of $R$ lies strictly below $\mathfrak{q}$, proving $\operatorname{ht}(\mathfrak{p}) \le 1$.
