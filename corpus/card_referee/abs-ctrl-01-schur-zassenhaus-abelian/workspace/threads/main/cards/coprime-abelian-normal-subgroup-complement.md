+++
title = "Existence of a complement for a normal abelian subgroup of coprime index"
kind = "claim"
sources = ["ref-gt#coprime-powers"]
+++

## Statement

Let $G$ be a finite group and let $N \trianglelefteq G$ be a normal abelian subgroup such that $\gcd(|N|, |G / N|) = 1$. Then there exists a subgroup $H \le G$ such that $G = N H$ and $N \cap H = \{1\}$.

## Proof

1. Let $Q := G / N$, let $\pi : G \to Q$ be the canonical quotient homomorphism, and put $q := |Q|$. For each $x \in Q$, choose a coset representative $t(x) \in G$ with $\pi(t(x)) = x$. Because $N$ is abelian, conjugation $x \cdot n := t(x) n t(x)^{-1}$ depends only on the coset $x \in Q$ (not on the choice of $t(x)$) and defines a left action of $Q$ by group automorphisms of $N$.
2. For any $x, y \in Q$, both $t(x) t(y)$ and $t(x y)$ map to $x y$ under $\pi$, so $f(x, y) := t(x) t(y) t(x y)^{-1} \in N$, meaning $t(x) t(y) = f(x, y) t(x y)$.
3. Expanding associativity $(t(x) t(y)) t(z) = t(x)(t(y) t(z))$ for $x, y, z \in Q$ gives
   $$f(x, y) f(x y, z) t(x y z) = t(x) f(y, z) t(y z) = (t(x) f(y, z) t(x)^{-1}) t(x) t(y z) = (x \cdot f(y, z)) f(x, y z) t(x y z).$$
   Canceling $t(x y z)$ on the right yields the cocycle identity $f(x, y) f(x y, z) = (x \cdot f(y, z)) f(x, y z)$ in $N$.
4. For each $x \in Q$, define $b(x) := \prod_{z \in Q} f(x, z) \in N$ (well-defined because $N$ is abelian). Multiplying the cocycle identity in Step 3 over all $z \in Q$, and noting that $z \mapsto y z$ is a bijection $Q \to Q$ and $x \cdot (-)$ is an automorphism of $N$, yields
   $$f(x, y)^q b(x y) = (x \cdot b(y)) b(x), \qquad \text{so } f(x, y)^q = b(x) (x \cdot b(y)) b(x y)^{-1}.$$
5. Because $\gcd(|N|, q) = 1$, Lemma 1.0 of `ref-gt#coprime-powers` yields an integer $k \ge 1$ such that $a^{k q} = a$ for all $a \in N$. Put $c(x) := b(x)^k \in N$. Raising Step 4 to the $k$-th power inside the abelian group $N$ (and using that $x \cdot (-)$ is a homomorphism) gives $f(x, y) = c(x) (x \cdot c(y)) c(x y)^{-1}$.
6. Define $s : Q \to G$ by $s(x) := c(x)^{-1} t(x)$. For any $x, y \in Q$,
   $$s(x) s(y) = c(x)^{-1} t(x) c(y)^{-1} t(y) = c(x)^{-1} (x \cdot c(y)^{-1}) t(x) t(y) = c(x)^{-1} (x \cdot c(y))^{-1} f(x, y) t(x y) = c(x y)^{-1} t(x y) = s(x y),$$
   using Step 5 and commutativity of $N$. Thus $s : Q \to G$ is a group homomorphism satisfying $\pi(s(x)) = \pi(c(x)^{-1}) \pi(t(x)) = x$ for all $x \in Q$.
7. Set $H := s(Q) \le G$. Since $\pi \circ s = \mathrm{id}_Q$, $s$ is injective (so $|H| = |Q|$) and for any $h = s(x) \in N \cap H$ we have $x = \pi(s(x)) = \pi(h) = 1$, giving $h = s(1) = 1$ and hence $N \cap H = \{1\}$. Therefore $|N H| = |N| |H| / |N \cap H| = |N| |Q| = |G|$, so $G = N H$.
