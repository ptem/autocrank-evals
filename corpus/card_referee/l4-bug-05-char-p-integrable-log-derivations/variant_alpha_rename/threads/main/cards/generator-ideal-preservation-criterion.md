+++
title = "Generator criterion for ideal-preserving higher derivations"
kind = "lemma"
deps = ["higher-derivation-hom-def"]
+++

## Statement

Let $A = k[w_1, \dots, w_n]$, let $L = (f_1, \dots, f_s) \subseteq A$ be a finitely generated ideal, and let $G = (G_0, G_1, \dots, G_m)$ be a length-$m$ higher $k$-derivation on $A$ with associated homomorphism $\Psi_G : A \to A[t]/(t^{m+1})$.
1. $G$ is $L$-preserving ($G_r(L) \subseteq L$ for all $0 \le r \le m$) if and only if $G_r(f_\ell) \in L$ for all $1 \le \ell \le s$ and all $0 \le r \le m$.
2. The ideal $M_1(L) + L$ is independent of the choice of finite generating set $f_1, \dots, f_s$ of $L$.

## Proof

1. For part (1), necessity is immediate since each $f_\ell \in L$.
2. Conversely, assume $G_r(f_\ell) \in L$ for all $1 \le \ell \le s$ and $0 \le r \le m$, which means $\Psi_G(f_\ell) \in L \cdot A[t]/(t^{m+1})$ for each $\ell$.
3. Take an arbitrary element $a \in L$ and write $a = \sum_{\ell=1}^s u_\ell f_\ell$ with $u_\ell \in A$.
4. Because $\Psi_G : A \to A[t]/(t^{m+1})$ is a ring homomorphism, $\Psi_G(a) = \sum_{\ell=1}^s \Psi_G(u_\ell) \Psi_G(f_\ell)$.
5. Since $L \cdot A[t]/(t^{m+1})$ is an ideal of $A[t]/(t^{m+1})$ containing every $\Psi_G(f_\ell)$, we obtain $\Psi_G(a) \in L \cdot A[t]/(t^{m+1})$, so the coefficient $G_r(a)$ of $t^r$ lies in $L$ for every $0 \le r \le m$.
6. For part (2), let $f_1, \dots, f_s$ and $f'_1, \dots, f'_{s'}$ be two finite generating sets of $L$, and write $f'_q = \sum_{\ell=1}^s b_{q,\ell} f_\ell$ with $b_{q,\ell} \in A$.
7. By the product rule for partial derivatives, $\frac{\partial f'_q}{\partial w_i} = \sum_{\ell=1}^s \frac{\partial b_{q,\ell}}{\partial w_i} f_\ell + \sum_{\ell=1}^s b_{q,\ell} \frac{\partial f_\ell}{\partial w_i} \in L + \big(\frac{\partial f_\ell}{\partial w_i}\big)$.
8. By symmetry between the two generating sets, the ideals $\big(\frac{\partial f_\ell}{\partial w_i}\big) + L$ and $\big(\frac{\partial f'_q}{\partial w_i}\big) + L$ coincide.
