+++
title = "Lifting coprime polynomial factorizations over an I-adically complete ring"
kind = "claim"
+++

## Statement

Let $A$ be a commutative ring that is $I$-adically complete and separated with respect to an ideal $I \subseteq A$.
Let $f \in A[x]$ and suppose $\bar{f} = \bar{g} \bar{h}$ in $(A/I)[x]$ with $(\bar{g}, \bar{h}) = (1)$ in $(A/I)[x]$.
Then there exist polynomials $g, h \in A[x]$ such that $f = g h$, $g \equiv \bar{g} \pmod{I}$, and $h \equiv \bar{h} \pmod{I}$.

## Proof

Choose arbitrary lifts $g_1, h_1 \in A[x]$ of $\bar{g}, \bar{h}$ and polynomials $u, v \in A[x]$ such that $u g_1 + v h_1 \equiv 1 \pmod{I}$.
We construct inductively sequences $g_n, h_n \in A[x]$ with $f \equiv g_n h_n \pmod{I^n}$, $g_{n+1} \equiv g_n \pmod{I^n}$, and $h_{n+1} \equiv h_n \pmod{I^n}$.
Given $g_n, h_n$, put $r_n = f - g_n h_n \in I^n A[x]$. Since $u g_n + v h_n \equiv 1 \pmod{I}$, we have $r_n \equiv (u r_n) g_n + (v r_n) h_n \pmod{I^{n+1}}$.
Setting $g_{n+1} = g_n + v r_n$ and $h_{n+1} = h_n + u r_n$ gives $g_{n+1} h_{n+1} \equiv g_n h_n + (u g_n + v h_n) r_n \equiv g_n h_n + r_n = f \pmod{I^{n+1}}$.
Because $g_{n+1} - g_n \in I^n A[x]$ and $h_{n+1} - h_n \in I^n A[x]$ and $A$ is $I$-adically complete, the Cauchy sequences $(g_n)$ and $(h_n)$ converge coefficientwise to polynomials $g, h \in A[x]$ satisfying $f = g h$.
