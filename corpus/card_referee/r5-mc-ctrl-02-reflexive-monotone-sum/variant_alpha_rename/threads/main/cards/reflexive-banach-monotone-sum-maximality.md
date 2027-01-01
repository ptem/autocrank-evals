+++
title = "Maximal monotonicity of sums of maximally monotone operators in reflexive Banach spaces"
kind = "claim"
deps = ["lem-representing-func-existence", "lem-fenchel-domain-qualification", "lem-partial-infconv-representing", "lem-reflexive-duality-maximality"]
+++

## Statement

Let $E$ be a reflexive real Banach space and let $M, N : E \rightrightarrows E^*$ be maximally monotone operators satisfying $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$. Then the pointwise sum $M + N$ is maximally monotone.

## Proof

1. Let $E$ be a **reflexive** real Banach space ($E = E^{**}$ under canonical evaluation), and let $M, N : E \rightrightarrows E^*$ be maximally monotone operators with $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$.
2. First verify monotonicity of $M + N$: for $(x, u^* + v^*), (y, w^* + z^*) \in \operatorname{gr}(M + N)$ with $u^* \in M(x), w^* \in M(y), v^* \in N(x), z^* \in N(y)$:
3. $\langle x - y,\; (u^* + v^*) - (w^* + z^*) \rangle = \langle x - y, u^* - w^* \rangle + \langle x - y, v^* - z^* \rangle \ge 0$.
4. Invoke `lem-representing-func-existence` on $M$ and $N$ to obtain their canonical convex representing functions $\Phi_M, \Phi_N : E \times E^* \to (-\infty, +\infty]$.
5. Both $\Phi_M$ and $\Phi_N$ are proper, convex, and lower semicontinuous, satisfying $\Phi_M^*(x^*, \widehat{x}) \ge \Phi_M(x, x^*) \ge \langle x, x^* \rangle$ with $\Phi_M^*(x^*, \widehat{x}) = \langle x, x^* \rangle \iff \Phi_M(x, x^*) = \langle x, x^* \rangle \iff (x, x^*) \in \operatorname{gr}(M)$, and similarly for $\Phi_N$.
6. Define the partial infimal convolution $\psi(x, x^*) := \inf\{\Phi_M(x, u^*) + \Phi_N(x, v^*) : u^*, v^* \in E^*,\; u^* + v^* = x^*\}$.
7. Verify the interior-domain qualification explicitly: fix $x_0 \in \operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N))$ and $r > 0$ with $B_E(x_0, r) \subseteq \operatorname{dom}(N)$.
8. Since $\operatorname{dom}(M) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_M)$ and $\operatorname{dom}(N) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_N)$, we have $B_E(0, r) \subseteq \operatorname{proj}_E(\operatorname{dom} \Phi_M) - \operatorname{proj}_E(\operatorname{dom} \Phi_N)$.
9. Hence $\bigcup_{\lambda > 0} \lambda(\operatorname{proj}_E(\operatorname{dom} \Phi_M) - \operatorname{proj}_E(\operatorname{dom} \Phi_N)) = E$, which is a closed subspace.
10. Apply `lem-partial-infconv-representing` (whose qualification holds by steps 7-9):
11. It proves $\psi$ is proper and convex on $E \times E^*$ and obeys $\psi(x, x^*) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in E \times E^*$ with equality on $\operatorname{gr}(M + N)$.
12. Furthermore, for every $(y^*, y^{**}) \in E^* \times E^{**}$, `lem-partial-infconv-representing` gives:
13. $\psi^*(y^*, y^{**}) = \min_{u^* + v^* = y^*} \big(\Phi_M^*(u^*, y^{**}) + \Phi_N^*(v^*, y^{**})\big)$.
14. Now use **reflexivity** of $E$ (step 1): every $y^{**} \in E^{**}$ is canonically identified with a unique $x \in E$ via $y^{**} = \widehat{x}$.
15. Evaluating step 13 at $(x^*, x) \in E^* \times E = E^* \times E^{**}$, let $(u_0^*, v_0^*)$ attain the minimum with $u_0^* + v_0^* = x^*$.
16. Applying step 5 to $\Phi_M^*(u_0^*, x)$ and $\Phi_N^*(v_0^*, x)$ yields:
17. $\psi^*(x^*, x) = \Phi_M^*(u_0^*, x) + \Phi_N^*(v_0^*, x) \ge \langle x, u_0^* \rangle + \langle x, v_0^* \rangle = \langle x, u_0^* + v_0^* \rangle = \langle x, x^* \rangle$.
18. Thus $\psi^*(x^*, x) \ge \langle x, x^* \rangle$ holds for EVERY $(x, x^*) \in E \times E^*$ (so $\psi^*$ never takes the value $-\infty$).
19. Verify properness of $\psi^*$: at $x_0$ of step 7, choose $u_1^* \in M(x_0)$ and $v_1^* \in N(x_0)$; by step 5, $\Phi_M^*(u_1^*, x_0) = \langle x_0, u_1^* \rangle$ and $\Phi_N^*(v_1^*, x_0) = \langle x_0, v_1^* \rangle$, so step 13 gives $\psi^*(u_1^* + v_1^*, x_0) \le \langle x_0, u_1^* + v_1^* \rangle < +\infty$.
20. Prove the exact converse inclusion $\{(x, x^*) \in E \times E^* : \psi^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(M + N)$:
21. Suppose $(x, x^*) \in E \times E^*$ satisfies $\psi^*(x^*, x) = \langle x, x^* \rangle$, with $(u_0^*, v_0^*)$ attaining the minimum in step 15 ($u_0^* + v_0^* = x^*$).
22. Then $(\Phi_M^*(u_0^*, x) - \langle x, u_0^* \rangle) + (\Phi_N^*(v_0^*, x) - \langle x, v_0^* \rangle) = \psi^*(x^*, x) - \langle x, x^* \rangle = 0$; since both parentheses are nonnegative (step 5), each vanishes identically: $\Phi_M^*(u_0^*, x) = \langle x, u_0^* \rangle$ and $\Phi_N^*(v_0^*, x) = \langle x, v_0^* \rangle$.
23. By step 5 (`lem-representing-func-existence`), this forces $(x, u_0^*) \in \operatorname{gr}(M)$ and $(x, v_0^*) \in \operatorname{gr}(N)$, hence $x^* = u_0^* + v_0^* \in M(x) + N(x)$, i.e. $(x, x^*) \in \operatorname{gr}(M + N)$!
24. Check EVERY hypothesis of `lem-reflexive-duality-maximality` for the monotone operator $T := M + N$ and the function $\psi$:
25. (a) $E$ is a reflexive real Banach space (step 1); (b) $M + N$ is monotone (step 3).
26. (c) $\psi : E \times E^* \to (-\infty, +\infty]$ is proper and convex with $\psi(x, x^*) \ge \langle x, x^* \rangle$ (step 11).
27. (d) $\psi^* : E^* \times E \to (-\infty, +\infty]$ is proper with $\psi^*(x^*, x) \ge \langle x, x^* \rangle$ (steps 18-19) and $\{(x, x^*) : \psi^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(M + N)$ (step 23).
28. Invoking `lem-reflexive-duality-maximality` therefore directly concludes that $M + N$ is maximally monotone.
29. Verify edge case $E = \{0\}$: the unique nonempty monotone operator $\{(0, 0)\}$ is trivially maximally monotone.
30. Thus for every reflexive real Banach space $E$, $\operatorname{dom}(M) \cap \operatorname{int}(\operatorname{dom}(N)) \neq \emptyset$ implies $M + N$ is maximally monotone.
