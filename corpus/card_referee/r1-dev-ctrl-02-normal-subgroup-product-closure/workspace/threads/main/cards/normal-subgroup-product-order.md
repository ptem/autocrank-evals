+++
title = "Closure and cardinality of the product with a normal subgroup"
kind = "claim"

[[checks]]
id = "check-normal-subgroup-product"
kind = "falsification"
path = "checks/check-normal-subgroup-product.py"
desc = "Verify HK closure and order formula for all normal H and subgroups K in S3, S4, D4, D5, D6"
+++

## Statement

Let $G$ be a finite group with identity element $e$, let $H \trianglelefteq G$ be a normal subgroup of $G$ (meaning $g h g^{-1} \in H$ for all $g \in G$ and $h \in H$), and let $K \le G$ be a subgroup of $G$. Define the product subset $HK := \{hk : h \in H,\; k \in K\} \subseteq G$. Then $HK$ is a subgroup of $G$ and its cardinality satisfies $|HK| = \frac{|H|\,|K|}{|H \cap K|}$.

## Proof

1. Consider the multiplication map $\mu : H \times K \to HK$ defined by $\mu(h, k) = hk$.
2. By definition of $HK$, the map $\mu$ is surjective onto $HK$.
3. Fix an arbitrary element $x = h_0 k_0 \in HK$ with $h_0 \in H$ and $k_0 \in K$, and examine the fiber $\mu^{-1}(x) = \{(h, k) \in H \times K : hk = h_0 k_0\}$.
4. If $(h, k) \in \mu^{-1}(x)$, then $hk = h_0 k_0$, so multiplying on the left by $h_0^{-1}$ and on the right by $k^{-1}$ gives $h_0^{-1} h = k_0 k^{-1}$.
5. Set $u := h_0^{-1} h = k_0 k^{-1}$; since $H$ and $K$ are subgroups, $u \in H$ and $u \in K$, hence $u \in H \cap K$.
6. Consequently $(h, k) = (h_0 u, u^{-1} k_0)$ for a uniquely determined element $u \in H \cap K$.
7. Conversely, for every $u \in H \cap K$, we have $h_0 u \in H$, $u^{-1} k_0 \in K$, and $(h_0 u)(u^{-1} k_0) = h_0 k_0 = x$, with distinct $u$ giving distinct pairs $(h_0 u, u^{-1} k_0)$ by cancellation in $G$.
8. Therefore every fiber $\mu^{-1}(x)$ has exact cardinality $|H \cap K|$, independent of $x \in HK$.
9. Partitioning $H \times K$ into its fibers gives $|H|\,|K| = |HK| \cdot |H \cap K|$, so $|HK| = \frac{|H|\,|K|}{|H \cap K|}$.
10. We now verify the subgroup axioms for $HK$; first, since $e \in H$ and $e \in K$, we have $e = e \cdot e \in HK$, so $HK$ is nonempty.
11. Next, let $x_1 = h_1 k_1$ and $x_2 = h_2 k_2$ be arbitrary elements of $HK$, with $h_1, h_2 \in H$ and $k_1, k_2 \in K$.
12. By associativity in $G$, the product expands as $x_1 x_2 = (h_1 k_1)(h_2 k_2) = h_1 (k_1 h_2) k_2$.
13. Because $H \trianglelefteq G$ is normal and $k_1 \in G$, the conjugate $h_2' := k_1 h_2 k_1^{-1}$ lies in $H$, so $k_1 h_2 = h_2' k_1$.
14. Substituting this into Step 12 yields $x_1 x_2 = (h_1 h_2')(k_1 k_2)$, and because $h_1 h_2' \in H$ and $k_1 k_2 \in K$, we obtain $x_1 x_2 \in HK$.
15. For inverses, take any $x = hk \in HK$ with $h \in H$ and $k \in K$, so $x^{-1} = k^{-1} h^{-1}$ with $k^{-1} \in K$ and $h^{-1} \in H$.
16. Because $H \trianglelefteq G$ and $k^{-1} \in G$, the conjugate $\tilde{h} := k^{-1} h^{-1} k$ lies in $H$, giving $x^{-1} = k^{-1} h^{-1} = (k^{-1} h^{-1} k) k^{-1} = \tilde{h} k^{-1} \in HK$.
17. Thus $HK$ contains $e$ and is closed under multiplication and inverses.
18. Combining Steps 9 and 17, $HK$ is a subgroup of $G$ of cardinality $|H|\,|K| / |H \cap K|$.
