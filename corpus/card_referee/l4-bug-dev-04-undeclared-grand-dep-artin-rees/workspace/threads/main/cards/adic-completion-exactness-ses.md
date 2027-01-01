+++
title = "Exactness of ideal-adic completion on short exact sequences of finitely generated modules"
kind = "claim"
deps = ["ideal-adic-intersection-triviality"]
+++

## Statement

Let $R$ be a commutative Noetherian ring and let $I \subseteq R$ be an ideal.
Suppose $0 \to M' \xrightarrow{\iota} M \xrightarrow{\pi} M'' \to 0$ is a short exact sequence of finitely generated $R$-modules.
Denote the $I$-adic completion of any $R$-module $X$ by $\widehat{X} := \varprojlim_{n \ge 1} X / I^n X$, viewed as the submodule of $\prod_{n \ge 1} X / I^n X$ consisting of compatible sequences $(x_n + I^n X)_{n \ge 1}$ with $x_{n+1} - x_n \in I^n X$.
Then the induced sequence of $I$-adic completions $0 \to \widehat{M'} \xrightarrow{\widehat{\iota}} \widehat{M} \xrightarrow{\widehat{\pi}} \widehat{M''} \to 0$ is exact.

## Proof

1. Identify $M'$ with its image $\iota(M') \subseteq M$ so that $\iota$ is the inclusion $M' \hookrightarrow M$ and $M'' \cong M / M'$, with $\pi : M \to M / M'$ the quotient map.
2. For each integer $n \ge 1$, the map $\iota$ sends $I^n M'$ into $I^n M$, and $\pi$ sends $I^n M$ onto $I^n M''$, inducing $R$-module homomorphisms $\iota_n : M'/I^n M' \to M/I^n M$ and $\pi_n : M/I^n M \to M''/I^n M''$.
3. These maps commute with the canonical transition projections $p_{n+1, n}^X : X/I^{n+1} X \to X/I^n X$ for $X \in \{M', M, M''\}$, hence induce $R$-linear maps $\widehat{\iota} : \widehat{M'} \to \widehat{M}$ and $\widehat{\pi} : \widehat{M} \to \widehat{M''}$ on inverse limits.
4. For each $n \ge 1$, define the induced-filtration quotient $A_n := M' / (M' \cap I^n M)$, with natural transition surjections $q_{n+1, n} : A_{n+1} \to A_n$ induced by $M' \cap I^{n+1} M \subseteq M' \cap I^n M$.
5. Notice that for each $n \ge 1$, the inclusion $M' \hookrightarrow M$ induces an injective map $\bar{\iota}_n : A_n \hookrightarrow M / I^n M$ because the kernel of $M' \to M / I^n M$ is precisely $M' \cap I^n M$.
6. Moreover, $\operatorname{im}(\bar{\iota}_n) = (M' + I^n M) / I^n M$, which equals $\ker(\pi_n : M/I^n M \to M''/I^n M'')$ since $\pi(x) \in I^n M'' = \pi(I^n M)$ if and only if $x \in M' + I^n M$.
7. Because $\pi : M \to M''$ is surjective, $\pi_n : M/I^n M \to M''/I^n M''$ is also surjective for every $n \ge 1$.
8. Therefore, for every $n \ge 1$, we have a short exact sequence of $R$-modules $0 \to A_n \xrightarrow{\bar{\iota}_n} M / I^n M \xrightarrow{\pi_n} M'' / I^n M'' \to 0$, and these short exact sequences assemble into a short exact sequence of inverse systems over $\mathbb{Z}_{\ge 1}$.
9. We first prove that taking inverse limits produces a short exact sequence $0 \to \varprojlim_n A_n \xrightarrow{\alpha} \widehat{M} \xrightarrow{\widehat{\pi}} \widehat{M''} \to 0$.
10. To check injectivity of $\alpha$, suppose $a = (a_n)_{n \ge 1} \in \varprojlim_n A_n$ satisfies $\alpha(a) = 0$; then $\bar{\iota}_n(a_n) = 0$ for every $n \ge 1$, and injectivity of $\bar{\iota}_n$ forces $a_n = 0$ for all $n$, so $a = 0$.
11. Clearly $\widehat{\pi} \circ \alpha = 0$ because $\pi_n \circ \bar{\iota}_n = 0$ for all $n \ge 1$.
12. Conversely, if $y = (y_n)_{n \ge 1} \in \ker(\widehat{\pi})$, then $\pi_n(y_n) = 0$ for all $n \ge 1$, so by step 8 there exists a unique $a_n \in A_n$ with $\bar{\iota}_n(a_n) = y_n$.
13. For each $n \ge 1$, $\bar{\iota}_n(q_{n+1, n}(a_{n+1})) = p_{n+1, n}^M(\bar{\iota}_{n+1}(a_{n+1})) = p_{n+1, n}^M(y_{n+1}) = y_n = \bar{\iota}_n(a_n)$; injectivity of $\bar{\iota}_n$ gives $q_{n+1, n}(a_{n+1}) = a_n$, so $(a_n) \in \varprojlim_n A_n$ and $\alpha((a_n)) = y$.
14. To verify surjectivity of $\widehat{\pi} : \widehat{M} \to \widehat{M''}$, fix an arbitrary compatible sequence $z = (z_n)_{n \ge 1} \in \widehat{M''}$.
15. We construct a compatible sequence $(y_n)_{n \ge 1} \in \widehat{M}$ lifting $z$ inductively. For $n = 1$, choose any $y_1 \in M/I M$ with $\pi_1(y_1) = z_1$ using surjectivity of $\pi_1$.
16. Given $y_n \in M/I^n M$ with $\pi_n(y_n) = z_n$, choose first an arbitrary lift $w_{n+1} \in M/I^{n+1} M$ of $z_{n+1}$ under $\pi_{n+1}$.
17. Then $\pi_n(p_{n+1, n}^M(w_{n+1}) - y_n) = p_{n+1, n}^{M''}(\pi_{n+1}(w_{n+1})) - z_n = p_{n+1, n}^{M''}(z_{n+1}) - z_n = 0$.
18. By step 8, $p_{n+1, n}^M(w_{n+1}) - y_n = \bar{\iota}_n(d_n)$ for some $d_n \in A_n$.
19. Because the transition map $q_{n+1, n} : A_{n+1} \to A_n$ is surjective, there exists $d_{n+1} \in A_{n+1}$ with $q_{n+1, n}(d_{n+1}) = d_n$.
20. Setting $y_{n+1} := w_{n+1} - \bar{\iota}_{n+1}(d_{n+1}) \in M/I^{n+1} M$ gives $\pi_{n+1}(y_{n+1}) = \pi_{n+1}(w_{n+1}) = z_{n+1}$ and $p_{n+1, n}^M(y_{n+1}) = p_{n+1, n}^M(w_{n+1}) - \bar{\iota}_n(d_n) = y_n$.
21. By induction, $(y_n)_{n \ge 1} \in \widehat{M}$ satisfies $\widehat{\pi}((y_n)) = z$, completing the proof that $0 \to \varprojlim_n A_n \xrightarrow{\alpha} \widehat{M} \xrightarrow{\widehat{\pi}} \widehat{M''} \to 0$ is exact.
22. It remains to show that the canonical map $\phi : \widehat{M'} \to \varprojlim_n A_n$ induced by the projections $\phi_n : M'/I^n M' \to M'/(M' \cap I^n M)$ (arising from $I^n M' \subseteq M' \cap I^n M$) is an isomorphism, since $\widehat{\iota} = \alpha \circ \phi$.
23. Since $R$ is Noetherian and $M$ is finitely generated with submodule $M' \subseteq M$, there exists an integer $c \ge 0$ such that $I^n M \cap M' = I^{n-c}(I^c M \cap M') \subseteq I^{n-c} M'$ for every integer $n \ge c$.
24. For each $m \ge 1$, the inclusion $M' \cap I^{m+c} M \subseteq I^m M'$ induces a well-defined $R$-module homomorphism $\psi_m : A_{m+c} = M'/(M' \cap I^{m+c} M) \to M'/I^m M'$ sending $x + (M' \cap I^{m+c} M) \mapsto x + I^m M'$.
25. For every $m \ge 1$, the maps $\psi_m$ commute with the transition projections: if $x \in M'$, then $p_{m+1, m}^{M'}(\psi_{m+1}(x + (M' \cap I^{m+1+c} M))) = x + I^m M' = \psi_m(q_{m+1+c, m+c}(x + (M' \cap I^{m+1+c} M)))$.
26. Consequently, the family $(\psi_m)_{m \ge 1}$ induces an $R$-module homomorphism $\psi : \varprojlim_n A_n \to \widehat{M'}$ sending $(x_n + (M' \cap I^n M))_{n \ge 1} \mapsto (x_{m+c} + I^m M')_{m \ge 1}$.
27. Check the composite $\psi \circ \phi : \widehat{M'} \to \widehat{M'}$ on any compatible sequence $u = (u_n + I^n M')_{n \ge 1} \in \widehat{M'}$.
28. By definition, $\phi(u) = (u_n + (M' \cap I^n M))_{n \ge 1}$, and therefore $(\psi \circ \phi)(u) = (u_{m+c} + I^m M')_{m \ge 1}$.
29. Because $u$ is a compatible sequence in $\widehat{M'}$, iterating $u_{k+1} - u_k \in I^k M'$ for $k = m, m+1, \dots, m+c-1$ gives $u_{m+c} - u_m \in I^m M'$, so $u_{m+c} + I^m M' = u_m + I^m M'$ for every $m \ge 1$.
30. Hence $(\psi \circ \phi)(u) = u$, showing $\psi \circ \phi = \mathrm{id}_{\widehat{M'}}$.
31. Next check the reverse composite $\phi \circ \psi : \varprojlim_n A_n \to \varprojlim_n A_n$ on any compatible sequence $a = (x_n + (M' \cap I^n M))_{n \ge 1} \in \varprojlim_n A_n$.
32. By definition, $\psi(a) = (x_{m+c} + I^m M')_{m \ge 1}$, and therefore $(\phi \circ \psi)(a) = (x_{m+c} + (M' \cap I^m M))_{m \ge 1}$.
33. Because $a$ is compatible in $\varprojlim_n A_n$, iterating $x_{k+1} - x_k \in M' \cap I^k M$ for $k = m, \dots, m+c-1$ yields $x_{m+c} - x_m \in M' \cap I^m M$, so $x_{m+c} + (M' \cap I^m M) = x_m + (M' \cap I^m M)$ for every $m \ge 1$.
34. Hence $(\phi \circ \psi)(a) = a$, proving $\phi \circ \psi = \mathrm{id}_{\varprojlim_n A_n}$.
35. Thus $\phi : \widehat{M'} \to \varprojlim_n A_n$ is an isomorphism of $R$-modules.
36. Substituting $\widehat{\iota} = \alpha \circ \phi$ into the exact sequence $0 \to \varprojlim_n A_n \xrightarrow{\alpha} \widehat{M} \xrightarrow{\widehat{\pi}} \widehat{M''} \to 0$ from step 21 establishes exactness of $0 \to \widehat{M'} \xrightarrow{\widehat{\iota}} \widehat{M} \xrightarrow{\widehat{\pi}} \widehat{M''} \to 0$.
