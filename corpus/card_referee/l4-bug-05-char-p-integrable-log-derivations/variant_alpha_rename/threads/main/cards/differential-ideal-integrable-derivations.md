+++
title = "Integrability of differential-ideal multiples of ideal-preserving derivations in characteristic p"
kind = "claim"
deps = ["higher-derivation-hom-def", "polynomial-characteristic-free-taylor", "generator-ideal-preservation-criterion"]
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$, let $A = k[w_1, \dots, w_n]$, and let $L = (f_1, \dots, f_s) \subseteq A$ be a finitely generated ideal. Then for every element $h \in M_1(L) + L$, every $L$-preserving derivation $\theta \in \operatorname{Der}_k(L)$, and every integer $m \ge 1$, the derivation $h \cdot \theta$ is $L$-preservingly $m$-integrable:
$$(M_1(L) + L) \cdot \operatorname{Der}_k(L) \subseteq \operatorname{Ider}_k(L; m).$$

## Proof

1. Fix a finitely generated ideal $L = (f_1, \dots, f_s) \subseteq A$, an element $h \in M_1(L) + L$, an $L$-preserving derivation $\theta \in \operatorname{Der}_k(L)$, and an integer $m \ge 1$.
2. By definition of $M_1(L) + L$ (which is independent of the generating set by part (2) of `generator-ideal-preservation-criterion`), choose polynomials $c_{0,\ell} \in A$ ($1 \le \ell \le s$) and $c_{\ell, i} \in A$ ($1 \le \ell \le s$, $1 \le i \le n$) such that $h = \sum_{\ell=1}^s c_{0,\ell} f_\ell + \sum_{\ell=1}^s \sum_{i=1}^n c_{\ell, i} \frac{\partial f_\ell}{\partial w_i}.$
3. We construct by induction on $r \in \{1, 2, \dots, m\}$ a sequence of $k$-algebra homomorphisms $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ (equivalently, length-$r$ higher $k$-derivations $G^{(r)} = (G_0, G_1, \dots, G_r)$ extending $G^{(r-1)}$) satisfying three invariants for every $1 \le j \le r$:
4. (i) $G_0 = \mathrm{id}_A$ and $G_1 = h \cdot \theta$;
5. (ii) $G_j(w_i) \in h A$ for every coordinate $i \in \{1, \dots, n\}$;
6. (iii) $G_j(f_\ell) \in L$ for every generator $\ell \in \{1, \dots, s\}$.
7. Observe that because $A = k[w_1, \dots, w_n]$ is a free commutative $k$-algebra on $w_1, \dots, w_n$, assigning arbitrary elements $a_{j,i} \in A$ ($1 \le j \le r$, $1 \le i \le n$) uniquely determines a $k$-algebra homomorphism $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ via $\Psi^{(r)}(w_i) := w_i + \sum_{j=1}^r a_{j,i} t^j \pmod{t^{r+1}}$, and its $t^j$-coefficients $G_j$ automatically satisfy the generalized product rule up to order $r$.
8. For the base case $r = 1$, set $a_{1,i} := h \theta(w_i) \in h A$ for each $1 \le i \le n$ and define $\Psi^{(1)}(w_i) := w_i + a_{1,i} t \pmod{t^2}$.
9. For every polynomial $a \in A$, expanding via part (1) of `polynomial-characteristic-free-taylor` modulo $t^2$ gives $G_1(a) = \sum_{i=1}^n \frac{\partial a}{\partial w_i} h \theta(w_i) = h \theta(a)$, confirming invariant (i).
10. Invariant (ii) holds at $j = 1$ by construction since $a_{1,i} = h \theta(w_i) \in h A$.
11. Because $\theta \in \operatorname{Der}_k(L)$, we have $\theta(f_\ell) \in L$ for every $1 \le \ell \le s$, so $G_1(f_\ell) = h \theta(f_\ell) \in L$, confirming invariant (iii) at $r = 1$.
12. Now let $2 \le r \le m$ and suppose $\Psi^{(r-1)} : A \to A[t]/(t^r)$ has been constructed with coefficients $a_{j,i} = G_j(w_i) \in h A$ ($1 \le j \le r - 1$, $1 \le i \le n$) satisfying invariants (i), (ii), and (iii) up to order $r - 1$.
13. For any choice of degree-$r$ coordinate lifts $g_1, \dots, g_n \in A$, define the extension $\Psi^{(r)} : A \to A[t]/(t^{r+1})$ by $\Psi^{(r)}(w_i) := w_i + \sum_{j=1}^{r-1} a_{j,i} t^j + g_i t^r \pmod{t^{r+1}}$.
14. Because $\Psi^{(r)} \equiv \Psi^{(r-1)} \pmod{t^r}$, the lower-order maps $G_0, \dots, G_{r-1}$ are unchanged, so invariants (i)–(iii) continue to hold for all $1 \le j \le r - 1$.
15. Applying part (2) of `polynomial-characteristic-free-taylor` to each generator $f_\ell$ ($\ell = 1, \dots, s$) using the inductive hypothesis $a_{j,i} \in h A$ for $1 \le j \le r - 1$, we obtain elements $V_{r,\ell} := V_r(f_\ell) \in A$ (independent of $g_1, \dots, g_n$) such that $G_r(f_\ell) = [\,t^r\,]\Psi^{(r)}(f_\ell) = \sum_{i=1}^n \frac{\partial f_\ell}{\partial w_i} g_i + h^2 V_{r,\ell} \qquad (1 \le \ell \le s).$
16. Thus invariant (iii) at order $r$ is equivalent to finding $g_1, \dots, g_n \in h A$ satisfying the congruence $\sum_{i=1}^n \frac{\partial f_\ell}{\partial w_i} g_i + h^2 V_{r,\ell} \equiv 0 \pmod{L}$ simultaneously for every $\ell = 1, \dots, s$.
17. Using the decomposition of $h$ from step 2, multiply one factor of $h$ in $h^2 V_{r,\ell}$ by the expansion of $h$ to write $h^2 V_{r,\ell} = h V_{r,\ell} \sum_{q=1}^s c_{0,q} f_q + \sum_{q=1}^s \sum_{i=1}^n (c_{q,i} h V_{r,\ell}) \frac{\partial f_q}{\partial w_i}.$
18. Notice that the first sum $\sum_{q=1}^s (c_{0,q} h V_{r,\ell}) f_q$ already belongs to $L = (f_1, \dots, f_s)$ for every $\ell$.
19. To cancel the remaining differential terms simultaneously across all generators $f_1, \dots, f_s$, define for each coordinate $i \in \{1, \dots, n\}$ the lift $g_i := - h \sum_{q=1}^s c_{q,i} V_{r,q}.$
20. Because every summand carries an explicit factor of $h$, we immediately have $g_i \in h A$ for all $1 \le i \le n$, preserving invariant (ii) at order $r$.
21. Substituting $g_i = -h \sum_{q=1}^s c_{q,i} V_{r,q}$ into the expression for $G_r(f_\ell)$ from step 15 cancels the Jacobian sum in step 17 against $\sum_{i=1}^n \frac{\partial f_\ell}{\partial w_i} g_i$, leaving only the ideal combination $\sum_{q=1}^s (c_{0,q} h V_{r,\ell}) f_q$.
22. Consequently $G_r(f_\ell) \in L$ holds for every $\ell \in \{1, \dots, s\}$, establishing invariant (iii) at order $r$.
23. By induction, we obtain a length-$m$ higher $k$-derivation $G = G^{(m)}$ on $A$ with $G_1 = h \cdot \theta$ and $G_r(f_\ell) \in L$ for all $0 \le r \le m$ and $1 \le \ell \le s$.
24. Applying part (1) of `generator-ideal-preservation-criterion`, we conclude that $G_r(L) \subseteq L$ for every $0 \le r \le m$, so $G$ is an $L$-preserving length-$m$ higher $k$-derivation integrating $h \cdot \theta$.
25. Therefore $h \cdot \theta \in \operatorname{Ider}_k(L; m)$ for every $h \in M_1(L) + L$, $\theta \in \operatorname{Der}_k(L)$, and $m \ge 1$.
26. Finally, note that if $G$ and $N$ are $L$-preserving length-$m$ higher $k$-derivations integrating $\theta_1$ and $\theta_2$, then the composite homomorphism $\Psi_G \star \Psi_N$ defined by $H_r := \sum_{u+v=r} G_u \circ N_v$ is an $L$-preserving length-$m$ higher $k$-derivation with $H_1 = \theta_1 + \theta_2$.
27. Indeed, for any $a, b \in A$, $H_r(ab) = \sum_{u+v=r} \sum_{p+q=v} G_u(N_p(a) N_q(b)) = \sum_{u_1+u_2+p+q=r} G_{u_1}(N_p(a)) G_{u_2}(N_q(b)) = \sum_{a'+b'=r} H_{a'}(a) H_{b'}(b)$, and $N_v(L) \subseteq L$ together with $G_u(L) \subseteq L$ yields $H_r(L) \subseteq L$.
28. Thus $\operatorname{Ider}_k(L; m)$ is an additive subgroup of $\operatorname{Der}_k(L)$, so every finite sum $\sum_t h_t \theta_t$ with $h_t \in M_1(L) + L$ and $\theta_t \in \operatorname{Der}_k(L)$ belongs to $\operatorname{Ider}_k(L; m)$, establishing $(M_1(L) + L) \cdot \operatorname{Der}_k(L) \subseteq \operatorname{Ider}_k(L; m)$.
