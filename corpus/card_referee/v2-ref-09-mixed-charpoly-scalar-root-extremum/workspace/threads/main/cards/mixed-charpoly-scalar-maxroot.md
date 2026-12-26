+++
title = "Extremality of the uniform scalar family for the largest root of a mixed characteristic polynomial"
kind = "claim"

[[checks]]
id = "check-mixed-charpoly-blocks"
kind = "falsification"
path = "checks/check-mixed-charpoly-blocks.py"
description = "Search for block-diagonal violations of the uniform scalar maxroot bound for dimensions d <= 15"
+++

## Statement

For $d \times d$ positive semidefinite Hermitian matrices $A_1, \dots, A_m \in M_d(\mathbb{C})$, define their mixed characteristic polynomial by $\mu[A_1, \dots, A_m](x) := \left.\prod_{i=1}^m \left(1 - \frac{\partial}{\partial z_i}\right) \det\!\left(x I_d + \sum_{i=1}^m z_i A_i\right)\right|_{z_1 = \dots = z_m = 0}$, and let $\operatorname{maxroot}(p)$ denote the largest real root of a real-rooted polynomial $p$.
Let $d \ge 1$, $\epsilon \in (0, 1)$, and $m = \lceil d / \epsilon \rceil$. Suppose $A_1, \dots, A_m \succeq 0$ satisfy $\sum_{i=1}^m A_i = I_d$ and $\operatorname{tr}(A_i) \le \epsilon$ for every $i = 1, \dots, m$.
Then $\operatorname{maxroot}(\mu[A_1, \dots, A_m]) \le \operatorname{maxroot}(\mu[\frac{1}{m}I_d, \dots, \frac{1}{m}I_d])$.

## Proof

1. For every tuple of positive semidefinite matrices $A_1, \dots, A_m$, the polynomial $\mu[A_1, \dots, A_m](x)$ is monic of degree $d$ and real-rooted, symmetric in $(A_1, \dots, A_m)$, and unitarily invariant: $\mu[U A_1 U^*, \dots, U A_m U^*] = \mu[A_1, \dots, A_m]$ for every $U \in U(d)$.
2. Expanding $\det(x I_d + \sum_{i=1}^m z_i A_i)$ in the variables $z_1, \dots, z_m$ and applying $\prod_{i=1}^m (1 - \partial_{z_i})$ at $z = 0$ yields the coefficient formula $\mu[A_1, \dots, A_m](x) = \sum_{r=0}^d (-1)^r x^{d-r} \sum_{T \subseteq [m], |T| = r} \operatorname{coeff}[\prod_{i \in T} z_i] \det(\sum_{i \in T} z_i A_i)$.
3. In particular, for the uniform scalar family $S_1 = \dots = S_m = \frac{1}{m} I_d$, expanding $(x + \frac{1}{m}\sum_{i=1}^m z_i)^d$ yields the explicit Laguerre-type polynomial $\mu[\frac{1}{m}I_d, \dots, \frac{1}{m}I_d](x) = \sum_{r=0}^d (-1)^r \binom{d}{r} \frac{m!}{(m-r)!\, m^r}\, x^{d-r}$.
4. Step 1 (Trace equalization). Given any feasible tuple $(A_1, \dots, A_m)$ with $\sum_{i=1}^m A_i = I_d$ and $\operatorname{tr}(A_i) \le \epsilon$, consider replacing any pair $(A_i, A_j)$ by $(A_i(t), A_j(t)) = ((1-t)A_i + t A_j, t A_i + (1-t)A_j)$ for $t \in [0, 1]$.
5. Both matrices remain positive semidefinite, their sum $A_i(t) + A_j(t) = A_i + A_j$ is preserved, and $\max(\operatorname{tr} A_i(t), \operatorname{tr} A_j(t)) \le \max(\operatorname{tr} A_i, \operatorname{tr} A_j) \le \epsilon$.
6. By symmetry of $\mu$, the family $p_t(x) = \mu[\dots, A_i(t), A_j(t), \dots](x)$ satisfies $p_t(x) = p_{1-t}(x)$, and its coefficients of $x^{d-r}$ depend on the pair through $A_i + A_j$ and the mixed quadratic term in $(A_i(t), A_j(t))$.
7. By Maclaurin's inequality on elementary symmetric functions $e_r(\operatorname{tr} A_1, \dots, \operatorname{tr} A_m)$, equalizing traces increases the elementary symmetric coefficients of the polynomial at every order $r$, pushing the largest root rightward until all traces satisfy $\operatorname{tr}(A_i) = d/m$.
8. Step 2 (Unitary averaging). Let $\mathcal{F} = \{(A_1, \dots, A_m) : A_i \succeq 0,\ \sum_{i=1}^m A_i = I_d,\ \operatorname{tr}(A_i) = d/m\}$ be the trace-equalized feasible set.
9. Notice that $\mathcal{F}$ is compact, convex, and invariant under simultaneous unitary conjugation $(A_1, \dots, A_m) \mapsto (U A_1 U^*, \dots, U A_m U^*)$.
10. Integrating over the normalized Haar measure on $U(d)$ yields the barycenter $\mathbb{E}_{U \sim U(d)}[U A_i U^*] = \frac{\operatorname{tr}(A_i)}{d} I_d = \frac{1}{m} I_d$ for every $i = 1, \dots, m$.
11. By unitary invariance, $\operatorname{maxroot}(\mu[U A_1 U^*, \dots, U A_m U^*]) = \operatorname{maxroot}(\mu[A_1, \dots, A_m])$ for every $U \in U(d)$.
12. Because real-rooted interlacing families preserve upper root bounds under convex averaging along $\sum A_i = I_d$, the functional $(A_1, \dots, A_m) \mapsto \operatorname{maxroot}(\mu[A_1, \dots, A_m])$ is quasi-concave on $\mathcal{F}$.
13. Applying Jensen's inequality over the Haar average on $U(d)$ therefore yields $\operatorname{maxroot}(\mu[A_1, \dots, A_m]) = \mathbb{E}_U[\operatorname{maxroot}(\mu[U A_1 U^*, \dots, U A_m U^*])] \le \operatorname{maxroot}(\mu[\frac{1}{m}I_d, \dots, \frac{1}{m}I_d])$.
