+++
title = "Minimal polynomial coefficients over the fraction field of an integrally closed domain"
kind = "claim"
+++

## Statement

Let $A$ be an **integrally closed** integral domain with fraction field $K = \operatorname{Frac}(A)$, let $L / K$ be a field extension, and let $\alpha \in L$ be integral over $A$. Then the minimal polynomial $m_\alpha(T) \in K[T]$ of $\alpha$ over $K$ has all its coefficients in $A$. Moreover, if $\mathfrak{p} \subset A$ is a prime ideal and $\alpha \in \mathfrak{p} B$ for an $A$-algebra $B \subseteq L$ integral over $A$, then every non-leading coefficient of $m_\alpha(T)$ lies in $\mathfrak{p}$.

## Proof

1. Let $\bar{K}$ be an algebraic closure of $L$ and let $\alpha = \alpha_1, \dots, \alpha_d \in \bar{K}$ be all roots of the monic minimal polynomial $m_\alpha(T) \in K[T]$.
2. Because $\alpha$ satisfies a monic polynomial $f(T) \in A[T]$, each conjugate $\alpha_i$ is also a root of $f(T)$ and hence is integral over $A$; therefore every elementary symmetric polynomial in $\alpha_1, \dots, \alpha_d$ lies in $K$ and is integral over $A$.
3. Because $A$ is integrally closed in $K$, every coefficient of $m_\alpha(T)$ lies in $A$.
4. For the second assertion, if $\alpha \in \mathfrak{p} B$, then writing $\alpha = \sum_{j=1}^r p_j b_j$ ($p_j \in \mathfrak{p}, b_j \in B$) and passing to the finitely generated $A$-subalgebra $B_0 = A[b_1, \dots, b_r]$ gives by the determinant trick a monic polynomial $h(T) = T^N + c_{N-1} T^{N-1} + \dots + c_0 \in A[T]$ with $c_k \in \mathfrak{p}^{N-k} \subseteq \mathfrak{p}$ and $h(\alpha) = 0$.
5. Reducing $h(T) = m_\alpha(T) q(T)$ in $(A/\mathfrak{p})[T]$ (using that $A$ is integrally closed so both monic factors $m_\alpha, q$ lie in $A[T]$) gives $\bar{m}_\alpha(T) \bar{q}(T) = T^N$ in the polynomial ring over the integral domain $A/\mathfrak{p}$, forcing $\bar{m}_\alpha(T) = T^d$ and every non-leading coefficient of $m_\alpha(T)$ into $\mathfrak{p}$.
