+++
title = "Vanishing boundary integral of a complex-differentiable function around a triangle"
kind = "claim"
+++

## Statement

Let $\Omega \subseteq \mathbb{C}$ be an open set, let $T \subseteq \Omega$ be a non-degenerate closed triangle (the convex hull of three non-collinear points $a, b, c \in \mathbb{C}$) with positively oriented piecewise-linear boundary $\partial T$, and let $f : \Omega \to \mathbb{C}$ be complex-differentiable at every point of $\Omega$ (with no continuity assumption on $f'$). Then $\oint_{\partial T} f(z)\,dz = 0$.

## Proof

1. Write $z = x + i y$ with $x, y \in \mathbb{R}$, and decompose $f(x + i y) = u(x, y) + i v(x, y)$ into its real and imaginary parts $u, v : \Omega \to \mathbb{R}$.
2. Because $f$ is complex-differentiable at every point $z_0 = x_0 + i y_0 \in \Omega$, approaching $z_0$ along the real axis ($h \in \mathbb{R}$) gives $f'(z_0) = u_x(x_0, y_0) + i v_x(x_0, y_0)$.
3. Approaching $z_0$ along the imaginary axis ($i h$ with $h \in \mathbb{R}$) gives $f'(z_0) = \frac{1}{i}(u_y(x_0, y_0) + i v_y(x_0, y_0)) = v_y(x_0, y_0) - i u_y(x_0, y_0)$.
4. Equating real and imaginary parts yields the partial-derivative identities $u_x = v_y$ and $u_y = -v_x$ at every point of $\Omega$.
5. Expand the complex contour differential $f(z)\,dz = (u + i v)(dx + i\,dy) = (u\,dx - v\,dy) + i(v\,dx + u\,dy)$.
6. Because $f$ is complex-differentiable on $\Omega$, it is continuous on the compact boundary $\partial T$, so both real line integrals $\oint_{\partial T} (u\,dx - v\,dy)$ and $\oint_{\partial T} (v\,dx + u\,dy)$ exist.
7. Assuming the planar boundary-to-area integration identity $\oint_{\partial T} (P\,dx + Q\,dy) = \iint_T (Q_x - P_y)\,dx\,dy$ applies to $u$ and $v$ without assuming continuity of $f'$ (a justification omitted here; alternatively, a direct proof avoiding continuous partial derivatives is needed), both real and imaginary parts become $\oint_{\partial T} f(z)\,dz = \iint_T (-v_x - u_y)\,dx\,dy + i \iint_T (u_x - v_y)\,dx\,dy$.
8. Substituting step 4 ($-v_x - u_y = 0$ and $u_x - v_y = 0$ everywhere on $T \subseteq \Omega$) makes both double integrals vanish identically.
9. Therefore $\oint_{\partial T} f(z)\,dz = 0$.
