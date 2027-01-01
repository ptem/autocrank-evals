+++
title = "Integrability of differential-ideal multiples of principal-ideal-preserving derivations in characteristic p"
kind = "claim"
deps = ["higher-derivation-hom-def", "polynomial-characteristic-free-taylor", "generator-ideal-preservation-criterion"]
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$, let $A = k[w_1, \dots, w_n]$, and let $L = (f) \subseteq A$ be a principal ideal. Then for every element $h \in M_1(L) + L$, every $L$-preserving derivation $\theta \in \operatorname{Der}_k(L)$, and every integer $m \ge 1$, the derivation $h \cdot \theta$ is $L$-preservingly $m$-integrable, and in fact
$$(M_1(L) + L) \cdot \operatorname{Der}_k(L) \subseteq \operatorname{Ider}_k(L; m).$$

## Proof

1. Fix a principal ideal $L = (f) \subseteq A$, an element $h \in M_1(L) + L$, an $L$-preserving derivation $\theta \in \operatorname{Der}_k(L)$, and an integer $m \ge 1$.
2. By definition of $M_1((f)) + (f)$ (which depends only on the ideal $L$ by part (2) of `generator-ideal-preservation-criterion`), choose polynomials $c_0 \in A$ and $c_1, \dots, c_n \in A$ such that $h = c_0 f + \sum_{i=1}^n c_i \frac{\partial f}{\partial w_i}.$
3. We construct by induction on $r \in \{1, 2, \dots, m\}$ a sequence of $k$-algebra homomorphisms $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ (equivalently, length-$r$ higher $k$-derivations $G^{(r)} = (G_0, G_1, \dots, G_r)$ extending $G^{(r-1)}$) satisfying three invariants for every $1 \le j \le r$:
4. (i) $G_0 = \mathrm{id}_A$ and $G_1 = h \cdot \theta$;
5. (ii) $G_j(w_i) \in h A$ for every coordinate $i \in \{1, \dots, n\}$;
6. (iii) $G_j(f) \in (f) = L$.
7. Observe that because $A = k[w_1, \dots, w_n]$ is a free commutative $k$-algebra on $w_1, \dots, w_n$, assigning arbitrary elements $a_{j,i} \in A$ ($1 \le j \le r$, $1 \le i \le n$) uniquely determines a $k$-algebra homomorphism $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ via $\Psi^{(r)}(w_i) := w_i + \sum_{j=1}^r a_{j,i} t^j \pmod{t^{r+1}}$, and its $t^j$-coefficients $G_j$ automatically satisfy the generalized product rule up to order $r$.
8. For the base case $r = 1$, set $a_{1,i} := h \theta(w_i) \in h A$ for each $1 \le i \le n$ and define $\Psi^{(1)}(w_i) := w_i + a_{1,i} t \pmod{t^2}$.
9. For every polynomial $a \in A$, expanding via part (1) of `polynomial-characteristic-free-taylor` modulo $t^2$ gives $G_1(a) = \sum_{i=1}^n \frac{\partial a}{\partial w_i} h \theta(w_i) = h \theta(a)$, confirming invariant (i).
10. Invariant (ii) holds at $j = 1$ by construction since $a_{1,i} = h \theta(w_i) \in h A$.
11. Because $\theta \in \operatorname{Der}_k(L)$, we have $\theta(f) \in (f)$, so $G_1(f) = h \theta(f) \in (f)$, confirming invariant (iii) at $r = 1$.
12. Now let $2 \le r \le m$ and suppose $\Psi^{(r-1)} : A \to A[t]/(t^r)$ has been constructed with coefficients $a_{j,i} = G_j(w_i) \in h A$ ($1 \le j \le r - 1$, $1 \le i \le n$) satisfying invariants (i), (ii), and (iii) up to order $r - 1$.
13. For any choice of degree-$r$ coordinate lifts $g_1, \dots, g_n \in A$, define the extension $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ by $\Psi^{(r)}(w_i) := w_i + \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \pmod{t^{r+1}}$.
14. Because $\Psi^{(r)} \equiv \Psi^{(r-1)} \pmod{t^r}$, the lower-order maps $G_0, \dots, G_{r-1}$ are unchanged, so invariants (i)–(iii) continue to hold for all $1 \le j \le r - 1$.
15. Applying part (2) of `polynomial-characteristic-free-taylor` to the single generator $f$ using the inductive hypothesis $a_{j,i} \in h A$ for $1 \le j \le r - 1$, we obtain an element $V_r := V_r(f) \in A$ (independent of $g_1, \dots, g_n$) such that $G_r(f) = [\,t^r\,]\Psi^{(r)}(f) = \sum_{i=1}^n \frac{\partial f}{\partial w_i} g_i + h^2 V_r.$
16. Thus invariant (iii) at order $r$ is equivalent to choosing $g_1, \dots, g_n \in h A$ such that $\sum_{i=1}^n \frac{\partial f}{\partial w_i} g_i + h^2 V_r \in (f)$.
17. Using the decomposition of $h$ from step 2, replace one factor of $h$ in $h^2 V_r$ by $c_0 f + \sum_{i=1}^n c_i \frac{\partial f}{\partial w_i}$ to obtain $h^2 V_r = (c_0 h V_r) f + \sum_{i=1}^n (c_i h V_r) \frac{\partial f}{\partial w_i}.$
18. Notice that the first term $(c_0 h V_r) f$ already belongs to the principal ideal $(f) = L$.
19. Now define each degree-$r$ coordinate lift explicitly by $g_i := - c_i h V_r \qquad (1 \le i \le n).$
20. Because every $g_i$ carries an explicit factor of $h$, we have $g_i \in h A$ for all $1 \le i \le n$, preserving invariant (ii) at order $r$.
21. Substituting $g_i = -c_i h V_r$ into the identity of step 15 and using step 17 yields $G_r(f) = -\sum_{i=1}^n c_i h V_r \frac{\partial f}{\partial w_i} + (c_0 h V_r) f + \sum_{i=1}^n c_i h V_r \frac{\partial f}{\partial w_i} = (c_0 h V_r) f.$
22. Consequently $G_r(f) = (c_0 h V_r) f \in (f) = L$, establishing invariant (iii) at order $r$.
23. By induction, we obtain a length-$m$ higher $k$-derivation $G = G^{(m)}$ on $A$ with $G_1 = h \cdot \theta$ and $G_r(f) \in (f)$ for all $0 \le r \le m$.
24. Applying part (1) of `generator-ideal-preservation-criterion` to the principal ideal $L = (f)$, we conclude that $G_r(L) \subseteq L$ for every $0 \le r \le m$, so $G$ is an $L$-preserving length-$m$ higher $k$-derivation integrating $h \cdot \theta$.
25. Therefore $h \cdot \theta \in \operatorname{Ider}_k(L; m)$ for every $h \in M_1(L) + L$, $\theta \in \operatorname{Der}_k(L)$, and $m \ge 1$.
26. Finally, note that if $G$ and $N$ are $L$-preserving length-$m$ higher $k$-derivations integrating $\theta_1$ and $\theta_2$, then the sequence $H_r := \sum_{u+v=r} G_u \circ N_v$ ($0 \le r \le m$) is an $L$-preserving length-$m$ higher $k$-derivation with $H_0 = \mathrm{id}_A$ and $H_1 = G_0 \circ N_1 + G_1 \circ N_0 = \theta_1 + \theta_2$.
27. Indeed, for any $a, b \in A$, $H_r(ab) = \sum_{u+v=r} \sum_{p+q=v} G_u(N_p(a) N_q(b)) = \sum_{u_1+u_2+p+q=r} G_{u_1}(N_p(a)) G_{u_2}(N_q(b)) = \sum_{a'+b'=r} H_{a'}(a) H_{b'}(b)$, and $N_v(L) \subseteq L$ together with $G_u(L) \subseteq L$ yields $H_r(L) \subseteq L$.
28. Thus $\operatorname{Ider}_k(L; m)$ is closed under finite sums, so every finite sum $\sum_t h_t \theta_t$ with $h_t \in M_1(L) + L$ and $\theta_t \in \operatorname{Der}_k(L)$ belongs to $\operatorname{Ider}_k(L; m)$, establishing $(M_1(L) + L) \cdot \operatorname{Der}_k(L) \subseteq \operatorname{Ider}_k(L; m)$.
