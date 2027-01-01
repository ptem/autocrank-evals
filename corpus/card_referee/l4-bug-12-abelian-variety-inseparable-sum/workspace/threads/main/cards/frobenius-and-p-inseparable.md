+++
title = "Vanishing differential of Frobenius and multiplication-by-p endomorphisms"
kind = "lemma"
deps = ["abelian-endomorphism-separability-def", "tangent-differential-separability"]
+++

## Statement

Let $A$ be an abelian variety of dimension $g \ge 1$ defined over a finite field $\mathbb{F}_q$ ($q = p^r$, $p$ prime).
1. For every integer $m \in \mathbb{Z}$, the multiplication-by-$m$ endomorphism $[m] \in \operatorname{End}_{\mathbb{F}_q}(A)$ has tangent differential $d[m] = m \cdot \mathrm{id}_{T_0 A}$; in particular, $[p]$ has $d[p] = 0$ and is inseparable.
2. The $q$-power geometric Frobenius endomorphism $F_q : A \to A$ satisfies $dF_q = 0$ on $T_0 A$ and is inseparable.
3. For any separable endomorphism $\sigma \in \operatorname{End}_{\mathbb{F}_q}(A)$ and any endomorphism $\tau \in \operatorname{End}_{\mathbb{F}_q}(A)$ with $d\tau = 0$ (such as $\tau = F_q$ or $\tau = [p]$), the sum $\sigma + \tau$ is separable.

## Proof

1. For part (1), $d[0] = 0$ and $d[1] = \mathrm{id}_{T_0 A}$, and additivity $d(\alpha + \beta) = d\alpha + d\beta$ gives $d[m] = m \cdot \mathrm{id}_{T_0 A}$ for all $m \in \mathbb{Z}$ by induction.
2. Since $\operatorname{char}(\mathbb{F}_q) = p$, $p = 0$ in $\mathbb{F}_q$, so $d[p] = 0$ and $\det(d[p]) = 0$; by `tangent-differential-separability`, $[p]$ is inseparable.
3. For part (2), in local coordinates $t_1, \dots, t_g$ generating the maximal ideal $\mathfrak{m}_0$ of $\mathcal{O}_{A, 0}$, the comorphism $F_q^*$ sends each coordinate $t_j$ to $t_j^q \in \mathfrak{m}_0^q \subseteq \mathfrak{m}_0^2$ (since $q = p^r \ge 2$).
4. Therefore $F_q^*$ induces the zero map on the cotangent space $\mathfrak{m}_0 / \mathfrak{m}_0^2$, so its dual map $dF_q : T_0 A \to T_0 A$ is identically zero, and `tangent-differential-separability` shows $F_q$ is inseparable.
5. For part (3), by additivity of differentials, $d(\sigma + \tau) = d\sigma + d\tau = d\sigma + 0 = d\sigma$.
6. Since $\sigma$ is separable, `tangent-differential-separability` gives $\det(d\sigma) \neq 0$, hence $\det(d(\sigma + \tau)) = \det(d\sigma) \neq 0$, so $\sigma + \tau$ is separable.
