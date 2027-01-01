+++
title = "Good reduction criterion for elliptic curves via completion of the maximal unramified extension"
kind = "claim"
deps = ["lem-unramified-extension-dvr", "lem-minimal-model-unramified-invariance", "lem-finite-component-group-index", "lem-formal-group-prime-to-p-torsion", "lem-bad-reduction-torsion-rank"]
+++

## Statement

Let $(K, v)$ be a complete discrete valuation field with perfect residue field $k$ of characteristic $p \ge 0$, let $\ell \neq p$ be a prime, and let $E / K$ be an elliptic curve. If $E[\ell^n] \subseteq E(K^{\mathrm{nr}})$ for every integer $n \ge 1$, then $E$ has good reduction over $K$.

## Proof

1. Let $(K, v)$ be a complete discrete valuation field with perfect residue field $k$ of characteristic $p \ge 0$, let $\ell \neq p$ be a prime, and let $E / K$ be an elliptic curve.
2. Assume that $E[\ell^n] \subseteq E(K^{\mathrm{nr}})$ for every integer $n \ge 1$, where $K^{\mathrm{nr}}$ is the maximal unramified extension of $K$.
3. Fix a minimal Weierstrass model for $E$ over $\mathcal{O}_K$ with uniformizer $\pi$, and let $\widetilde{E} / k$ be its reduction.
4. By `lem-unramified-extension-dvr`, $K^{\mathrm{nr}}$ is a discrete valuation field extending $K$ with uniformizer $\pi$ and algebraically closed residue field $\bar{k}$, but $K^{\mathrm{nr}}$ need NOT be complete when $[\bar{k} : k] = \infty$.
5. Therefore, pass further to the completion $L := \widehat{K^{\mathrm{nr}}}$ of $K^{\mathrm{nr}}$ with respect to its discrete valuation $v$.
6. Verify the valuation properties of $L$: completion of any discrete valuation field $(K^{\mathrm{nr}}, v)$ is a **complete** discrete valuation field $(L, v)$ with the exact same value group $\mathbb{Z}$, the same uniformizer $\pi$, and the same residue field $\mathcal{O}_L / \pi \mathcal{O}_L \cong \mathcal{O}_{K^{\mathrm{nr}}} / \pi \mathcal{O}_{K^{\mathrm{nr}}} = \bar{k}$ (which is algebraically closed, hence perfect).
7. Verify minimality of our fixed Weierstrass equation for $E$ over $\mathcal{O}_L$ using `lem-minimal-model-unramified-invariance`:
8. Because $K \hookrightarrow L = \widehat{K^{\mathrm{nr}}}$ has ramification index $e = 1$ (same uniformizer $\pi$, step 6) and $k$ is perfect, `lem-minimal-model-unramified-invariance` guarantees that our minimal Weierstrass model over $\mathcal{O}_K$ remains minimal over $\mathcal{O}_L$.
9. Thus $v(\Delta)$ is unchanged and the reduced minimal curve over $\bar{k}$ is the base change $\widetilde{E} / \bar{k}$.
10. In particular, $E$ has good reduction over $K$ if and only if $E$ has good reduction over $L$ (i.e. $\widetilde{E} / \bar{k}$ is nonsingular).
11. Suppose for contradiction that $E$ has bad reduction over $K$, so $\widetilde{E} / \bar{k}$ is singular.
12. Because $K^{\mathrm{nr}} \subseteq L$, step 2 gives $E[\ell^n] \subseteq E(K^{\mathrm{nr}}) \subseteq E(L)$ for every integer $n \ge 1$.
13. Consider the subgroup $E_0(L) \subseteq E(L)$ of points reducing to $\widetilde{E}_{\mathrm{ns}}(\bar{k})$ and the reduction kernel $E_1(L) = \ker(E_0(L) \to \widetilde{E}_{\mathrm{ns}}(\bar{k}))$.
14. Apply `lem-formal-group-prime-to-p-torsion` to the discrete valuation field $(L, v)$ (residue characteristic $p \neq \ell$):
15. We obtain $E_1(L)[\ell^n] = 0$, so the reduction map restricts to an INJECTION $E_0(L)[\ell^n] \hookrightarrow \widetilde{E}_{\mathrm{ns}}(\bar{k})[\ell^n]$ for every $n \ge 1$.
16. Apply `lem-bad-reduction-torsion-rank` to the singular reduced curve $\widetilde{E} / \bar{k}$ (with $\ell \neq p$):
17. It yields $|\widetilde{E}_{\mathrm{ns}}(\bar{k})[\ell^n]| \le \ell^n$, so step 15 gives $|E_0(L)[\ell^n]| \le \ell^n$ for every $n \ge 1$.
18. Meanwhile, since $\operatorname{char}(L) \neq \ell$ and $E(\overline{L})[\ell^n] = E[\ell^n] \subseteq E(L)$ (step 12), `lem-bad-reduction-torsion-rank` gives $|E(L)[\ell^n]| = \ell^{2n}$ for every $n \ge 1$.
19. Now invoke `lem-finite-component-group-index` on the **complete** discrete valuation field $(L, v)$ (whose completeness and perfect residue field $\bar{k}$ were verified in step 6!).
20. Therefore the index $c := [E(L) : E_0(L)]$ is FINITE and independent of $n$.
21. Restrict the quotient map $E(L) \to E(L) / E_0(L)$ to the $\ell^n$-torsion subgroup $E(L)[\ell^n]$, calling the restriction $\phi_n : E(L)[\ell^n] \to E(L) / E_0(L)$.
22. Its kernel is $\ker(\phi_n) = E(L)[\ell^n] \cap E_0(L) = E_0(L)[\ell^n]$, and its image has size $|\operatorname{im}(\phi_n)| \le |E(L) / E_0(L)| = c$.
23. By the first isomorphism theorem, $|E(L)[\ell^n]| = |\ker(\phi_n)| \cdot |\operatorname{im}(\phi_n)| \le |E_0(L)[\ell^n]| \cdot c$.
24. Substituting steps 17, 18, and 20 yields $\ell^{2n} \le \ell^n \cdot c$ for every integer $n \ge 1$.
25. Dividing by $\ell^n > 0$ gives $\ell^n \le c$ for every $n \ge 1$.
26. Since $\ell \ge 2$ and $c < \infty$ is fixed independently of $n$, taking $n > \log_\ell(c)$ gives a contradiction.
27. Note also that $E_0(K^{\mathrm{nr}}) = E_0(L) \cap E(K^{\mathrm{nr}})$ gives $[E(K^{\mathrm{nr}}) : E_0(K^{\mathrm{nr}})] \le [E(L) : E_0(L)] = c < \infty$ as a direct corollary, without ever assuming $K^{\mathrm{nr}}$ itself is complete.
28. Therefore $\widetilde{E} / \bar{k}$ must be nonsingular, so $E$ has good reduction over $K$, completing the proof.
