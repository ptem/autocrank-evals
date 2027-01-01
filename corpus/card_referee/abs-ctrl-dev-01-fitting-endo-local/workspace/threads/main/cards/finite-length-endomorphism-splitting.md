+++
title = "Kernel-image direct sum splitting for endomorphisms of finite-length modules"
kind = "claim"
sources = ["ref-mod#module-lengths"]
+++

## Statement

Let $A$ be a commutative ring with $1$, let $M$ be an $A$-module of finite length $\ell_A(M) < \infty$, and let $f : M \to M$ be an $A$-module endomorphism. Then there exists an integer $r \ge 1$ such that $M = \ker(f^r) \oplus \operatorname{im}(f^r)$, the restriction $f|_{\ker(f^r)}$ is nilpotent, and the restriction $f|_{\operatorname{im}(f^r)}$ is an $A$-module automorphism of $\operatorname{im}(f^r)$.

## Proof

1. Since $\ell_A(M) < \infty$, Lemma 1.2 of `ref-mod#module-lengths` implies that $M$ is both Noetherian and Artinian as an $A$-module.
2. Consider the ascending chain of submodules $\ker(f) \subseteq \ker(f^2) \subseteq \ker(f^3) \subseteq \dots$ in $M$. Because $M$ is Noetherian, there exists an integer $p \ge 1$ such that $\ker(f^k) = \ker(f^p)$ for all $k \ge p$.
3. Consider the descending chain of submodules $\operatorname{im}(f) \supseteq \operatorname{im}(f^2) \supseteq \operatorname{im}(f^3) \supseteq \dots$ in $M$. Because $M$ is Artinian, there exists an integer $q \ge 1$ such that $\operatorname{im}(f^k) = \operatorname{im}(f^q)$ for all $k \ge q$.
4. Set $r := \max(p, q) \ge 1$. Then $\ker(f^{2r}) = \ker(f^r)$ and $\operatorname{im}(f^{2r}) = \operatorname{im}(f^r)$.
5. We verify $\ker(f^r) \cap \operatorname{im}(f^r) = 0$. Suppose $y \in \ker(f^r) \cap \operatorname{im}(f^r)$. Write $y = f^r(x)$ for some $x \in M$. Then $f^{2r}(x) = f^r(y) = 0$, so $x \in \ker(f^{2r}) = \ker(f^r)$, which yields $y = f^r(x) = 0$.
6. We verify $M = \ker(f^r) + \operatorname{im}(f^r)$. For any $x \in M$, we have $f^r(x) \in \operatorname{im}(f^r) = \operatorname{im}(f^{2r})$, so there exists $z \in M$ such that $f^r(x) = f^{2r}(z)$. Setting $w := x - f^r(z)$ gives $f^r(w) = f^r(x) - f^{2r}(z) = 0$, so $w \in \ker(f^r)$ and $x = w + f^r(z) \in \ker(f^r) + \operatorname{im}(f^r)$. Together with Step 5, $M = \ker(f^r) \oplus \operatorname{im}(f^r)$.
7. Both summands are $f$-invariant: if $f^r(w) = 0$ then $f^r(f(w)) = f(f^r(w)) = 0$, and $f(f^r(z)) = f^r(f(z)) \in \operatorname{im}(f^r)$. Clearly $(f|_{\ker(f^r)})^r = 0$, so $f|_{\ker(f^r)}$ is nilpotent. Moreover, $f(\operatorname{im}(f^r)) = \operatorname{im}(f^{r+1}) = \operatorname{im}(f^r)$ (since $r + 1 > r \ge q$), so $f|_{\operatorname{im}(f^r)}$ is surjective; and its kernel is $\ker(f) \cap \operatorname{im}(f^r) \subseteq \ker(f^r) \cap \operatorname{im}(f^r) = 0$, so $f|_{\operatorname{im}(f^r)}$ is injective and therefore an $A$-module automorphism of $\operatorname{im}(f^r)$.
