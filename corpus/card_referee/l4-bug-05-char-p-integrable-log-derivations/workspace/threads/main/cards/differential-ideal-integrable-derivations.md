+++
title = "Integrability of differential-ideal multiples of ideal-preserving derivations in characteristic p"
kind = "claim"
deps = ["higher-derivation-hom-def", "polynomial-characteristic-free-taylor", "generator-ideal-preservation-criterion"]
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$, let $R = k[x_1, \dots, x_n]$, and let $I = (f_1, \dots, f_s) \subseteq R$ be a finitely generated ideal. Then for every element $h \in J_1(I) + I$, every $I$-preserving derivation $\delta \in \operatorname{Der}_k(I)$, and every integer $m \ge 1$, the derivation $h \cdot \delta$ is $I$-preservingly $m$-integrable:
$$(J_1(I) + I) \cdot \operatorname{Der}_k(I) \subseteq \operatorname{Ider}_k(I; m).$$

## Proof

1. Fix a finitely generated ideal $I = (f_1, \dots, f_s) \subseteq R$, an element $h \in J_1(I) + I$, an $I$-preserving derivation $\delta \in \operatorname{Der}_k(I)$, and an integer $m \ge 1$.
2. By definition of $J_1(I) + I$ (which is independent of the generating set by part (2) of `generator-ideal-preservation-criterion`), choose polynomials $c_{0,\ell} \in R$ ($1 \le \ell \le s$) and $c_{\ell, i} \in R$ ($1 \le \ell \le s$, $1 \le i \le n$) such that $h = \sum_{\ell=1}^s c_{0,\ell} f_\ell + \sum_{\ell=1}^s \sum_{i=1}^n c_{\ell, i} \frac{\partial f_\ell}{\partial x_i}.$
3. We construct by induction on $r \in \{1, 2, \dots, m\}$ a sequence of $k$-algebra homomorphisms $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ (equivalently, length-$r$ higher $k$-derivations $D^{(r)} = (D_0, D_1, \dots, D_r)$ extending $D^{(r-1)}$) satisfying three invariants for every $1 \le j \le r$:
4. (i) $D_0 = \mathrm{id}_R$ and $D_1 = h \cdot \delta$;
5. (ii) $D_j(x_i) \in h R$ for every coordinate $i \in \{1, \dots, n\}$;
6. (iii) $D_j(f_\ell) \in I$ for every generator $\ell \in \{1, \dots, s\}$.
7. Observe that because $R = k[x_1, \dots, x_n]$ is a free commutative $k$-algebra on $x_1, \dots, x_n$, assigning arbitrary elements $a_{j,i} \in R$ ($1 \le j \le r$, $1 \le i \le n$) uniquely determines a $k$-algebra homomorphism $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ via $\Phi^{(r)}(x_i) := x_i + \sum_{j=1}^r a_{j,i} t^j \pmod{t^{r+1}}$, and its $t^j$-coefficients $D_j$ automatically satisfy the generalized product rule up to order $r$.
8. For the base case $r = 1$, set $a_{1,i} := h \delta(x_i) \in h R$ for each $1 \le i \le n$ and define $\Phi^{(1)}(x_i) := x_i + a_{1,i} t \pmod{t^2}$.
9. For every polynomial $a \in R$, expanding via part (1) of `polynomial-characteristic-free-taylor` modulo $t^2$ gives $D_1(a) = \sum_{i=1}^n \frac{\partial a}{\partial x_i} h \delta(x_i) = h \delta(a)$, confirming invariant (i).
10. Invariant (ii) holds at $j = 1$ by construction since $a_{1,i} = h \delta(x_i) \in h R$.
11. Because $\delta \in \operatorname{Der}_k(I)$, we have $\delta(f_\ell) \in I$ for every $1 \le \ell \le s$, so $D_1(f_\ell) = h \delta(f_\ell) \in I$, confirming invariant (iii) at $r = 1$.
12. Now let $2 \le r \le m$ and suppose $\Phi^{(r-1)} : R \to R[t]/(t^r)$ has been constructed with coefficients $a_{j,i} = D_j(x_i) \in h R$ ($1 \le j \le r - 1$, $1 \le i \le n$) satisfying invariants (i), (ii), and (iii) up to order $r - 1$.
13. For any choice of degree-$r$ coordinate lifts $g_1, \dots, g_n \in R$, define the extension $\Phi^{(r)} : R \to R[t]/(t^{r+1})$ by $\Phi^{(r)}(x_i) := x_i + \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \pmod{t^{r+1}}$.
14. Because $\Phi^{(r)} \equiv \Phi^{(r-1)} \pmod{t^r}$, the lower-order maps $D_0, \dots, D_{r-1}$ are unchanged, so invariants (i)–(iii) continue to hold for all $1 \le j \le r - 1$.
15. Applying part (2) of `polynomial-characteristic-free-taylor` to each generator $f_\ell$ ($\ell = 1, \dots, s$) using the inductive hypothesis $a_{j,i} \in h R$ for $1 \le j \le r - 1$, we obtain elements $W_{r,\ell} := W_r(f_\ell) \in R$ (independent of $g_1, \dots, g_n$) such that $D_r(f_\ell) = [\,t^r\,]\Phi^{(r)}(f_\ell) = \sum_{i=1}^n \frac{\partial f_\ell}{\partial x_i} g_i + h^2 W_{r,\ell} \qquad (1 \le \ell \le s).$
16. Thus invariant (iii) at order $r$ is equivalent to finding $g_1, \dots, g_n \in h R$ satisfying the congruence $\sum_{i=1}^n \frac{\partial f_\ell}{\partial x_i} g_i + h^2 W_{r,\ell} \equiv 0 \pmod{I}$ simultaneously for every $\ell = 1, \dots, s$.
17. Using the decomposition of $h$ from step 2, multiply one factor of $h$ in $h^2 W_{r,\ell}$ by the expansion of $h$ to write $h^2 W_{r,\ell} = h W_{r,\ell} \sum_{q=1}^s c_{0,q} f_q + \sum_{q=1}^s \sum_{i=1}^n (c_{q,i} h W_{r,\ell}) \frac{\partial f_q}{\partial x_i}.$
18. Notice that the first sum $\sum_{q=1}^s (c_{0,q} h W_{r,\ell}) f_q$ already belongs to $I = (f_1, \dots, f_s)$ for every $\ell$.
19. To cancel the remaining differential terms simultaneously across all generators $f_1, \dots, f_s$, define for each coordinate $i \in \{1, \dots, n\}$ the lift $g_i := - h \sum_{q=1}^s c_{q,i} W_{r,q}.$
20. Because every summand carries an explicit factor of $h$, we immediately have $g_i \in h R$ for all $1 \le i \le n$, preserving invariant (ii) at order $r$.
21. Substituting $g_i = -h \sum_{q=1}^s c_{q,i} W_{r,q}$ into the expression for $D_r(f_\ell)$ from step 15 cancels the Jacobian sum in step 17 against $\sum_{i=1}^n \frac{\partial f_\ell}{\partial x_i} g_i$, leaving only the ideal combination $\sum_{q=1}^s (c_{0,q} h W_{r,\ell}) f_q$.
22. Consequently $D_r(f_\ell) \in I$ holds for every $\ell \in \{1, \dots, s\}$, establishing invariant (iii) at order $r$.
23. By induction, we obtain a length-$m$ higher $k$-derivation $D = D^{(m)}$ on $R$ with $D_1 = h \cdot \delta$ and $D_r(f_\ell) \in I$ for all $0 \le r \le m$ and $1 \le \ell \le s$.
24. Applying part (1) of `generator-ideal-preservation-criterion`, we conclude that $D_r(I) \subseteq I$ for every $0 \le r \le m$, so $D$ is an $I$-preserving length-$m$ higher $k$-derivation integrating $h \cdot \delta$.
25. Therefore $h \cdot \delta \in \operatorname{Ider}_k(I; m)$ for every $h \in J_1(I) + I$, $\delta \in \operatorname{Der}_k(I)$, and $m \ge 1$.
26. Finally, note that if $D$ and $E$ are $I$-preserving length-$m$ higher $k$-derivations integrating $\delta_1$ and $\delta_2$, then the composite homomorphism $\Phi_D \star \Phi_E$ defined by $F_r := \sum_{u+v=r} D_u \circ E_v$ is an $I$-preserving length-$m$ higher $k$-derivation with $F_1 = \delta_1 + \delta_2$.
27. Indeed, for any $a, b \in R$, $F_r(ab) = \sum_{u+v=r} \sum_{p+q=v} D_u(E_p(a) E_q(b)) = \sum_{u_1+u_2+p+q=r} D_{u_1}(E_p(a)) D_{u_2}(E_q(b)) = \sum_{a'+b'=r} F_{a'}(a) F_{b'}(b)$, and $E_v(I) \subseteq I$ together with $D_u(I) \subseteq I$ yields $F_r(I) \subseteq I$.
28. Thus $\operatorname{Ider}_k(I; m)$ is an additive subgroup of $\operatorname{Der}_k(I)$, so every finite sum $\sum_t h_t \delta_t$ with $h_t \in J_1(I) + I$ and $\delta_t \in \operatorname{Der}_k(I)$ belongs to $\operatorname{Ider}_k(I; m)$, establishing $(J_1(I) + I) \cdot \operatorname{Der}_k(I) \subseteq \operatorname{Ider}_k(I; m)$.
