+++
title = "Proper smooth homotopy-equivalence embedding of a manifold with boundary into its interior"
kind = "claim"
deps = ["lem-smooth-exhaustion-existence", "lem-collar-neighborhood-existence", "lem-smooth-cutoff-isotopy", "lem-proper-slice-regular-domain"]
+++

## Statement

Let $M$ be a smooth manifold with nonempty boundary $\partial M$ and interior inclusion $\iota : \operatorname{Int} M \hookrightarrow M$. Then there exists a proper smooth embedding $R : M \to \operatorname{Int} M$ such that $\iota \circ R$ is smoothly homotopic to $\mathrm{id}_M$ and $R \circ \iota$ is smoothly homotopic to $\mathrm{id}_{\operatorname{Int} M}$.

## Proof

1. Let $M$ be a smooth manifold with nonempty boundary $\partial M$ (possibly noncompact), and let $\iota : \operatorname{Int} M \hookrightarrow M$ denote the inclusion of its interior.
2. We construct a proper smooth embedding $R : M \to \operatorname{Int} M$ whose compositions $\iota \circ R : M \to M$ and $R \circ \iota : \operatorname{Int} M \to \operatorname{Int} M$ are smoothly homotopic to $\mathrm{id}_M$ and $\mathrm{id}_{\operatorname{Int} M}$, respectively.
3. Apply `lem-collar-neighborhood-existence` to the smooth manifold with boundary $M$.
4. This produces a smooth embedding $E_0 : [0, 1) \times \partial M \to M$ onto an open neighborhood $U_0 := E_0([0, 1) \times \partial M)$ of $\partial M$ in $M$, satisfying $E_0(0, x) = x$ for every $x \in \partial M$.
5. Fix two real constants $0 < a < b < 1$ (for concreteness, set $a := 1/3$ and $b := 2/3$).
6. Consider the closed collar sub-strip $K_0 := E_0([0, a] \times \partial M) \subseteq U_0$ and the half-open sub-strip $V_0 := E_0([0, a) \times \partial M) \subseteq K_0$.
7. Define the pushed-in subset $M_0 := M \setminus V_0 = M \setminus E_0([0, a) \times \partial M) \subseteq \operatorname{Int} M$.
8. Note that $M_0 \subseteq \operatorname{Int} M$ because $\partial M = E_0(\{0\} \times \partial M) \subseteq V_0$ is completely removed.
9. Next verify that $E_0|_{[0, a] \times \partial M} : [0, a] \times \partial M \to M$ is a proper embedding (equivalently, $K_0$ is closed in $M$).
10. Because $[0, a] \times \partial M$ is a closed subset of the product manifold $[0, 1) \times \partial M$ and $E_0 : [0, 1) \times \partial M \to U_0$ is a diffeomorphism onto the open neighborhood $U_0$ of $\partial M$, $K_0 = E_0([0, a] \times \partial M)$ is closed in $U_0$ and bounded away from the outer collar edge $t = 1$ by the gap $(a, 1) \times \partial M$.
11. Consequently, no sequence in $K_0$ can exit $U_0$ to a boundary point of $U_0$ in $M$, so $K_0$ is closed in $M$ and $E_0|_{[0, a] \times \partial M} : [0, a] \times \partial M \to M$ is proper.
12. Next apply `lem-smooth-cutoff-isotopy` with $a = 1/3$ and $b = 2/3$.
13. This yields a smooth family of maps $\beta : [0, 1] \times [0, 1) \to [0, 1)$ such that $\beta_0(t) = t$, $\beta_s(t) = t$ for all $t \in [b, 1)$, and for each $s \in [0, 1]$, $\beta_s : [0, 1) \to [s a, 1)$ is a smooth diffeomorphism.
14. Define a smooth homotopy $H : [0, 1] \times M \to M$ piecewise on $U_0$ and $M \setminus E_0([0, b] \times \partial M)$:
15. For $p = E_0(t, x) \in U_0$, set $H(s, p) := E_0(\beta_s(t), x)$.
16. For $p \in M \setminus E_0([0, b] \times \partial M)$, set $H(s, p) := p$.
17. Check agreement on the overlap $E_0((b, 1) \times \partial M)$: for $t \in (b, 1)$, step 13 gives $\beta_s(t) = t$, so $E_0(\beta_s(t), x) = E_0(t, x) = p$.
18. Because $E_0([0, b] \times \partial M)$ is closed in $M$ by the same argument as step 11, both $U_0$ and $M \setminus E_0([0, b] \times \partial M)$ are open subsets covering $M$, making $H : [0, 1] \times M \to M$ smooth.
19. Evaluate at $s = 0$: since $\beta_0(t) = t$ for all $t \in [0, 1)$, we have $H(0, p) = p$ for all $p \in M$, i.e. $H_0 = \mathrm{id}_M$.
20. Evaluate at $s = 1$: define $R(p) := H(1, p)$ for $p \in M$.
21. On $U_0 = E_0([0, 1) \times \partial M)$, $\beta_1$ maps $[0, 1)$ diffeomorphically onto $[a, 1)$, so $R(U_0) = E_0([a, 1) \times \partial M) \subseteq M_0 \subseteq \operatorname{Int} M$.
22. Outside $E_0([0, b] \times \partial M)$, $R(p) = p \in M_0 \subseteq \operatorname{Int} M$.
23. Therefore $R(M) = M_0 \subseteq \operatorname{Int} M$, and $R : M \to \operatorname{Int} M$ is smooth (as $\operatorname{Int} M$ is open in $M$).
24. Now invoke `lem-proper-slice-regular-domain` for the collar $E_0$, the cutoff $a = 1/3 < b = 2/3$, and the isotopy $\beta$ of step 13.
25. By step 11, $E_0|_{[0, a] \times \partial M} : [0, a] \times \partial M \to M$ is proper, satisfying the hypothesis of `lem-proper-slice-regular-domain`.
26. Consequently, `lem-proper-slice-regular-domain` implies that $M_0$ is a regular domain in $\operatorname{Int} M$ and $R : M \to \operatorname{Int} M$ is a proper smooth embedding.
27. Check the two smooth homotopies explicitly:
28. First, $(\iota \circ R)(p) = H(1, p)$ and $\mathrm{id}_M(p) = H(0, p)$, so $H : [0, 1] \times M \to M$ is a smooth homotopy from $\mathrm{id}_M$ to $\iota \circ R$.
29. Second, restrict $H$ to $[0, 1] \times \operatorname{Int} M$: we verify that $H(s, p) \in \operatorname{Int} M$ for every $s \in [0, 1]$ and $p \in \operatorname{Int} M$.
30. If $p \notin U_0$, then $H(s, p) = p \in \operatorname{Int} M$.
31. If $p = E_0(t, x) \in U_0 \cap \operatorname{Int} M$, then $t > 0$ (since $E_0(\{0\} \times \partial M) = \partial M$ and $E_0$ is injective).
32. Because $\beta_s : [0, 1) \to [sa, 1)$ is a strictly increasing diffeomorphism with $\beta_s(0) = sa \ge 0$, $t > 0$ implies $\beta_s(t) > sa \ge 0$.
33. Therefore $H(s, p) = E_0(\beta_s(t), x) \in E_0((0, 1) \times \partial M) \subseteq \operatorname{Int} M$.
34. Hence $\widetilde{H} := H|_{[0, 1] \times \operatorname{Int} M} : [0, 1] \times \operatorname{Int} M \to \operatorname{Int} M$ is a smooth homotopy from $\mathrm{id}_{\operatorname{Int} M}$ to $R \circ \iota$.
35. Moreover, because $M$ admits a smooth positive exhaustion function (`lem-smooth-exhaustion-existence`), $M$ is paracompact and second-countable throughout.
36. Thus $R : M \to \operatorname{Int} M$ is a proper smooth embedding with $\iota \circ R \simeq \mathrm{id}_M$ and $R \circ \iota \simeq \mathrm{id}_{\operatorname{Int} M}$ smoothly.
