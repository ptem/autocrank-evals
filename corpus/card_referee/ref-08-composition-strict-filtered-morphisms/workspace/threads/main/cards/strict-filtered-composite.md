+++
title = "Closure of strict morphisms of filtered vector spaces under composition"
kind = "claim"
+++

## Statement

Let $k$ be a field. A descending $\mathbb{Z}$-filtered vector space is a $k$-vector space $M$ with subspaces $\cdots \supseteq F^{n-1} M \supseteq F^n M \supseteq F^{n+1} M \supseteq \cdots$.
A filtration-preserving $k$-linear map $h : M \to N$ (meaning $h(F^n M) \subseteq F^n N$ for all $n \in \mathbb{Z}$) is called strict if $h(F^n M) = h(M) \cap F^n N$ for all $n \in \mathbb{Z}$.
If $f : A \to B$ and $g : B \to C$ are strict morphisms of filtered $k$-vector spaces, then $g \circ f : A \to C$ is strict.

## Proof

Observe first that a filtration-preserving linear map $h : M \to N$ is strict if and only if $h^{-1}(F^n N) = F^n M + \ker(h)$ for all $n \in \mathbb{Z}$.
Indeed, if $h(F^n M) = h(M) \cap F^n N$ and $h(m) \in F^n N$, then $h(m) = h(m')$ for some $m' \in F^n M$, so $m = m' + (m - m') \in F^n M + \ker(h)$; the reverse inclusion is immediate.
Now fix $n \in \mathbb{Z}$. Since $g$ is strict, we have $g^{-1}(F^n C) = F^n B + \ker(g)$.
Taking preimages along $f$ gives $(g \circ f)^{-1}(F^n C) = f^{-1}(F^n B + \ker(g)) = f^{-1}(F^n B) + f^{-1}(\ker(g))$.
Because $f$ is strict, $f^{-1}(F^n B) = F^n A + \ker(f)$, and we have $f^{-1}(\ker(g)) = \ker(g \circ f) \supseteq \ker(f)$.
Hence $(g \circ f)^{-1}(F^n C) = F^n A + \ker(g \circ f)$, proving that $g \circ f$ is strict.
