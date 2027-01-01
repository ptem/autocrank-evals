+++
title = "Differential curvature identity and covariant exterior vanishing on principal bundles"
kind = "claim"
deps = ["lem-curvature-structure-equation", "lem-graded-bracket-leibniz", "lem-horizontal-bracket-vanishing", "lem-fundamental-vertical-bracket"]
conventions = ["form_bracket"]
+++

## Statement

Let $\pi : P \to M$ be a smooth principal $G$-bundle with connection 1-form $\omega \in \Omega^1(P; \mathfrak{g})$ and curvature 2-form $\Omega = D\omega \in \Omega^2(P; \mathfrak{g})$. Under convention `form_bracket`, $\mathrm{d}\Omega + [\omega \wedge \Omega] = 0$ in $\Omega^3(P; \mathfrak{g})$ and $D\Omega = 0$.

## Proof

1. Let $\pi : P \to M$ be a principal $G$-bundle with Lie algebra $\mathfrak{g}$, connection 1-form $\omega \in \Omega^1(P; \mathfrak{g})$, horizontal projection $h : TP \to HP$, and curvature 2-form $\Omega := D\omega \in \Omega^2(P; \mathfrak{g})$.
2. All exterior derivatives and wedge-bracket products follow `conventions.toml` (`form_bracket`), inherited via `def-principal-connection-curvature`.
3. We prove BOTH the algebraic identity $\mathrm{d}\Omega + [\omega \wedge \Omega] = 0$ in $\Omega^3(P; \mathfrak{g})$ and the covariant vanishing $D\Omega = 0$.
4. Start from the structure equation established in `lem-curvature-structure-equation`: $\Omega = \mathrm{d}\omega + \frac{1}{2} [\omega \wedge \omega]$ in $\Omega^2(P; \mathfrak{g})$.
5. Apply the exterior derivative $\mathrm{d} : \Omega^2(P; \mathfrak{g}) \to \Omega^3(P; \mathfrak{g})$ to both sides of step 4.
6. By linearity of $\mathrm{d}$ and $\mathrm{d}^2 = 0$ on $\mathfrak{g}$-valued forms, we obtain $\mathrm{d}\Omega = \mathrm{d}^2\omega + \frac{1}{2} \mathrm{d}[\omega \wedge \omega] = \frac{1}{2} \mathrm{d}[\omega \wedge \omega]$.
7. Apply the graded Leibniz rule of `lem-graded-bracket-leibniz` to $\alpha = \omega$ ($\deg \alpha = 1$) and $\beta = \omega$ ($\deg \beta = 1$):
8. $\mathrm{d}[\omega \wedge \omega] = [\mathrm{d}\omega \wedge \omega] + (-1)^1 [\omega \wedge \mathrm{d}\omega] = [\mathrm{d}\omega \wedge \omega] - [\omega \wedge \mathrm{d}\omega]$.
9. Next apply the graded symmetry law of `lem-graded-bracket-leibniz`: for $\deg \eta = p$ and $\deg \zeta = q$, $[\eta \wedge \zeta] = -(-1)^{p q} [\zeta \wedge \eta]$.
10. Set $\eta := \mathrm{d}\omega$ ($p = 2$) and $\zeta := \omega$ ($q = 1$), so $p q = 2$ and $-(-1)^{2} = -1$.
11. Therefore $[\mathrm{d}\omega \wedge \omega] = -[\omega \wedge \mathrm{d}\omega]$ in $\Omega^3(P; \mathfrak{g})$.
12. Let us verify step 11 directly against `conventions.toml` (`form_bracket`) on any triple of tangent vectors $(X, Y, Z)$ to make the sign explicit.
13. Under the signed-permutation formula of `form_bracket`, $[\eta \wedge \zeta](X, Y, Z) = [\eta(X, Y), \zeta(Z)] + [\eta(Y, Z), \zeta(X)] + [\eta(Z, X), \zeta(Y)]$.
14. Meanwhile $[\zeta \wedge \eta](X, Y, Z) = [\zeta(X), \eta(Y, Z)] + [\zeta(Y), \eta(Z, X)] + [\zeta(Z), \eta(X, Y)]$.
15. By antisymmetry $[u, v] = -[v, u]$ in the Lie algebra $\mathfrak{g}$, each term in step 13 is the exact negative of the corresponding term in step 14.
16. Hence $[\mathrm{d}\omega \wedge \omega] = -[\omega \wedge \mathrm{d}\omega]$ is confirmed directly from the definition.
17. Substituting step 11 into step 8 gives $\mathrm{d}[\omega \wedge \omega] = -[\omega \wedge \mathrm{d}\omega] - [\omega \wedge \mathrm{d}\omega] = -2 [\omega \wedge \mathrm{d}\omega]$.
18. Dividing by $2$ and substituting into step 6 yields $\mathrm{d}\Omega = -[\omega \wedge \mathrm{d}\omega]$ in $\Omega^3(P; \mathfrak{g})$.
19. Now solve the structure equation of step 4 (`lem-curvature-structure-equation`) for $\mathrm{d}\omega$: we have $\mathrm{d}\omega = \Omega - \frac{1}{2} [\omega \wedge \omega]$.
20. Substitute $\mathrm{d}\omega = \Omega - \frac{1}{2} [\omega \wedge \omega]$ into step 18 and expand by bilinearity of $[\cdot \wedge \cdot]$:
21. $\mathrm{d}\Omega = -[\omega \wedge (\Omega - \frac{1}{2} [\omega \wedge \omega])] = -[\omega \wedge \Omega] + \frac{1}{2} [\omega \wedge [\omega \wedge \omega]]$.
22. We now evaluate the triple wedge-bracket $[\omega \wedge [\omega \wedge \omega]] \in \Omega^3(P; \mathfrak{g})$.
23. By the graded Jacobi identity of `lem-graded-bracket-leibniz`, for any $\mathfrak{g}$-valued 1-form $\omega$, $[\omega \wedge [\omega \wedge \omega]] = 0$.
24. Let us double-check this vanishing directly on any tangent vectors $(X, Y, Z)$ at $p \in P$ using `form_bracket`.
25. By `form_bracket`, $[\omega \wedge \omega](U, V) = [\omega(U), \omega(V)] - [\omega(V), \omega(U)] = 2 [\omega(U), \omega(V)]$.
26. Substituting into the 1-form/2-form wedge-bracket formula of step 14 yields:
27. $[\omega \wedge [\omega \wedge \omega]](X, Y, Z) = 2 [\omega(X), [\omega(Y), \omega(Z)]] + 2 [\omega(Y), [\omega(Z), \omega(X)]] + 2 [\omega(Z), [\omega(X), \omega(Y)]]$.
28. By the Jacobi identity in the Lie algebra $\mathfrak{g}$, the cyclic sum vanishes identically: $[\omega \wedge [\omega \wedge \omega]] = 0$.
29. Substituting $[\omega \wedge [\omega \wedge \omega]] = 0$ into step 21 produces $\mathrm{d}\Omega = -[\omega \wedge \Omega]$.
30. Rearranging yields the structural differential identity $\mathrm{d}\Omega + [\omega \wedge \Omega] = 0$ in $\Omega^3(P; \mathfrak{g})$.
31. Notice also that by the graded symmetry law of step 9 (with $\deg \Omega = 2, \deg \omega = 1$), $[\Omega \wedge \omega] = -[\omega \wedge \Omega]$, so equivalently $\mathrm{d}\Omega = [\Omega \wedge \omega]$.
32. Next deduce the covariant exterior derivative vanishing $D\Omega = 0$ in $\Omega^3(P; \mathfrak{g})$.
33. By `def-principal-connection-curvature`, for any $\mathfrak{g}$-valued $k$-form $\eta$ on $P$, $(D\eta)(X_1, \dots, X_{k+1}) := (\mathrm{d}\eta)(h X_1, \dots, h X_{k+1})$.
34. Fix any point $p \in P$ and any three tangent vectors $X, Y, Z \in T_p P$.
35. Let $X_H := h X$, $Y_H := h Y$, and $Z_H := h Z$ be their horizontal projections in $H_p P = \ker(\omega_p)$.
36. By step 33 applied to the 2-form $\Omega$, we have $(D\Omega)(X, Y, Z) = (\mathrm{d}\Omega)(X_H, Y_H, Z_H)$.
37. Substituting $\mathrm{d}\Omega = -[\omega \wedge \Omega]$ from step 30 gives $(D\Omega)(X, Y, Z) = -[\omega \wedge \Omega](X_H, Y_H, Z_H)$.
38. Apply `lem-horizontal-bracket-vanishing` to the 2-form $\eta := \Omega$ and the horizontal vectors $X_H, Y_H, Z_H \in H_p P$.
39. Because $\omega(X_H) = \omega(Y_H) = \omega(Z_H) = 0$, `lem-horizontal-bracket-vanishing` yields $[\omega \wedge \Omega](X_H, Y_H, Z_H) = 0$.
40. Substituting into step 37 gives $(D\Omega)(X, Y, Z) = 0$ for all $p \in P$ and all $X, Y, Z \in T_p P$.
41. Hence $D\Omega = 0$ identically on $P$.
42. Verify that every upstream hypothesis was satisfied: $\omega$ is a connection 1-form on the principal $G$-bundle $P \to M$, so `lem-curvature-structure-equation` holds unconditionally.
43. Verify factor-of-2 consistency across all cards: in `conventions.toml`, $(\mathrm{d}\alpha)(X, Y) = X(\alpha(Y)) - Y(\alpha(X)) - \alpha([X, Y])$ (no $1/2$ factor) and $[\omega \wedge \omega](X, Y) = 2 [\omega(X), \omega(Y)]$, matching $\Omega = \mathrm{d}\omega + \frac{1}{2} [\omega \wedge \omega]$ (`lem-curvature-structure-equation`).
44. Thus both $\mathrm{d}\Omega + [\omega \wedge \Omega] = 0$ and $D\Omega = 0$ hold on $P$, completing the proof.
