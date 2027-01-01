+++
title = "Endomorphisms of abelian varieties, tangent differentials, and separability"
kind = "definition"
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$ and let $A$ be an abelian variety of dimension $g \ge 1$ defined over $k$ (with origin $0 \in A(k)$ and $g$-dimensional $k$-vector space tangent space $T_0 A$).
- Every endomorphism $\phi \in \operatorname{End}_k(A)$ induces a $k$-linear differential map on the tangent space at the origin, $d\phi : T_0 A \to T_0 A$.
- Because the group law $m : A \times A \to A$ has differential $dm_{(0,0)}(v, w) = v + w$ on $T_0 A \times T_0 A$, the assignment $\phi \mapsto d\phi$ is a ring homomorphism $\operatorname{End}_k(A) \to \operatorname{End}_k(T_0 A) \cong M_g(k)$; in particular, $d(\alpha + \beta) = d\alpha + d\beta$ and $d(\alpha \circ \beta) = d\alpha \circ d\beta$ for all $\alpha, \beta \in \operatorname{End}_k(A)$.
- An endomorphism $\phi \in \operatorname{End}_k(A)$ is an **isogeny** if it is surjective with finite kernel, and is **separable** if it is a separable isogeny (meaning the function field extension $k(A) / \phi^* k(A)$ is finite and separable). An endomorphism $\phi$ is **inseparable** if it is not separable (either non-surjective or an inseparable isogeny).
