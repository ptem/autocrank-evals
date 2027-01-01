+++
title = "Proper smooth homotopy-equivalence embedding into the interior via exhaustion-shrunk collar"
kind = "claim"
deps = ["lem-smooth-exhaustion-existence", "lem-collar-neighborhood-existence", "lem-smooth-cutoff-isotopy", "lem-proper-slice-regular-domain"]
+++

## Statement

Let $M$ be a smooth manifold with nonempty boundary $\partial M$ and interior inclusion $\iota : \operatorname{Int} M \hookrightarrow M$. Then there exists a proper smooth embedding $R : M \to \operatorname{Int} M$ such that $\iota \circ R$ is smoothly homotopic to $\mathrm{id}_M$ and $R \circ \iota$ is smoothly homotopic to $\mathrm{id}_{\operatorname{Int} M}$.

## Proof

1. Let $M$ be a smooth manifold with nonempty boundary $\partial M$ (possibly noncompact), and let $\iota : \operatorname{Int} M \hookrightarrow M$ denote the interior inclusion.
2. First invoke `lem-collar-neighborhood-existence` to obtain an initial smooth collar embedding $E_0 : [0, 1) \times \partial M \to M$ onto an open neighborhood $U_0$ of $\partial M$ with $E_0(0, x) = x$.
3. Because $\partial M$ may be noncompact, $E_0|_{[0, b] \times \partial M}$ need not be proper; we first shrink $E_0$ vertically using a smooth exhaustion function.
4. Apply `lem-smooth-exhaustion-existence` to obtain a smooth positive exhaustion function $f : M \to (0, \infty)$ whose sublevel sets $f^{-1}((0, c])$ are compact for every $c > 0$.
5. Define the open subset $W := \{(t, x) \in [0, 1) \times \partial M : f(E_0(t, x)) > f(x) - 1\}$.
6. Continuity of $(t, x) \mapsto f(E_0(t, x)) - f(x)$ makes $W$ open in $[0, 1) \times \partial M$, and for every $x \in \partial M$, $(0, x) \in W$ since $f(E_0(0, x)) = f(x) > f(x) - 1$.
7. Hence for each $x \in \partial M$, there exist an open neighborhood $V_x \subseteq \partial M$ of $x$ and a real number $\varepsilon_x \in (0, 1)$ such that $[0, \varepsilon_x] \times V_x \subseteq W$.
8. Choose a smooth partition of unity $\{\psi_\alpha\}$ on the smooth manifold $\partial M$ subordinate to the open cover $\{V_x\}_{x \in \partial M}$ (with $\operatorname{supp}(\psi_\alpha) \subseteq V_{x_\alpha}$).
9. Define the smooth function $\delta : \partial M \to (0, 1)$ by $\delta(x) := \sum_\alpha \varepsilon_{x_\alpha} \psi_\alpha(x)$.
10. For every $x \in \partial M$, only finitely many $\psi_\alpha(x)$ are nonzero, each satisfies $\psi_\alpha(x) > 0 \implies x \in V_{x_\alpha}$, and $\sum_\alpha \psi_\alpha(x) = 1$, so $0 < \delta(x) \le \max\{\varepsilon_{x_\alpha} : \psi_\alpha(x) > 0\} < 1$.
11. In particular, for any $(t, x) \in [0, 1) \times \partial M$, we have $0 \le t \delta(x) < \delta(x) \le \varepsilon_{x_\alpha}$ for some $\alpha$ with $x \in V_{x_\alpha}$, so $(t \delta(x), x) \in [0, \varepsilon_{x_\alpha}] \times V_{x_\alpha} \subseteq W$.
12. Define the shrunk collar map $E : [0, 1) \times \partial M \to M$ by $E(t, x) := E_0(t \delta(x), x)$.
13. Observe that $\Phi(t, x) := (t \delta(x), x)$ is a smooth diffeomorphism of $[0, 1) \times \partial M$ onto the open subset $\{(s, x) : 0 \le s < \delta(x)\} \subseteq [0, 1) \times \partial M$ (with smooth inverse $(s, x) \mapsto (s / \delta(x), x)$).
14. Therefore $E = E_0 \circ \Phi$ is a smooth collar embedding onto the open neighborhood $U := E([0, 1) \times \partial M) \subseteq U_0$ of $\partial M$, satisfying $E(0, x) = x$ and $f(E(t, x)) > f(x) - 1$ for all $(t, x) \in [0, 1) \times \partial M$ (step 11).
15. Fix $a := 1/3$ and $b := 2/3$ ($0 < a < b < 1$), and prove explicitly that $E|_{[0, b] \times \partial M} : [0, b] \times \partial M \to M$ is PROPER.
16. Let $K \subseteq M$ be an arbitrary compact subset; we must show that $S := (E|_{[0, b] \times \partial M})^{-1}(K) \subseteq [0, b] \times \partial M$ is compact.
17. Because $f : M \to (0, \infty)$ is continuous and $K$ is compact, $C := \sup_{p \in K} f(p) < \infty$ (taking $C = 1$ if $K = \emptyset$).
18. For every $(t, x) \in S$, we have $E(t, x) \in K$, so $f(E(t, x)) \le C$, and step 14 yields $f(x) < f(E(t, x)) + 1 \le C + 1$.
19. Because $f$ is an exhaustion function (step 4), $L := f^{-1}((0, C + 1]) \cap \partial M$ is closed inside the compact set $f^{-1}((0, C + 1])$ (since $\partial M$ is closed in $M$), hence $L$ is COMPACT in $\partial M$.
20. Thus $S$ is contained in the compact product $[0, b] \times L \subseteq [0, b] \times \partial M$.
21. Because $E|_{[0, b] \times \partial M}$ is continuous and $K$ is closed in the Hausdorff space $M$, $S$ is closed in $[0, b] \times \partial M$, hence closed in the compact set $[0, b] \times L$.
22. Therefore $S$ is compact, proving that $E|_{[0, b] \times \partial M} : [0, b] \times \partial M \to M$ is genuinely proper (and in particular $E([0, b] \times \partial M)$ is closed in $M$).
23. Now invoke `lem-smooth-cutoff-isotopy` for $0 < a < b < 1$ to obtain $\beta : [0, 1] \times [0, 1) \to [0, 1)$ with $\beta_0 = \mathrm{id}$, $\beta_s(t) = t$ on $[b, 1)$, and $\beta_s : [0, 1) \xrightarrow{\sim} [s a, 1)$.
24. Define $H : [0, 1] \times M \to M$ by $H(s, E(t, x)) := E(\beta_s(t), x)$ on $U$ and $H(s, p) := p$ on $M \setminus E([0, b] \times \partial M)$.
25. Because $E([0, b] \times \partial M)$ is closed in $M$ (step 22), $M \setminus E([0, b] \times \partial M)$ is open, and both formulas agree on $E((b, 1) \times \partial M)$ since $\beta_s(t) = t$ for $t \in (b, 1)$; hence $H$ is smooth.
26. Set $R(p) := H(1, p)$. Since $\beta_1([0, 1)) = [a, 1)$, $R(M) = M \setminus E([0, a) \times \partial M) \subseteq \operatorname{Int} M$.
27. Apply `lem-proper-slice-regular-domain` to the shrunk collar $E$ (whose properness hypothesis on $[0, b] \times \partial M$ was proved in step 22):
28. It concludes that $R : M \to \operatorname{Int} M$ is a proper smooth embedding onto the regular domain $M_0 = M \setminus E([0, a) \times \partial M)$.
29. Clearly $H : [0, 1] \times M \to M$ is a smooth homotopy from $H_0 = \mathrm{id}_M$ to $H_1 = \iota \circ R$.
30. Finally, for any $p \in \operatorname{Int} M$ and $s \in [0, 1]$: if $p \notin U$ then $H(s, p) = p \in \operatorname{Int} M$; if $p = E(t, x) \in U \cap \operatorname{Int} M$ then $t > 0$, so $\beta_s(t) > s a \ge 0$ and $H(s, p) = E(\beta_s(t), x) \in \operatorname{Int} M$.
31. Thus $H|_{[0, 1] \times \operatorname{Int} M} : [0, 1] \times \operatorname{Int} M \to \operatorname{Int} M$ is a smooth homotopy from $\mathrm{id}_{\operatorname{Int} M}$ to $R \circ \iota$, completing the proof.
