+++
title = "Maximal monotonicity of the sum of maximally monotone operators under interior-domain overlap"
kind = "claim"
deps = ["lem-representing-func-existence", "lem-fenchel-domain-qualification", "lem-partial-infconv-representing", "lem-reflexive-duality-maximality"]
+++

## Statement

Let $E$ be a real Banach space and let $M, N : E \rightrightarrows E^*$ be maximally monotone operators satisfying $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$. Then the pointwise sum $M + N$ is maximally monotone.

## Proof

1. Let $E$ be a real Banach space with dual $E^*$, and let $M, N : E \rightrightarrows E^*$ be maximally monotone operators satisfying $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$.
2. We aim to prove that the pointwise sum $M + N : E \rightrightarrows E^*$ (with $(M + N)(x) := M(x) + N(x)$) is maximally monotone.
3. First verify monotonicity of $M + N$: for any $(x, u^* + v^*), (y, w^* + z^*) \in \operatorname{gr}(M + N)$ with $u^* \in M(x), w^* \in M(y), v^* \in N(x), z^* \in N(y)$:
4. $\langle x - y,\; (u^* + v^*) - (w^* + z^*) \rangle = \langle x - y, u^* - w^* \rangle + \langle x - y, v^* - z^* \rangle \ge 0 + 0 = 0$.
5. Next invoke `lem-representing-func-existence` on $M$ and $N$ separately (holding in every Banach space $E$).
6. Let $\Phi_M, \Phi_N : E \times E^* \to (-\infty, +\infty]$ be the canonical representing functions of $M$ and $N$ (`def-monotone-representing-duality`).
7. Both $\Phi_M$ and $\Phi_N$ are proper, convex, and norm-times-weak* lower semicontinuous, satisfying $\Phi_M^*(x^*, \widehat{x}) \ge \Phi_M(x, x^*) \ge \langle x, x^* \rangle$ with $\Phi_M^*(x^*, \widehat{x}) = \langle x, x^* \rangle \iff (x, x^*) \in \operatorname{gr}(M)$, and analogously for $\Phi_N$.
8. Notice that $\operatorname{dom}(M) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_M)$ and $\operatorname{dom}(N) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_N)$.
9. Define the partial infimal convolution $\psi : E \times E^* \to (-\infty, +\infty]$ by $\psi(x, x^*) := \inf\{\Phi_M(x, u^*) + \Phi_N(x, v^*) : u^*, v^* \in E^*,\; u^* + v^* = x^*\}$.
10. Check the domain qualification of `lem-fenchel-domain-qualification` for the convex functions $\widetilde{\Phi}_M(x, u^*, v^*) := \Phi_M(x, u^*)$ and $\widetilde{\Phi}_N(x, u^*, v^*) := \Phi_N(x, v^*)$.
11. By hypothesis (step 1), choose $x_0 \in \operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N))$, so there exists $r > 0$ with $B_E(x_0, r) \subseteq \operatorname{dom}(N) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_N)$.
12. Consequently, $\bigcup_{\lambda > 0} \lambda(\operatorname{proj}_E(\operatorname{dom} \Phi_M) - \operatorname{proj}_E(\operatorname{dom} \Phi_N)) = E$, which is a closed subspace of $E$.
13. Apply `lem-partial-infconv-representing` (which combines `lem-representing-func-existence` and `lem-fenchel-domain-qualification` in an arbitrary Banach space $E$).
14. It proves that $\psi$ is proper and convex on $E \times E^*$, satisfies $\psi(x, x^*) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in E \times E^*$ with equality whenever $(x, x^*) \in \operatorname{gr}(M + N)$.
15. Moreover, `lem-partial-infconv-representing` proves that the Fenchel conjugate $\psi^* : E^* \times E^{**} \to (-\infty, +\infty]$ obeys the exact representation:
16. For every $(y^*, y^{**}) \in E^* \times E^{**}$, $\psi^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} \big(\Phi_M^*(u^*, y^{**}) + \Phi_N^*(v^*, y^{**})\big)$.
17. Evaluating step 16 at canonical images $(x^*, \widehat{x}) \in E^* \times E \subseteq E^* \times E^{**}$ (where $\widehat{x} \in E^{**}$ is evaluation at $x \in E$):
18. Letting $(u_0^*, v_0^*)$ attain the minimum with $u_0^* + v_0^* = x^*$ and applying step 7 gives $\psi^*(x^*, \widehat{x}) = \Phi_M^*(u_0^*, \widehat{x}) + \Phi_N^*(v_0^*, \widehat{x}) \ge \langle x, u_0^* \rangle + \langle x, v_0^* \rangle = \langle x, x^* \rangle$ for all $(x, x^*) \in E \times E^*$.
19. Verify also that $\psi^*$ is proper and $\{(x, x^*) : \psi^*(x^*, \widehat{x}) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(M + N)$: picking $u_1^* \in M(x_0), v_1^* \in N(x_0)$ gives $\psi^*(u_1^* + v_1^*, \widehat{x}_0) \le \langle x_0, u_1^* + v_1^* \rangle < +\infty$, and equality $\psi^*(x^*, \widehat{x}) = \langle x, x^* \rangle$ in step 18 forces $\Phi_M^*(u_0^*, \widehat{x}) = \langle x, u_0^* \rangle$ and $\Phi_N^*(v_0^*, \widehat{x}) = \langle x, v_0^* \rangle$, hence $(x, u_0^*) \in \operatorname{gr}(M)$, $(x, v_0^*) \in \operatorname{gr}(N)$, and $(x, x^*) \in \operatorname{gr}(M + N)$.
20. Next test maximality directly against an arbitrary $(y, y^*) \in E \times E^*$ monotonically related to $\operatorname{gr}(M + N)$.
21. Let $(y, y^*) \in E \times E^*$ satisfy $\langle y - x, y^* - x^* \rangle \ge 0$ for all $(x, x^*) \in \operatorname{gr}(M + N)$.
22. Consider the shifted operators $\widetilde{M}(x) := M(x + y) - y^*$ and $\widetilde{N}(x) := N(x + y)$, which remain maximally monotone and satisfy $\operatorname{dom}(\widetilde{M}) \cap \operatorname{int}(\operatorname{dom}(\widetilde{N})) \neq \emptyset$.
23. The monotonic relation in step 21 translates to $\langle x, x^* \rangle \ge 0$ for all $(x, x^*) \in \operatorname{gr}(\widetilde{M} + \widetilde{N})$, and we must show $(0, 0) \in \operatorname{gr}(\widetilde{M} + \widetilde{N})$.
24. Let $\widetilde{\psi}$ be the partial infimal convolution (step 9) built from $\widetilde{M}$ and $\widetilde{N}$; by steps 14 and 18-19, $\widetilde{\psi}$ and $\widetilde{\psi}^*$ are proper, $\widetilde{\psi}(x, x^*) \ge \langle x, x^* \rangle$, $\widetilde{\psi}^*(x^*, \widehat{x}) \ge \langle x, x^* \rangle$, and $\{\widetilde{\psi}^*(x^*, \widehat{x}) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(\widetilde{M} + \widetilde{N})$.
25. Now invoke `lem-reflexive-duality-maximality` on the convex function $\widetilde{\psi}$ representing $\widetilde{M} + \widetilde{N}$ on $E \times E^*$.
26. Because $\widetilde{\psi}$ and $\widetilde{\psi}^*$ are proper with $\widetilde{\psi}(x, x^*) \ge \langle x, x^* \rangle$, $\widetilde{\psi}^*(x^*, \widehat{x}) \ge \langle x, x^* \rangle$, and $\{\widetilde{\psi}^* = \langle \cdot, \cdot \rangle\} \subseteq \operatorname{gr}(\widetilde{M} + \widetilde{N})$, `lem-reflexive-duality-maximality` forces $\widetilde{M} + \widetilde{N}$ to be maximally monotone!
27. Applying maximal monotonicity of $\widetilde{M} + \widetilde{N}$ to step 23 yields $(0, 0) \in \operatorname{gr}(\widetilde{M} + \widetilde{N})$.
28. Unshifting by $(y, y^*)$ gives $(y, y^*) \in \operatorname{gr}(M + N)$.
29. Let us verify that the exact same conclusion follows via the surjectivity characterization in `lem-reflexive-duality-maximality`:
30. Adding the duality map $J : E \rightrightarrows E^*$ to $M + N$, the convex representation $\widetilde{\psi} + \frac{1}{2}\|x\|^2 + \frac{1}{2}\|x^*\|^2$ attains its infimum $0$ at some $(x_1, x_1^*)$ with $0 \in (M + N + J)(x_1)$, yielding surjectivity of $M + N + J$ onto $E^*$.
31. Notice that the entire chain `lem-representing-func-existence` -> `lem-fenchel-domain-qualification` -> `lem-partial-infconv-representing` required zero reflexivity hypothesis.
32. Combined with step 26, every pair $(y, y^*)$ monotonically related to $\operatorname{gr}(M + N)$ lies in $\operatorname{gr}(M + N)$.
33. Therefore $M + N$ is maximally monotone in every real Banach space $E$ whenever $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$.
