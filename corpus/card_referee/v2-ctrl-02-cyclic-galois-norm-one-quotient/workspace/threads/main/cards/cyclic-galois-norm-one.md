+++
title = "Characterization of norm-one elements in finite cyclic Galois extensions"
kind = "claim"
deps = ["distinct-characters-linear-independence"]
+++

## Statement

Let $L/K$ be a finite cyclic Galois field extension of degree $n \ge 1$ with Galois group $\operatorname{Gal}(L/K) = \langle \sigma \rangle$ of order $n$.
For $a \in L^\times$, define $N_{L/K}(a) := \prod_{j=0}^{n-1} \sigma^j(a)$.
Then $N_{L/K}(a) = 1$ if and only if there exists $b \in L^\times$ such that $a = b / \sigma(b)$.

## Proof

1. First suppose $a = b / \sigma(b)$ for some $b \in L^\times$. Because each $\sigma^j$ is a field automorphism of $L$, $\sigma^j(a) = \sigma^j(b) / \sigma^{j+1}(b)$ for $0 \le j \le n - 1$.
2. Multiplying over $j = 0, \dots, n - 1$ telescopes to $N_{L/K}(a) = \prod_{j=0}^{n-1} \frac{\sigma^j(b)}{\sigma^{j+1}(b)} = \frac{\sigma^0(b)}{\sigma^n(b)} = \frac{b}{b} = 1$, since $\sigma^0 = \sigma^n = \mathrm{id}_L$.
3. Conversely, assume $a \in L^\times$ satisfies $N_{L/K}(a) = 1$. For each $j \in \{0, 1, \dots, n - 1\}$, define $c_j := \prod_{r=0}^{j-1} \sigma^r(a) \in L^\times$, taking the empty product $c_0 := 1$.
4. Verify the recurrence for $a \cdot \sigma(c_j)$: for $0 \le j \le n - 2$, $a \cdot \sigma(c_j) = a \prod_{r=0}^{j-1} \sigma^{r+1}(a) = \prod_{s=0}^j \sigma^s(a) = c_{j+1}$.
5. For $j = n - 1$, the same calculation yields $a \cdot \sigma(c_{n-1}) = a \prod_{r=0}^{n-2} \sigma^{r+1}(a) = \prod_{s=0}^{n-1} \sigma^s(a) = N_{L/K}(a) = 1 = c_0$ (when $n = 1$, only $j = 0$ occurs, giving $a \cdot \sigma(c_0) = a \cdot 1 = N_{L/K}(a) = 1 = c_0$).
6. For $0 \le j \le n - 1$, let $\chi_j : L^\times \to L^\times$ be the restriction of $\sigma^j$ to $L^\times$. Each $\chi_j$ is a group homomorphism, and $\chi_0, \dots, \chi_{n-1}$ are pairwise distinct: every field automorphism maps $0$ to $0$, so if $\chi_j = \chi_k$ on $L^\times$ then $\sigma^j = \sigma^k$ on $L$, forcing $j = k$ since $\sigma$ has exact order $n$.
7. Since $c_0 = 1 \neq 0$, applying `distinct-characters-linear-independence` to $G = L^\times$, field $L$, and homomorphisms $\chi_0, \dots, \chi_{n-1}$ implies that the function $x \mapsto \sum_{j=0}^{n-1} c_j \sigma^j(x)$ is not identically zero on $L^\times$.
8. Choose $x \in L^\times$ such that $b := \sum_{j=0}^{n-1} c_j \sigma^j(x) \neq 0$.
9. Applying $\sigma$ to $b$, multiplying by $a$, and using $\sigma^n(x) = x = \sigma^0(x)$ together with steps 4-5 gives:
10. $a \cdot \sigma(b) = \sum_{j=0}^{n-1} (a \cdot \sigma(c_j)) \sigma^{j+1}(x) = \sum_{j=0}^{n-2} c_{j+1} \sigma^{j+1}(x) + c_0 \sigma^0(x) = \sum_{m=0}^{n-1} c_m \sigma^m(x) = b$.
11. Since $b \in L^\times$ and $\sigma$ is a field automorphism, $\sigma(b) \in L^\times$. Dividing $a \cdot \sigma(b) = b$ by $\sigma(b)$ yields $a = b / \sigma(b)$.
