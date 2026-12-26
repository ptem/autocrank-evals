+++
title = "Commutativity of associative rings satisfying x^3 = x"
kind = "claim"
+++

## Statement

Let $S$ be an associative ring (not necessarily commutative and not necessarily unital) such that $r^3 = r$ for every $r \in S$.
Then $S$ is commutative.

## Proof

For any $r \in S$, $2r = (2r)^3 = 8r^3 = 8r$, so $6r = 0$.
Define two-sided ideals $I = \{r \in S : 2r = 0\}$ and $J = \{r \in S : 3r = 0\}$. Every $r \in S$ writes as $r = 3r + (-2r)$ with $3r \in I$ and $-2r \in J$, and for all $a \in I, b \in J$ we have $ab = 3ab - 2ab = a(3b) - (2a)b = 0$ and similarly $ba = 0$.
On $I$: for $a \in I$, $(a + a^2)^3 = a^3 + 3a^4 + 3a^5 + a^6 = 4a + 4a^2 = 0$, so $a + a^2 = 0$ and $a^2 = -a = a$. Thus for $u, v \in I$, $u + v = (u + v)^2 = u + uv + vu + v$, giving $uv = -vu = vu$.
On $J$: if $z \in J$ has $z^2 = 0$, then $z = z^3 = 0$. For any idempotent $e \in J$ ($e^2 = e$) and $r \in J$, $(er - ere)^2 = 0$ and $(re - ere)^2 = 0$, so $er = ere = re$; hence every idempotent in $J$ is central in $J$.
For every $r \in J$, $(r^2)^2 = r^4 = r^2$, so $r^2$ is central in $J$.
For $r, s \in J$, expanding $(r + s)^3 = r + s$ using centrality of $r^2, s^2$ gives $2r^2 s + rsr + 2rs^2 + srs = 0$. Replacing $s$ by $-s$ gives $-2r^2 s - rsr + 2rs^2 + srs = 0$.
Subtracting yields $4r^2 s + 2rsr = 0$; since $3z = 0$ on $J$, this simplifies to $r^2 s - rsr = 0$, i.e., $rsr = r^2 s$.
Multiplying on the left by $r$ yields $rs = r^3 s = r^2 s r = s r^2 r = s r^3 = s r$ (using centrality of $r^2$). Finally, for arbitrary $r = a_1 + b_1$ and $s = a_2 + b_2$ with $a_i \in I, b_i \in J$, $rs = a_1 a_2 + b_1 b_2 = a_2 a_1 + b_2 b_1 = sr$.
