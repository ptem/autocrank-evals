+++
title = "Good reduction criterion for elliptic curves from unramified l-power torsion"
kind = "claim"
deps = ["lem-unramified-extension-dvr", "lem-minimal-model-unramified-invariance", "lem-finite-component-group-index", "lem-formal-group-prime-to-p-torsion", "lem-bad-reduction-torsion-rank"]

[[checks]]
id = "check-elliptic-reduction-torsion"
kind = "sanity"
path = "checks/check-elliptic-reduction-torsion.py"
desc = "Directly enumerate E_ns(F_{p^2})[ell] across good, multiplicative, and additive Weierstrass reductions"
+++

## Statement

Let $(K, v)$ be a complete discrete valuation field with perfect residue field $k$ of characteristic $p \ge 0$, let $\ell \neq p$ be a prime, and let $E / K$ be an elliptic curve. If $E[\ell^n] \subseteq E(K^{\mathrm{nr}})$ for every integer $n \ge 1$, then $E$ has good reduction over $K$.

## Proof

1. Let $(K, v)$ be a complete discrete valuation field with perfect residue field $k$ of characteristic $p \ge 0$, and let $E / K$ be an elliptic curve.
2. Fix a prime $\ell \neq p$ (if $p = 0$, any prime $\ell$). Assume that the $\ell$-adic Galois action on $T_\ell(E)$ is unramified, meaning $E[\ell^n] \subseteq E(K^{\mathrm{nr}})$ for every integer $n \ge 1$, where $K^{\mathrm{nr}}$ is the maximal unramified extension of $K$.
3. We must prove that $E$ has good reduction over $K$ (equivalently, that the reduced Weierstrass curve $\widetilde{E} / k$ of a minimal model is nonsingular).
4. Fix a minimal Weierstrass equation for $E$ over the valuation ring $\mathcal{O}_K$ with uniformizer $\pi$.
5. Pass to the maximal unramified extension $K^{\mathrm{nr}} / K$.
6. Apply `lem-unramified-extension-dvr` to $(K, v)$:
7. It shows that $K^{\mathrm{nr}}$ is a discrete valuation field extending $(K, v)$ with the exact same uniformizer $\pi$ and algebraically closed residue field $\bar{k}$.
8. Apply `lem-minimal-model-unramified-invariance` to the unramified extension $K \hookrightarrow K^{\mathrm{nr}}$ (which has ramification index $e = 1$, preserving the uniformizer $\pi$, by step 7).
9. It ensures that our fixed minimal Weierstrass equation over $\mathcal{O}_K$ remains minimal over $\mathcal{O}_{K^{\mathrm{nr}}}$, with the same discriminant valuation $v(\Delta)$ and reduced curve $\widetilde{E} / \bar{k}$.
10. In particular, $E$ has good reduction over $K$ if and only if $E$ has good reduction over $K^{\mathrm{nr}}$ (i.e. $\widetilde{E} / \bar{k}$ is nonsingular).
11. Suppose for contradiction that $E$ has bad reduction over $K$, so the reduced curve $\widetilde{E} / \bar{k}$ is singular (having either a node or a cusp).
12. Recall from `def-local-elliptic-reduction` the filtration $E_1(K^{\mathrm{nr}}) \subseteq E_0(K^{\mathrm{nr}}) \subseteq E(K^{\mathrm{nr}})$, where $E_0(K^{\mathrm{nr}})$ consists of points reducing to $\widetilde{E}_{\mathrm{ns}}(\bar{k})$ and $E_1(K^{\mathrm{nr}})$ is the kernel of reduction.
13. Consider the reduction homomorphism $\mathrm{red} : E_0(K^{\mathrm{nr}}) \to \widetilde{E}_{\mathrm{ns}}(\bar{k})$, whose kernel is $E_1(K^{\mathrm{nr}})$.
14. Restrict $\mathrm{red}$ to the $\ell^n$-torsion subgroup $E_0(K^{\mathrm{nr}})[\ell^n]$ for an arbitrary integer $n \ge 1$.
15. Apply `lem-formal-group-prime-to-p-torsion` to the discrete valuation field $F = K^{\mathrm{nr}}$ (residue characteristic $p \neq \ell$):
16. We obtain $E_1(K^{\mathrm{nr}})[\ell^n] = 0$, so the restricted reduction map $E_0(K^{\mathrm{nr}})[\ell^n] \hookrightarrow \widetilde{E}_{\mathrm{ns}}(\bar{k})[\ell^n]$ is INJECTIVE for every $n \ge 1$.
17. Next apply `lem-bad-reduction-torsion-rank` to the singular reduced curve $\widetilde{E}$ over the algebraically closed field $\bar{k}$ of characteristic $p \neq \ell$:
18. Because $\widetilde{E}$ is singular, $|\widetilde{E}_{\mathrm{ns}}(\bar{k})[\ell^n]| \le \ell^n$ (specifically $\ell^n$ for multiplicative reduction and $1$ for additive reduction).
19. Combining injectivity (step 16) with step 18 yields the uniform torsion bound $|E_0(K^{\mathrm{nr}})[\ell^n]| \le \ell^n$ for every $n \ge 1$.
20. On the other hand, by our unramifiedness hypothesis (step 2), the entire $\ell^n$-torsion group $E(\overline{K})[\ell^n]$ is contained in $E(K^{\mathrm{nr}})$.
21. Since $\operatorname{char}(K)$ does not divide $\ell$ (as $\operatorname{char}(K) = 0$ or $\operatorname{char}(K) = p \neq \ell$), `lem-bad-reduction-torsion-rank` gives $|E(K^{\mathrm{nr}})[\ell^n]| = |E(\overline{K})[\ell^n]| = \ell^{2n}$ for every $n \ge 1$.
22. Now examine the quotient group $E(K^{\mathrm{nr}}) / E_0(K^{\mathrm{nr}})$.
23. Applying `lem-finite-component-group-index` to the elliptic curve $E$ over the discrete valuation field $F = K^{\mathrm{nr}}$ (which is an unramified extension of the complete field $K$ with algebraically closed residue field $\bar{k}$):
24. We obtain that the component-group index $c := [E(K^{\mathrm{nr}}) : E_0(K^{\mathrm{nr}})]$ is FINITE (independent of $n$).
25. Consider the canonical group homomorphism $\phi_n : E(K^{\mathrm{nr}})[\ell^n] \to E(K^{\mathrm{nr}}) / E_0(K^{\mathrm{nr}})$ obtained by restricting the quotient map.
26. Clearly $\ker(\phi_n) = E(K^{\mathrm{nr}})[\ell^n] \cap E_0(K^{\mathrm{nr}}) = E_0(K^{\mathrm{nr}})[\ell^n]$.
27. By the first isomorphism theorem, $|E(K^{\mathrm{nr}})[\ell^n]| = |\ker(\phi_n)| \cdot |\operatorname{im}(\phi_n)| \le |E_0(K^{\mathrm{nr}})[\ell^n]| \cdot [E(K^{\mathrm{nr}}) : E_0(K^{\mathrm{nr}})]$.
28. Substituting steps 19, 21, and 24 into step 27 yields $\ell^{2n} \le \ell^n \cdot c$ for every integer $n \ge 1$.
29. Dividing both sides by $\ell^n > 0$ gives $\ell^n \le c$ for every $n \ge 1$.
30. Since $\ell \ge 2$ and $c < \infty$ is fixed independently of $n$, choosing $n > \log_\ell(c)$ yields a contradiction.
31. Therefore our assumption in step 11 is false: $\widetilde{E} / \bar{k}$ must be nonsingular, so $E$ has good reduction over $K$.
32. Notice also that no assumption on finiteness of $k$ was needed, only that $k$ is perfect (so $K^{\mathrm{nr}}$ has algebraically closed residue field $\bar{k}$).
33. This completes the proof that unramified $\ell$-adic torsion implies good reduction.
