+++
title = "Explicit point-line incidence bound from refined crossing-number constant"
kind = "claim"
sources = ["ref-comb#crossing-bounds"]
+++

## Statement

Let $P \subset \mathbb{R}^2$ be a finite set of $n \ge 1$ points and let $L$ be a finite set of $\ell \ge 0$ distinct straight lines in $\mathbb{R}^2$. Let $I(P, L) := |\{(p, \lambda) \in P \times L : p \in \lambda\}|$ be the number of point-line incidences. Then
$$I(P, L) \le \max\!\left(7 n,\; \left(\frac{29}{2}\right)^{1/3} n^{2/3} \ell^{2/3}\right) + \ell.$$

## Proof

1. Let $L_+ := \{\lambda \in L : |\lambda \cap P| \ge 1\}$ be the subset of lines containing at least one point of $P$, and put $\ell_+ := |L_+| \le \ell$. Lines outside $L_+$ contribute $0$ incidences, so $I(P, L) = \sum_{\lambda \in L_+} k_\lambda$, where $k_\lambda := |\lambda \cap P| \ge 1$.
2. Construct a straight-line drawing of a graph $G = (P, E)$ in $\mathbb{R}^2$ as follows: along each line $\lambda \in L_+$, order the $k_\lambda$ points of $\lambda \cap P$ linearly along $\lambda$ and join each consecutive pair by the line segment lying on $\lambda$. Because two distinct points of $\mathbb{R}^2$ determine a unique straight line, no pair of vertices receives parallel edges from distinct lines, and consecutive points on a line are distinct so there are no loops. Thus $G$ is a simple graph on $n = |P|$ vertices with $m := |E| = \sum_{\lambda \in L_+} (k_\lambda - 1) = I(P, L) - \ell_+$.
3. Every interior crossing between two edges in this drawing occurs at an intersection point of two distinct lines in $L_+$ (segments on the same line are interior-disjoint, and two distinct lines meet in at most one point). Consequently,
$$\operatorname{cr}(G) \le \binom{\ell_+}{2} = \frac{\ell_+ (\ell_+ - 1)}{2} \le \frac{\ell^2}{2}.$$
4. Case 1: $m < 7 n$. Then $I(P, L) = m + \ell_+ < 7 n + \ell \le \max\!\left(7 n,\; (29/2)^{1/3} n^{2/3} \ell^{2/3}\right) + \ell$.
5. Case 2: $m \ge 7 n$. By Theorem 4.1 of `ref-comb#crossing-bounds`, the simple graph $G$ satisfies $\operatorname{cr}(G) \ge \frac{1}{29} \frac{m^3}{n^2}$. Combining this with Step 3 gives
$$\frac{1}{29} \frac{m^3}{n^2} \le \frac{\ell^2}{2} \implies m^3 \le \frac{29}{2} n^2 \ell^2 \implies m \le \left(\frac{29}{2}\right)^{1/3} n^{2/3} \ell^{2/3}.$$
6. Substituting into $I(P, L) = m + \ell_+ \le m + \ell$ yields the claimed inequality in both cases.
