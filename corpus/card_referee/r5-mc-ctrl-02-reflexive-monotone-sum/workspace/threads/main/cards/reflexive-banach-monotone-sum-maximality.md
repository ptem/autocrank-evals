+++
title = "Maximal monotonicity of sums of maximally monotone operators in reflexive Banach spaces"
kind = "claim"
deps = ["lem-representing-func-existence", "lem-fenchel-domain-qualification", "lem-partial-infconv-representing", "lem-reflexive-duality-maximality"]
+++

## Statement

Let $X$ be a reflexive real Banach space and let $A, B : X \rightrightarrows X^*$ be maximally monotone operators satisfying $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$. Then the pointwise sum $A + B$ is maximally monotone.

## Proof

1. Let $X$ be a **reflexive** real Banach space ($X = X^{**}$ under canonical evaluation), and let $A, B : X \rightrightarrows X^*$ be maximally monotone operators with $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$.
2. First verify monotonicity of $A + B$: for $(x, u^* + v^*), (y, w^* + z^*) \in \operatorname{gr}(A + B)$ with $u^* \in A(x), w^* \in A(y), v^* \in B(x), z^* \in B(y)$:
3. $\langle x - y,\; (u^* + v^*) - (w^* + z^*) \rangle = \langle x - y, u^* - w^* \rangle + \langle x - y, v^* - z^* \rangle \ge 0$.
4. Invoke `lem-representing-func-existence` on $A$ and $B$ to obtain their canonical convex representing functions $F_A, F_B : X \times X^* \to (-\infty, +\infty]$.
5. Both $F_A$ and $F_B$ are proper, convex, and lower semicontinuous, satisfying $F_A^*(x^*, \widehat{x}) \ge F_A(x, x^*) \ge \langle x, x^* \rangle$ with $F_A^*(x^*, \widehat{x}) = \langle x, x^* \rangle \iff F_A(x, x^*) = \langle x, x^* \rangle \iff (x, x^*) \in \operatorname{gr}(A)$, and similarly for $F_B$.
6. Define the partial infimal convolution $h(x, x^*) := \inf\{F_A(x, u^*) + F_B(x, v^*) : u^*, v^* \in X^*,\; u^* + v^* = x^*\}$.
7. Verify the interior-domain qualification explicitly: fix $x_0 \in \operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B))$ and $r > 0$ with $B_X(x_0, r) \subseteq \operatorname{dom}(B)$.
8. Since $\operatorname{dom}(A) \subseteq \operatorname{proj}_X(\operatorname{dom} F_A)$ and $\operatorname{dom}(B) \subseteq \operatorname{proj}_X(\operatorname{dom} F_B)$, we have $B_X(0, r) \subseteq \operatorname{proj}_X(\operatorname{dom} F_A) - \operatorname{proj}_X(\operatorname{dom} F_B)$.
9. Hence $\bigcup_{\lambda > 0} \lambda(\operatorname{proj}_X(\operatorname{dom} F_A) - \operatorname{proj}_X(\operatorname{dom} F_B)) = X$, which is a closed subspace.
10. Apply `lem-partial-infconv-representing` (whose qualification holds by steps 7-9):
11. It proves $h$ is proper and convex on $X \times X^*$ and obeys $h(x, x^*) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in X \times X^*$ with equality on $\operatorname{gr}(A + B)$.
12. Furthermore, for every $(y^*, y^{**}) \in X^* \times X^{**}$, `lem-partial-infconv-representing` gives:
13. $h^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} \big(F_A^*(u^*, y^{**}) + F_B^*(v^*, y^{**})\big)$.
14. Now use **reflexivity** of $X$ (step 1): every $y^{**} \in X^{**}$ is canonically identified with a unique $x \in X$ via $y^{**} = \widehat{x}$.
15. Evaluating step 13 at $(x^*, x) \in X^* \times X = X^* \times X^{**}$, let $(u_0^*, v_0^*)$ attain the minimum with $u_0^* + v_0^* = x^*$.
16. Applying step 5 to $F_A^*(u_0^*, x)$ and $F_B^*(v_0^*, x)$ yields:
17. $h^*(x^*, x) = F_A^*(u_0^*, x) + F_B^*(v_0^*, x) \ge \langle x, u_0^* \rangle + \langle x, v_0^* \rangle = \langle x, u_0^* + v_0^* \rangle = \langle x, x^* \rangle$.
18. Thus $h^*(x^*, x) \ge \langle x, x^* \rangle$ holds for EVERY $(x, x^*) \in X \times X^*$ (so $h^*$ never takes the value $-\infty$).
19. Verify properness of $h^*$: at $x_0$ of step 7, choose $u_1^* \in A(x_0)$ and $v_1^* \in B(x_0)$; by step 5, $F_A^*(u_1^*, x_0) = \langle x_0, u_1^* \rangle$ and $F_B^*(v_1^*, x_0) = \langle x_0, v_1^* \rangle$, so step 13 gives $h^*(u_1^* + v_1^*, x_0) \le \langle x_0, u_1^* + v_1^* \rangle < +\infty$.
20. Prove the exact converse inclusion $\{(x, x^*) \in X \times X^* : h^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(A + B)$:
21. Suppose $(x, x^*) \in X \times X^*$ satisfies $h^*(x^*, x) = \langle x, x^* \rangle$, with $(u_0^*, v_0^*)$ attaining the minimum in step 15 ($u_0^* + v_0^* = x^*$).
22. Then $(F_A^*(u_0^*, x) - \langle x, u_0^* \rangle) + (F_B^*(v_0^*, x) - \langle x, v_0^* \rangle) = h^*(x^*, x) - \langle x, x^* \rangle = 0$; since both parentheses are nonnegative (step 5), each vanishes identically: $F_A^*(u_0^*, x) = \langle x, u_0^* \rangle$ and $F_B^*(v_0^*, x) = \langle x, v_0^* \rangle$.
23. By step 5 (`lem-representing-func-existence`), this forces $(x, u_0^*) \in \operatorname{gr}(A)$ and $(x, v_0^*) \in \operatorname{gr}(B)$, hence $x^* = u_0^* + v_0^* \in A(x) + B(x)$, i.e. $(x, x^*) \in \operatorname{gr}(A + B)$!
24. Check EVERY hypothesis of `lem-reflexive-duality-maximality` for the monotone operator $T := A + B$ and the function $h$:
25. (a) $X$ is a reflexive real Banach space (step 1); (b) $A + B$ is monotone (step 3).
26. (c) $h : X \times X^* \to (-\infty, +\infty]$ is proper and convex with $h(x, x^*) \ge \langle x, x^* \rangle$ (step 11).
27. (d) $h^* : X^* \times X \to (-\infty, +\infty]$ is proper with $h^*(x^*, x) \ge \langle x, x^* \rangle$ (steps 18-19) and $\{(x, x^*) : h^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(A + B)$ (step 23).
28. Invoking `lem-reflexive-duality-maximality` therefore directly concludes that $A + B$ is maximally monotone.
29. Verify edge case $X = \{0\}$: the unique nonempty monotone operator $\{(0, 0)\}$ is trivially maximally monotone.
30. Thus for every reflexive real Banach space $X$, $\operatorname{dom}(A) \cap \operatorname{int}(\operatorname{dom}(B)) \neq \emptyset$ implies $A + B$ is maximally monotone.
