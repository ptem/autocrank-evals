+++
title = "Simultaneous bounded extension of functionals on disjoint closed Hilbert subspaces"
kind = "claim"
deps = ["normed-functional-extension", "bounded-inverse-banach"]
+++

## Statement

Let $H$ be a real Hilbert space and let $M, N \subseteq H$ be closed linear subspaces with $M \cap N = \{0\}$.
Then for every pair of bounded linear functionals $f \in M^*$ and $g \in N^*$, there exists a bounded linear functional $h \in H^*$ such that $h|_M = f$ and $h|_N = g$.

## Proof

1. Equip the algebraic direct sum $E := M \oplus N$ with the inner product $\langle (u_1, v_1), (u_2, v_2) \rangle_E := \langle u_1, u_2 \rangle_H + \langle v_1, v_2 \rangle_H$ and associated norm $\|(u, v)\|_E = (\|u\|_H^2 + \|v\|_H^2)^{1/2}$.
2. First verify that $E$ is a Banach space. Let $((u_k, v_k))_{k \ge 1}$ be a Cauchy sequence in $E$.
3. Since $\|u_j - u_k\|_H \le \|(u_j, v_j) - (u_k, v_k)\|_E$ and $\|v_j - v_k\|_H \le \|(u_j, v_j) - (u_k, v_k)\|_E$, both $(u_k)$ and $(v_k)$ are Cauchy sequences in $H$.
4. Because $H$ is complete and $M, N$ are closed subspaces of $H$, there exist $u \in M$ and $v \in N$ with $u_k \to u$ and $v_k \to v$ in $H$, so $(u_k, v_k) \to (u, v)$ in $E$. Thus $E$ is complete.
5. Next, define the linear functional $\Phi : E \to \mathbb{R}$ by $\Phi(u, v) := f(u) + g(v)$.
6. For every $(u, v) \in E$, the Cauchy-Schwarz inequality in $\mathbb{R}^2$ gives $|\Phi(u, v)| \le |f(u)| + |g(v)| \le \|f\|_{M^*} \|u\|_H + \|g\|_{N^*} \|v\|_H \le (\|f\|_{M^*}^2 + \|g\|_{N^*}^2)^{1/2} \|(u, v)\|_E$.
7. Hence $\Phi \in E^*$ is a bounded linear functional with $\|\Phi\|_{E^*} \le (\|f\|_{M^*}^2 + \|g\|_{N^*}^2)^{1/2}$.
8. Now consider the algebraic sum subspace $W := M + N = \{u + v : u \in M,\ v \in N\} \subseteq H$, equipped with the norm $\|\cdot\|_H$ inherited from $H$.
9. Define the addition operator $J : E \to W$ by $J(u, v) := u + v$.
10. By definition of $M + N$, $J$ is linear and surjective onto $W$.
11. To check injectivity, suppose $J(u, v) = u + v = 0$ for some $(u, v) \in E$. Then $u = -v \in M \cap N = \{0\}$, so $u = 0$ and $v = 0$. Thus $J : E \to W$ is bijective.
12. To check boundedness of $J$, for every $(u, v) \in E$ we have $\|J(u, v)\|_H^2 = \|u + v\|_H^2 \le (\|u\|_H + \|v\|_H)^2 \le 2(\|u\|_H^2 + \|v\|_H^2) = 2\|(u, v)\|_E^2$, so $\|J\| \le \sqrt{2}$.
13. Since $E$ is complete (step 4), $M$ and $N$ are closed subspaces of the complete space $H$, and $J : E \to W$ is a bijective bounded linear operator, invoke `bounded-inverse-banach` on $J$.
14. By `bounded-inverse-banach`, the inverse operator $J^{-1} : W \to E$ is bounded, with finite operator norm $C := \|J^{-1}\| < \infty$.
15. Explicitly, for every $w \in W$, its unique decomposition $w = u + v$ ($u \in M, v \in N$) satisfies $(\|u\|_H^2 + \|v\|_H^2)^{1/2} = \|J^{-1} w\|_E \le C \|w\|_H$.
16. Define the linear functional $\psi : W \to \mathbb{R}$ by $\psi := \Phi \circ J^{-1}$, so $\psi(u + v) = f(u) + g(v)$ for all $u \in M$ and $v \in N$.
17. As a composition of bounded linear maps, $\psi$ is bounded on $(W, \|\cdot\|_H)$: $|\psi(w)| = |\Phi(J^{-1} w)| \le \|\Phi\|_{E^*} \|J^{-1} w\|_E \le C (\|f\|_{M^*}^2 + \|g\|_{N^*}^2)^{1/2} \|w\|_H$.
18. Thus $\psi \in W^*$ with $\|\psi\|_{W^*} \le C(\|f\|_{M^*}^2 + \|g\|_{N^*}^2)^{1/2}$.
19. Applying `normed-functional-extension` to $X = H$, the subspace $W \subseteq H$, and $\psi \in W^*$ yields a bounded linear functional $h \in H^*$ satisfying $h|_W = \psi$.
20. For every $u \in M$, $u = u + 0 \in W$ gives $h(u) = \psi(u + 0) = f(u) + g(0) = f(u)$.
21. For every $v \in N$, $v = 0 + v \in W$ gives $h(v) = \psi(0 + v) = f(0) + g(v) = g(v)$.
22. Hence $h|_M = f$ and $h|_N = g$, establishing the required simultaneous bounded extension.
