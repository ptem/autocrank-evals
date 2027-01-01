+++
title = "Generator criterion for ideal-preserving higher derivations"
kind = "lemma"
deps = ["higher-derivation-hom-def"]
+++

## Statement

Let $R = k[x_1, \dots, x_n]$, let $I = (f_1, \dots, f_s) \subseteq R$ be a finitely generated ideal, and let $D = (D_0, D_1, \dots, D_m)$ be a length-$m$ higher $k$-derivation on $R$ with associated homomorphism $\Phi_D : R \to R[t]/(t^{m+1})$.
1. $D$ is $I$-preserving ($D_r(I) \subseteq I$ for all $0 \le r \le m$) if and only if $D_r(f_\ell) \in I$ for all $1 \le \ell \le s$ and all $0 \le r \le m$.
2. The ideal $J_1(I) + I$ is independent of the choice of finite generating set $f_1, \dots, f_s$ of $I$.

## Proof

1. For part (1), necessity is immediate since each $f_\ell \in I$.
2. Conversely, assume $D_r(f_\ell) \in I$ for all $1 \le \ell \le s$ and $0 \le r \le m$, which means $\Phi_D(f_\ell) \in I \cdot R[t]/(t^{m+1})$ for each $\ell$.
3. Take an arbitrary element $a \in I$ and write $a = \sum_{\ell=1}^s u_\ell f_\ell$ with $u_\ell \in R$.
4. Because $\Phi_D : R \to R[t]/(t^{m+1})$ is a ring homomorphism, $\Phi_D(a) = \sum_{\ell=1}^s \Phi_D(u_\ell) \Phi_D(f_\ell)$.
5. Since $I \cdot R[t]/(t^{m+1})$ is an ideal of $R[t]/(t^{m+1})$ containing every $\Phi_D(f_\ell)$, we obtain $\Phi_D(a) \in I \cdot R[t]/(t^{m+1})$, so the coefficient $D_r(a)$ of $t^r$ lies in $I$ for every $0 \le r \le m$.
6. For part (2), let $f_1, \dots, f_s$ and $f'_1, \dots, f'_{s'}$ be two finite generating sets of $I$, and write $f'_q = \sum_{\ell=1}^s b_{q,\ell} f_\ell$ with $b_{q,\ell} \in R$.
7. By the product rule for partial derivatives, $\frac{\partial f'_q}{\partial x_i} = \sum_{\ell=1}^s \frac{\partial b_{q,\ell}}{\partial x_i} f_\ell + \sum_{\ell=1}^s b_{q,\ell} \frac{\partial f_\ell}{\partial x_i} \in I + \big(\frac{\partial f_\ell}{\partial x_i}\big)$.
8. By symmetry between the two generating sets, the ideals $\big(\frac{\partial f_\ell}{\partial x_i}\big) + I$ and $\big(\frac{\partial f'_q}{\partial x_i}\big) + I$ coincide.
