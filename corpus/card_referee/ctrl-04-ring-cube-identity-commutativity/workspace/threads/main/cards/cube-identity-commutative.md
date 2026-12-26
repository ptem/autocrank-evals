+++
title = "Commutativity of associative rings satisfying x^3 = x"
kind = "claim"
+++

## Statement

Let $R$ be an associative ring (not necessarily commutative and not necessarily unital) such that $x^3 = x$ for every $x \in R$.
Then $R$ is commutative.

## Proof

For any $x \in R$, $2x = (2x)^3 = 8x^3 = 8x$, so $6x = 0$.
Define two-sided ideals $A = \{x \in R : 2x = 0\}$ and $B = \{x \in R : 3x = 0\}$. Every $x \in R$ writes as $x = 3x + (-2x)$ with $3x \in A$ and $-2x \in B$, and for all $a \in A, b \in B$ we have $ab = 3ab - 2ab = a(3b) - (2a)b = 0$ and similarly $ba = 0$.
On $A$: for $a \in A$, $(a + a^2)^3 = a^3 + 3a^4 + 3a^5 + a^6 = 4a + 4a^2 = 0$, so $a + a^2 = 0$ and $a^2 = -a = a$. Thus for $u, v \in A$, $u + v = (u+v)^2 = u + uv + vu + v$, giving $uv = -vu = vu$.
On $B$: if $z \in B$ has $z^2 = 0$, then $z = z^3 = 0$. For any idempotent $e \in B$ ($e^2 = e$) and $x \in B$, $(ex - exe)^2 = 0$ and $(xe - exe)^2 = 0$, so $ex = exe = xe$; hence every idempotent in $B$ is central in $B$.
For every $x \in B$, $(x^2)^2 = x^4 = x^2$, so $x^2$ is central in $B$.
For $x, y \in B$, expanding $(x + y)^3 = x + y$ using centrality of $x^2, y^2$ gives $2x^2 y + xyx + 2xy^2 + yxy = 0$. Replacing $y$ by $-y$ gives $-2x^2 y - xyx + 2xy^2 + yxy = 0$.
Subtracting yields $4x^2 y + 2xyx = 0$; since $3z = 0$ on $B$, this simplifies to $x^2 y - xyx = 0$, i.e., $xyx = x^2 y$.
Multiplying on the left by $x$ yields $xy = x^3 y = x^2 y x = y x^2 x = y x^3 = y x$ (using centrality of $x^2$). Finally, for arbitrary $x = a_1 + b_1$ and $y = a_2 + b_2$ with $a_i \in A, b_i \in B$, $xy = a_1 a_2 + b_1 b_2 = a_2 a_1 + b_2 b_1 = yx$.
