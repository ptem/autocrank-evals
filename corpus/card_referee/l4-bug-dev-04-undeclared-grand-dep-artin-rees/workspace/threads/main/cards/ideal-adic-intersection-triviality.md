+++
title = "Triviality of the ideal-adic intersection for finitely generated modules over Noetherian rings"
kind = "claim"
deps = ["submodule-adic-filtration-shift"]
+++

## Statement

Let $R$ be a commutative Noetherian ring, $I \subseteq R$ an ideal contained in the Jacobson radical of $R$, and $M$ a finitely generated $R$-module.
Then $\bigcap_{n \ge 0} I^n M = 0$.

## Proof

1. Set $N := \bigcap_{n \ge 0} I^n M$, which is an $R$-submodule of the finitely generated module $M$ over the Noetherian ring $R$, so $N$ is finitely generated.
2. Applying `submodule-adic-filtration-shift` to $N \subseteq M$ yields an integer $c \ge 0$ such that $I^n M \cap N = I^{n-c}(I^c M \cap N)$ for all $n \ge c$.
3. Because $N \subseteq I^k M$ for every $k \ge 0$, setting $n = c + 1$ gives $N = I^{c+1} M \cap N = I(I^c M \cap N) = I N$.
4. Since $N$ is finitely generated over $R$ and $I$ lies in the Jacobson radical of $R$, the determinant trick on a finite generating set yields $a \in I$ with $(1 + a)N = 0$.
5. Because $1 + a$ lies outside every maximal ideal of $R$, it is a unit in $R$, forcing $N = 0$.
