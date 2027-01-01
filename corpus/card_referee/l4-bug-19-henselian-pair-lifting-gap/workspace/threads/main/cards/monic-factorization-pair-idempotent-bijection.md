+++
title = "Idempotent lifting bijection for finite algebras over a monic-factorization pair"
kind = "claim"
deps = ["monic-factorization-pair-def", "jacobson-idempotent-uniqueness", "comaximal-factorization-idempotent"]
+++

## Statement

Let $(A, I)$ be a monic-factorization pair, and let $B$ be a commutative finite $A$-algebra. Then the canonical reduction map $\operatorname{Idem}(B) \to \operatorname{Idem}(B / I B)$ is a bijection.

## Proof

1. By part (2) of `jacobson-idempotent-uniqueness`, because $I \subseteq \operatorname{Jac}(A)$ and $B$ is a commutative finite $A$-algebra, the reduction map $\operatorname{Idem}(B) \to \operatorname{Idem}(B / I B)$ is injective.
2. It remains to prove surjectivity: fix an arbitrary idempotent $\bar{e} \in \operatorname{Idem}(B / I B)$, meaning $\bar{e}^2 = \bar{e}$ in $B / I B$.
3. Because the quotient homomorphism $B \twoheadrightarrow B / I B$ is surjective, choose a representative element $b \in B$ whose image modulo $I B$ is $\bar{e}$.
4. Notice that $\bar{e}^2 - \bar{e} = 0$ in $B / I B$ means $b^2 - b \in I B$.
5. Because $B$ is finitely generated as an $A$-module, every element of $B$ is integral over $A$.
6. Explicitly, let $x_1, \dots, x_r$ generate $B$ as an $A$-module, write $b x_i = \sum_{j=1}^r a_{ij} x_j$ with $a_{ij} \in A$, and let $P(T) := \det(T I_r - (a_{ij})) \in A[T]$ be the characteristic polynomial of the matrix $(a_{ij})$.
7. Then $P(T) \in A[T]$ is a monic polynomial of degree $r \ge 1$, and by the Cayley–Hamilton determinant trick (multiplying $(b I_r - (a_{ij})) x = 0$ on the left by the adjugate matrix), $P(b) \cdot x_i = 0$ for all $1 \le i \le r$; since $1 \in B$ is an $A$-linear combination of $x_1, \dots, x_r$, we have $P(b) = 0$ in $B$.
8. Thus the evaluation homomorphism $\mathrm{ev}_b : A[T] \to B$ ($T \mapsto b$) factors through a ring homomorphism $\phi : A[T]/(P(T)) \to B$ sending $\bar{T} \mapsto b$.
9. Consider now the reduction $\bar{P}(T) \in (A/I)[T]$ of the monic polynomial $P(T)$ modulo $I$.
10. Observe that in the quotient ring $B / I B$, the image $\bar{b} = \bar{e}$ satisfies both $\bar{P}(\bar{e}) = 0$ and the idempotent equation $\bar{e}(\bar{e} - 1) = 0$.
11. Because the generator $\bar{e}$ of the $(A/I)$-subalgebra $(A/I)[\bar{e}] \subseteq B / I B$ is annihilated by $\bar{T}(\bar{T} - 1)$ and $\bar{P}(T)$ is a monic polynomial in $(A/I)[T]$ annihilating $\bar{e}$, reducing the eigenvalues of multiplication by $\bar{e}$ on $B / I B$ (which can only take values $0$ and $1$ since $\bar{e}^2 = \bar{e}$) forces the monic polynomial $\bar{P}(T) \in (A/I)[T]$ to factor as $\bar{P}(T) = T^k (T - 1)^{r - k}$ for some integer $0 \le k \le r$.
12. Note that if $k = 0$, then $\bar{P}(T) = (T - 1)^r$, so $\bar{P}(1) = 0$ and $(\bar{e} - 1)^r = 0$ in $B/IB$; since $1 - \bar{e}$ is idempotent, $1 - \bar{e} = (1 - \bar{e})^r = 0$, hence $\bar{e} = 1$, which lifts trivially to $e = 1 \in \operatorname{Idem}(B)$.
13. Symmetrically, if $k = r$, then $\bar{P}(T) = T^r$, so $\bar{e} = \bar{e}^r = 0$ in $B/IB$, which lifts trivially to $e = 0 \in \operatorname{Idem}(B)$.
14. Assume now that $1 \le k \le r - 1$, and set $\bar{g}_0(T) := T^k \in (A/I)[T]$ and $\bar{h}_0(T) := (T - 1)^{r - k} \in (A/I)[T]$.
15. Both $\bar{g}_0$ and $\bar{h}_0$ are monic polynomials in $(A/I)[T]$ satisfying $\bar{P}(T) = \bar{g}_0(T) \bar{h}_0(T)$.
16. Verify that $\bar{g}_0$ and $\bar{h}_0$ are comaximal in $(A/I)[T]$: because $1 = (T - (T - 1))^r$, expanding by the binomial theorem yields $1 = \sum_{j=0}^r \binom{r}{j} T^j (-(T - 1))^{r - j}$.
17. Every term in this sum has either $j \ge k$ (hence divisible by $T^k = \bar{g}_0$) or $j \le k - 1$ (so $r - j \ge r - k + 1 > r - k$, hence divisible by $(T - 1)^{r - k} = \bar{h}_0$).
18. Therefore $1 \in (\bar{g}_0, \bar{h}_0)$, proving $(\bar{g}_0, \bar{h}_0) = (A/I)[T]$.
19. Because $(A, I)$ is a monic-factorization pair, axiom (ii) of `monic-factorization-pair-def` yields monic polynomials $g, h \in A[T]$ lifting $\bar{g}_0, \bar{h}_0$ modulo $I$ such that $P(T) = g(T) h(T)$ in $A[T]$.
20. Applying `comaximal-factorization-idempotent` to $P = g h$ gives a polynomial $q \in A[T]$ such that $q(T) \equiv 0 \pmod{g(T)}$, $q(T) \equiv 1 \pmod{h(T)}$, and $q(T)^2 - q(T) \in (P(T))$.
21. Define $e := \phi(\bar{q}) = q(b) \in B$. Because $P(b) = 0$ and $q(T)^2 - q(T) \in (P(T))$, we have $e^2 - e = q(b)^2 - q(b) = 0$, so $e \in \operatorname{Idem}(B)$.
22. Finally, check that $e$ lifts $\bar{e}$ modulo $I B$: in $(A/I)[T]$, we have $\bar{q}(T) \equiv 0 \pmod{T^k}$ and $\bar{q}(T) \equiv 1 \pmod{(T - 1)^{r - k}}$.
23. Evaluating at the idempotent $\bar{e} \in B/IB$: since $\bar{e}^k = \bar{e}$ and $(\bar{e} - 1)^{r-k} = (-1)^{r-k}(1 - \bar{e})$, the congruence $\bar{q}(T) = \bar{u}(T) T^k$ gives $\bar{q}(\bar{e}) (1 - \bar{e}) = \bar{u}(\bar{e}) \bar{e}(1 - \bar{e}) = 0$, while $\bar{q}(T) - 1 = -\bar{v}(T) (T - 1)^{r-k}$ gives $(\bar{q}(\bar{e}) - 1) \bar{e} = 0$.
24. Adding $\bar{q}(\bar{e})(1 - \bar{e}) = 0$ and $(\bar{q}(\bar{e}) - 1)\bar{e} = 0$ yields $\bar{q}(\bar{e}) - \bar{e} = 0$, so $e \equiv \bar{e} \pmod{I B}$.
25. Therefore $\operatorname{Idem}(B) \to \operatorname{Idem}(B / I B)$ is both injective and surjective, hence a bijection.
