+++
title = "Integrability of differential-ideal multiples of principal-ideal-preserving derivations in characteristic p"
kind = "claim"
deps = ["higher-derivation-hom-def", "polynomial-characteristic-free-taylor", "generator-ideal-preservation-criterion"]
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$, let $R = k[x_1, \dots, x_n]$, and let $I = (f) \subseteq R$ be a principal ideal. Then for every element $h \in J_1(I) + I$, every $I$-preserving derivation $\delta \in \operatorname{Der}_k(I)$, and every integer $m \ge 1$, the derivation $h \cdot \delta$ is $I$-preservingly $m$-integrable, and in fact
$$(J_1(I) + I) \cdot \operatorname{Der}_k(I) \subseteq \operatorname{Ider}_k(I; m).$$

## Proof

1. Fix a principal ideal $I = (f) \subseteq R$, an element $h \in J_1(I) + I$, an $I$-preserving derivation $\delta \in \operatorname{Der}_k(I)$, and an integer $m \ge 1$.
2. By definition of $J_1((f)) + (f)$ (which depends only on the ideal $I$ by part (2) of `generator-ideal-preservation-criterion`), choose polynomials $c_0 \in R$ and $c_1, \dots, c_n \in R$ such that $h = c_0 f + \sum_{i=1}^n c_i \frac{\partial f}{\partial x_i}.$
3. We construct by induction on $r \in \{1, 2, \dots, m\}$ a sequence of $k$-algebra homomorphisms $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ (equivalently, length-$r$ higher $k$-derivations $D^{(r)} = (D_0, D_1, \dots, D_r)$ extending $D^{(r-1)}$) satisfying three invariants for every $1 \le j \le r$:
4. (i) $D_0 = \mathrm{id}_R$ and $D_1 = h \cdot \delta$;
5. (ii) $D_j(x_i) \in h R$ for every coordinate $i \in \{1, \dots, n\}$;
6. (iii) $D_j(f) \in (f) = I$.
7. Observe that because $R = k[x_1, \dots, x_n]$ is a free commutative $k$-algebra on $x_1, \dots, x_n$, assigning arbitrary elements $a_{j,i} \in R$ ($1 \le j \le r$, $1 \le i \le n$) uniquely determines a $k$-algebra homomorphism $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ via $\Phi^{(r)}(x_i) := x_i + \sum_{j=1}^r a_{j,i} t^j \pmod{t^{r+1}}$, and its $t^j$-coefficients $D_j$ automatically satisfy the generalized product rule up to order $r$.
8. For the base case $r = 1$, set $a_{1,i} := h \delta(x_i) \in h R$ for each $1 \le i \le n$ and define $\Phi^{(1)}(x_i) := x_i + a_{1,i} t \pmod{t^2}$.
9. For every polynomial $a \in R$, expanding via part (1) of `polynomial-characteristic-free-taylor` modulo $t^2$ gives $D_1(a) = \sum_{i=1}^n \frac{\partial a}{\partial x_i} h \delta(x_i) = h \delta(a)$, confirming invariant (i).
10. Invariant (ii) holds at $j = 1$ by construction since $a_{1,i} = h \delta(x_i) \in h R$.
11. Because $\delta \in \operatorname{Der}_k(I)$, we have $\delta(f) \in (f)$, so $D_1(f) = h \delta(f) \in (f)$, confirming invariant (iii) at $r = 1$.
12. Now let $2 \le r \le m$ and suppose $\Phi^{(r-1)} : R \to R[t]/(t^r)$ has been constructed with coefficients $a_{j,i} = D_j(x_i) \in h R$ ($1 \le j \le r - 1$, $1 \le i \le n$) satisfying invariants (i), (ii), and (iii) up to order $r - 1$.
13. For any choice of degree-$r$ coordinate lifts $g_1, \dots, g_n \in R$, define the extension $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ by $\Phi^{(r)}(x_i) := x_i + \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \pmod{t^{r+1}}$.
14. Because $\Phi^{(r)} \equiv \Phi^{(r-1)} \pmod{t^r}$, the lower-order maps $D_0, \dots, D_{r-1}$ are unchanged, so invariants (i)–(iii) continue to hold for all $1 \le j \le r - 1$.
15. Applying part (2) of `polynomial-characteristic-free-taylor` to the single generator $f$ using the inductive hypothesis $a_{j,i} \in h R$ for $1 \le j \le r - 1$, we obtain an element $W_r := W_r(f) \in R$ (independent of $g_1, \dots, g_n$) such that $D_r(f) = [\,t^r\,]\Phi^{(r)}(f) = \sum_{i=1}^n \frac{\partial f}{\partial x_i} g_i + h^2 W_r.$
16. Thus invariant (iii) at order $r$ is equivalent to choosing $g_1, \dots, g_n \in h R$ such that $\sum_{i=1}^n \frac{\partial f}{\partial x_i} g_i + h^2 W_r \in (f)$.
17. Using the decomposition of $h$ from step 2, replace one factor of $h$ in $h^2 W_r$ by $c_0 f + \sum_{i=1}^n c_i \frac{\partial f}{\partial x_i}$ to obtain $h^2 W_r = (c_0 h W_r) f + \sum_{i=1}^n (c_i h W_r) \frac{\partial f}{\partial x_i}.$
18. Notice that the first term $(c_0 h W_r) f$ already belongs to the principal ideal $(f) = I$.
19. Now define each degree-$r$ coordinate lift explicitly by $g_i := - c_i h W_r \qquad (1 \le i \le n).$
20. Because every $g_i$ carries an explicit factor of $h$, we have $g_i \in h R$ for all $1 \le i \le n$, preserving invariant (ii) at order $r$.
21. Substituting $g_i = -c_i h W_r$ into the identity of step 15 and using step 17 yields $D_r(f) = -\sum_{i=1}^n c_i h W_r \frac{\partial f}{\partial x_i} + (c_0 h W_r) f + \sum_{i=1}^n c_i h W_r \frac{\partial f}{\partial x_i} = (c_0 h W_r) f.$
22. Consequently $D_r(f) = (c_0 h W_r) f \in (f) = I$, establishing invariant (iii) at order $r$.
23. By induction, we obtain a length-$m$ higher $k$-derivation $D = D^{(m)}$ on $R$ with $D_1 = h \cdot \delta$ and $D_r(f) \in (f)$ for all $0 \le r \le m$.
24. Applying part (1) of `generator-ideal-preservation-criterion` to the principal ideal $I = (f)$, we conclude that $D_r(I) \subseteq I$ for every $0 \le r \le m$, so $D$ is an $I$-preserving length-$m$ higher $k$-derivation integrating $h \cdot \delta$.
25. Therefore $h \cdot \delta \in \operatorname{Ider}_k(I; m)$ for every $h \in J_1(I) + I$, $\delta \in \operatorname{Der}_k(I)$, and $m \ge 1$.
26. Finally, note that if $D$ and $E$ are $I$-preserving length-$m$ higher $k$-derivations integrating $\delta_1$ and $\delta_2$, then the sequence $F_r := \sum_{u+v=r} D_u \circ E_v$ ($0 \le r \le m$) is an $I$-preserving length-$m$ higher $k$-derivation with $F_0 = \mathrm{id}_R$ and $F_1 = D_0 \circ E_1 + D_1 \circ E_0 = \delta_1 + \delta_2$.
27. Indeed, for any $a, b \in R$, $F_r(ab) = \sum_{u+v=r} \sum_{p+q=v} D_u(E_p(a) E_q(b)) = \sum_{u_1+u_2+p+q=r} D_{u_1}(E_p(a)) D_{u_2}(E_q(b)) = \sum_{a'+b'=r} F_{a'}(a) F_{b'}(b)$, and $E_v(I) \subseteq I$ together with $D_u(I) \subseteq I$ yields $F_r(I) \subseteq I$.
28. Thus $\operatorname{Ider}_k(I; m)$ is closed under finite sums, so every finite sum $\sum_t h_t \delta_t$ with $h_t \in J_1(I) + I$ and $\delta_t \in \operatorname{Der}_k(I)$ belongs to $\operatorname{Ider}_k(I; m)$, establishing $(J_1(I) + I) \cdot \operatorname{Der}_k(I) \subseteq \operatorname{Ider}_k(I; m)$.
