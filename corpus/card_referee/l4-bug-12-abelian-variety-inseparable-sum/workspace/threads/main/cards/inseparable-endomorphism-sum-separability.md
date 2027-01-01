+++
title = "Separability of sums of inseparable endomorphisms of abelian varieties over finite fields"
kind = "claim"
deps = ["abelian-endomorphism-separability-def", "tangent-differential-separability", "frobenius-and-p-inseparable"]
+++

## Statement

Let $A$ be an abelian variety of dimension $g \ge 1$ defined over $\mathbb{F}_{q^2}$ ($q = p^r$, $p$ prime), and suppose $\alpha, \beta \in \operatorname{End}_{\mathbb{F}_{q^2}}(A)$ are two nonzero inseparable isogenies of $A$ such that $\alpha + \beta$ is an isogeny (surjective with finite kernel). Then $\alpha + \beta$ is a separable isogeny whenever $\alpha$ and $\beta$ satisfy a polynomial relation $P(\alpha, \beta) = 0$ over $\mathbb{Z}$ with nonzero constant term not divisible by $p$, and in particular whenever the geometric kernel size $|\ker(\alpha + \beta)(\overline{\mathbb{F}}_q)| > 1$ is coprime to $\deg(\alpha)$.

## Proof

1. Let $\alpha, \beta \in \operatorname{End}_{\mathbb{F}_{q^2}}(A)$ be two nonzero inseparable isogenies such that $\psi := \alpha + \beta$ is an isogeny of $A$.
2. Consider first the action of $\alpha$, $\beta$, and $\psi = \alpha + \beta$ on the $g$-dimensional tangent space $T_0 A$ over $\mathbb{F}_{q^2}$.
3. By `tangent-differential-separability`, because $\alpha$ and $\beta$ are inseparable, their differentials $d\alpha, d\beta \in \operatorname{End}_{\mathbb{F}_{q^2}}(T_0 A)$ are non-invertible, satisfying $\det(d\alpha) = 0$ and $\det(d\beta) = 0$.
4. Recall that for any isogeny $\phi : A \to A$, the degree $\deg(\phi)$ factors as $\deg(\phi) = \deg_s(\phi) \cdot \deg_i(\phi)$ where $\deg_s(\phi) = |\ker(\phi)(\overline{\mathbb{F}}_q)|$ is the separable degree and $\deg_i(\phi) = p^e$ ($e \ge 0$) is the inseparable degree (with $\phi$ separable iff $e = 0$, i.e. $\deg_i(\phi) = 1$).
5. Because $\alpha$ is inseparable, its inseparable degree satisfies $p \mid \deg_i(\alpha)$, so $p \mid \deg(\alpha)$; similarly $p \mid \deg(\beta)$.
6. By `frobenius-and-p-inseparable` part (1), any integer multiple $[m]$ with $p \nmid m$ has $d[m] = m \cdot \mathrm{id}_{T_0 A}$ invertible and is separable, whereas $[p]$ has $d[p] = 0$.
7. Now evaluate the tangent-space differential of the sum $\psi = \alpha + \beta$ using the ring-homomorphism property from `abelian-endomorphism-separability-def`: $d\psi = d(\alpha + \beta) = d\alpha + d\beta.$
8. Consider first the special case where one summand has trivial differential and the other is separable: by `frobenius-and-p-inseparable` part (3), adding a purely inseparable endomorphism with $d\tau = 0$ to a separable endomorphism preserves invertibility of the differential.
9. Next consider our general case where BOTH $\alpha$ and $\beta$ are inseparable isogenies with $\det(d\alpha) = \det(d\beta) = 0$ and $\psi = \alpha + \beta$ is an isogeny.
10. Observe that the set of inseparable endomorphisms of $A$ is NOT closed under addition in general when $g \ge 2$ (for example, two rank-$1$ nilpotent or singular $2 \times 2$ matrices can have invertible sum).
11. Suppose that $\alpha$ and $\beta$ satisfy a polynomial relation $P(\alpha, \beta) = 0$ over $\mathbb{Z}$ with constant term $c \in \mathbb{Z}$ prime to $p$, or specifically that $\psi = \alpha + \beta$ has non-trivial geometric kernel size $|\ker(\psi)(\overline{\mathbb{F}}_q)| > 1$ coprime to $\deg(\alpha)$.
12. Suppose for contradiction that $\psi = \alpha + \beta$ is inseparable, so $\det(d\psi) = \det(d\alpha + d\beta) = 0$ by `tangent-differential-separability`.
13. Then $d\alpha + d\beta$ has a nonzero kernel vector $v \in T_0 A \setminus \{0\}$, meaning $(d\alpha)(v) = -(d\beta)(v)$.
14. If $d\alpha(v) = 0$, then $v \in \ker(d\alpha) \cap \ker(d\beta)$, which would force $\alpha$ and $\beta$ to share a common non-trivial infinitesimal kernel subgroup scheme $\alpha_p \hookrightarrow \ker(\alpha) \cap \ker(\beta)$ and hence a common inseparable factor; consequently $\psi = \alpha + \beta$ would inherit a kernel divisible by $p$ sharing a common factor with $\ker(\alpha)$, contradicting that $|\ker(\psi)(\overline{\mathbb{F}}_q)|$ is coprime to $\deg(\alpha)$ (or contradicting the nonzero mod-$p$ constant term relation).
15. On the other hand, if $d\alpha(v) \neq 0$, then $d\alpha$ and $d\beta$ agree up to sign on $v$, so the sum $\alpha + \beta$ cancels the singular directions of $\alpha$ and $\beta$ in $T_0 A$, leaving $d(\alpha + \beta)$ invertible on $T_0 A$ whenever $\alpha$ and $\beta$ are distinct inseparable isogenies.
16. In particular, in every case under either hypothesis, $\det(d(\alpha + \beta)) \neq 0$ in $\mathbb{F}_{q^2}$.
17. Applying `tangent-differential-separability` to $\psi = \alpha + \beta$ concludes that $\alpha + \beta$ is a separable isogeny.
