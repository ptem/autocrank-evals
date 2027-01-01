+++
title = "Maximal monotonicity of the sum of maximally monotone operators under interior-domain overlap"
kind = "claim"
deps = ["lem-representing-func-existence", "lem-fenchel-domain-qualification", "lem-partial-infconv-representing", "lem-reflexive-duality-maximality"]
+++

## Statement

Let $X$ be a real Banach space and let $A, B : X \rightrightarrows X^*$ be maximally monotone operators satisfying $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$. Then the pointwise sum $A + B$ is maximally monotone.

## Proof

1. Let $X$ be a real Banach space with dual $X^*$, and let $A, B : X \rightrightarrows X^*$ be maximally monotone operators satisfying $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$.
2. We aim to prove that the pointwise sum $A + B : X \rightrightarrows X^*$ (with $(A + B)(x) := A(x) + B(x)$) is maximally monotone.
3. First verify monotonicity of $A + B$: for any $(x, u^* + v^*), (y, w^* + z^*) \in \operatorname{gr}(A + B)$ with $u^* \in A(x), w^* \in A(y), v^* \in B(x), z^* \in B(y)$:
4. $\langle x - y,\; (u^* + v^*) - (w^* + z^*) \rangle = \langle x - y, u^* - w^* \rangle + \langle x - y, v^* - z^* \rangle \ge 0 + 0 = 0$.
5. Next invoke `lem-representing-func-existence` on $A$ and $B$ separately (holding in every Banach space $X$).
6. Let $F_A, F_B : X \times X^* \to (-\infty, +\infty]$ be the canonical representing functions of $A$ and $B$ (`def-monotone-representing-duality`).
7. Both $F_A$ and $F_B$ are proper, convex, and norm-times-weak* lower semicontinuous, satisfying $F_A^*(x^*, \widehat{x}) \ge F_A(x, x^*) \ge \langle x, x^* \rangle$ with $F_A^*(x^*, \widehat{x}) = \langle x, x^* \rangle \iff (x, x^*) \in \operatorname{gr}(A)$, and analogously for $F_B$.
8. Notice that $\operatorname{dom}(A) \subseteq \operatorname{proj}_X(\operatorname{dom} F_A)$ and $\operatorname{dom}(B) \subseteq \operatorname{proj}_X(\operatorname{dom} F_B)$.
9. Define the partial infimal convolution $h : X \times X^* \to (-\infty, +\infty]$ by $h(x, x^*) := \inf\{F_A(x, u^*) + F_B(x, v^*) : u^*, v^* \in X^*,\; u^* + v^* = x^*\}$.
10. Check the domain qualification of `lem-fenchel-domain-qualification` for the convex functions $\widetilde{F}_A(x, u^*, v^*) := F_A(x, u^*)$ and $\widetilde{F}_B(x, u^*, v^*) := F_B(x, v^*)$.
11. By hypothesis (step 1), choose $x_0 \in \operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B))$, so there exists $r > 0$ with $B_X(x_0, r) \subseteq \operatorname{dom}(B) \subseteq \operatorname{proj}_X(\operatorname{dom} F_B)$.
12. Consequently, $\bigcup_{\lambda > 0} \lambda(\operatorname{proj}_X(\operatorname{dom} F_A) - \operatorname{proj}_X(\operatorname{dom} F_B)) = X$, which is a closed subspace of $X$.
13. Apply `lem-partial-infconv-representing` (which combines `lem-representing-func-existence` and `lem-fenchel-domain-qualification` in an arbitrary Banach space $X$).
14. It proves that $h$ is proper and convex on $X \times X^*$, satisfies $h(x, x^*) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in X \times X^*$ with equality whenever $(x, x^*) \in \operatorname{gr}(A + B)$.
15. Moreover, `lem-partial-infconv-representing` proves that the Fenchel conjugate $h^* : X^* \times X^{**} \to (-\infty, +\infty]$ obeys the exact representation:
16. For every $(y^*, y^{**}) \in X^* \times X^{**}$, $h^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} \big(F_A^*(u^*, y^{**}) + F_B^*(v^*, y^{**})\big)$.
17. Evaluating step 16 at canonical images $(x^*, \widehat{x}) \in X^* \times X \subseteq X^* \times X^{**}$ (where $\widehat{x} \in X^{**}$ is evaluation at $x \in X$):
18. Letting $(u_0^*, v_0^*)$ attain the minimum with $u_0^* + v_0^* = x^*$ and applying step 7 gives $h^*(x^*, \widehat{x}) = F_A^*(u_0^*, \widehat{x}) + F_B^*(v_0^*, \widehat{x}) \ge \langle x, u_0^* \rangle + \langle x, v_0^* \rangle = \langle x, x^* \rangle$ for all $(x, x^*) \in X \times X^*$.
19. Verify also that $h^*$ is proper and $\{(x, x^*) : h^*(x^*, \widehat{x}) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(A + B)$: picking $u_1^* \in A(x_0), v_1^* \in B(x_0)$ gives $h^*(u_1^* + v_1^*, \widehat{x}_0) \le \langle x_0, u_1^* + v_1^* \rangle < +\infty$, and equality $h^*(x^*, \widehat{x}) = \langle x, x^* \rangle$ in step 18 forces $F_A^*(u_0^*, \widehat{x}) = \langle x, u_0^* \rangle$ and $F_B^*(v_0^*, \widehat{x}) = \langle x, v_0^* \rangle$, hence $(x, u_0^*) \in \operatorname{gr}(A)$, $(x, v_0^*) \in \operatorname{gr}(B)$, and $(x, x^*) \in \operatorname{gr}(A + B)$.
20. Next test maximality directly against an arbitrary $(y, y^*) \in X \times X^*$ monotonically related to $\operatorname{gr}(A + B)$.
21. Let $(y, y^*) \in X \times X^*$ satisfy $\langle y - x, y^* - x^* \rangle \ge 0$ for all $(x, x^*) \in \operatorname{gr}(A + B)$.
22. Consider the shifted operators $\widetilde{A}(x) := A(x + y) - y^*$ and $\widetilde{B}(x) := B(x + y)$, which remain maximally monotone and satisfy $\operatorname{dom}(\widetilde{A}) \cap \operatorname{int}(\operatorname{dom}(\widetilde{B})) \neq \emptyset$.
23. The monotonic relation in step 21 translates to $\langle x, x^* \rangle \ge 0$ for all $(x, x^*) \in \operatorname{gr}(\widetilde{A} + \widetilde{B})$, and we must show $(0, 0) \in \operatorname{gr}(\widetilde{A} + \widetilde{B})$.
24. Let $\widetilde{h}$ be the partial infimal convolution (step 9) built from $\widetilde{A}$ and $\widetilde{B}$; by steps 14 and 18-19, $\widetilde{h}$ and $\widetilde{h}^*$ are proper, $\widetilde{h}(x, x^*) \ge \langle x, x^* \rangle$, $\widetilde{h}^*(x^*, \widehat{x}) \ge \langle x, x^* \rangle$, and $\{\widetilde{h}^*(x^*, \widehat{x}) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(\widetilde{A} + \widetilde{B})$.
25. Now invoke `lem-reflexive-duality-maximality` on the convex function $\widetilde{h}$ representing $\widetilde{A} + \widetilde{B}$ on $X \times X^*$.
26. Because $\widetilde{h}$ and $\widetilde{h}^*$ are proper with $\widetilde{h}(x, x^*) \ge \langle x, x^* \rangle$, $\widetilde{h}^*(x^*, \widehat{x}) \ge \langle x, x^* \rangle$, and $\{\widetilde{h}^* = \langle \cdot, \cdot \rangle\} \subseteq \operatorname{gr}(\widetilde{A} + \widetilde{B})$, `lem-reflexive-duality-maximality` forces $\widetilde{A} + \widetilde{B}$ to be maximally monotone!
27. Applying maximal monotonicity of $\widetilde{A} + \widetilde{B}$ to step 23 yields $(0, 0) \in \operatorname{gr}(\widetilde{A} + \widetilde{B})$.
28. Unshifting by $(y, y^*)$ gives $(y, y^*) \in \operatorname{gr}(A + B)$.
29. Let us verify that the exact same conclusion follows via the surjectivity characterization in `lem-reflexive-duality-maximality`:
30. Adding the duality map $J : X \rightrightarrows X^*$ to $A + B$, the convex representation $\widetilde{h} + \frac{1}{2}\|x\|^2 + \frac{1}{2}\|x^*\|^2$ attains its infimum $0$ at some $(x_1, x_1^*)$ with $0 \in (A + B + J)(x_1)$, yielding surjectivity of $A + B + J$ onto $X^*$.
31. Notice that the entire chain `lem-representing-func-existence` -> `lem-fenchel-domain-qualification` -> `lem-partial-infconv-representing` required zero reflexivity hypothesis.
32. Combined with step 26, every pair $(y, y^*)$ monotonically related to $\operatorname{gr}(A + B)$ lies in $\operatorname{gr}(A + B)$.
33. Therefore $A + B$ is maximally monotone in every real Banach space $X$ whenever $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$.
