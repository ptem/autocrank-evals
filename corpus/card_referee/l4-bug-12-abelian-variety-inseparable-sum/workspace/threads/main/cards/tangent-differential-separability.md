+++
title = "Differential criterion for separability of abelian-variety endomorphisms"
kind = "claim"
deps = ["abelian-endomorphism-separability-def"]
+++

## Statement

Let $A$ be an abelian variety of dimension $g \ge 1$ over a field $k$ of prime characteristic $p > 0$, and let $\phi \in \operatorname{End}_k(A)$. Then $\phi$ is a separable isogeny if and only if the induced tangent-space endomorphism $d\phi : T_0 A \to T_0 A$ is invertible (equivalently, $\det(d\phi) \neq 0$ in $k$).

## Proof

1. Because $\phi : A \to A$ is a homomorphism of smooth connected algebraic groups over $k$, translation invariance implies that the differential $d\phi_x : T_x A \to T_{\phi(x)} A$ has the same rank at every geometric point $x \in A(\bar{k})$ as $d\phi = d\phi_0 : T_0 A \to T_0 A$.
2. Suppose first that $\det(d\phi) \neq 0$, so $d\phi : T_0 A \to T_0 A$ is an isomorphism.
3. By step 1, $d\phi_x$ is an isomorphism at every point $x \in A(\bar{k})$, so $\phi$ is étale everywhere on $A$.
4. In particular, $\phi$ is flat and locally quasi-finite with open image; since $A$ is proper and connected, $\phi(A)$ is both open and closed and nonempty, hence $\phi(A) = A$ (surjective) with finite reduced kernel $\ker(\phi)$.
5. Because $\phi$ is finite étale, the induced extension of function fields $k(A) / \phi^* k(A)$ is finite and separable, so $\phi$ is a separable isogeny.
6. Conversely, suppose $\phi : A \to A$ is a separable isogeny.
7. Then $\phi$ is dominant and generically separable between smooth varieties of the same dimension $g$, so the differential $d\phi_x : T_x A \to T_{\phi(x)} A$ is surjective (hence an isomorphism) on a nonempty dense open subset of $A(\bar{k})$.
8. By translation invariance (step 1), $d\phi = d\phi_0 : T_0 A \to T_0 A$ is therefore an isomorphism, giving $\det(d\phi) \neq 0$.
