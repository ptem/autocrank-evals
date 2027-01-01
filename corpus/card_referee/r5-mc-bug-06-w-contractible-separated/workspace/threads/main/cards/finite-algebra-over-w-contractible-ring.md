+++
title = "Finite algebras over w-contractible rings are w-local"
kind = "claim"
deps = ["lem-finite-map-closed-separated", "lem-separated-valuative-uniqueness", "lem-w-contractible-local-strictly-henselian", "lem-closed-points-preimage"]
+++

## Statement

Let $A \to B$ be a finite homomorphism of commutative rings, and suppose that $A$ is a $w$-contractible ring. Then $B$ is a $w$-local ring.

## Proof

1. Let $A \to B$ be a finite ring homomorphism (in particular integral) where $A$ is a $w$-contractible ring.
2. Set $X := \operatorname{Spec} A$, $Y := \operatorname{Spec} B$, and let $f : Y \to X$ be the induced morphism of affine schemes.
3. Write $X_0 \subseteq X$ and $Y_0 \subseteq Y$ for the subsets of closed points (maximal ideals) of $X$ and $Y$, respectively.
4. We must prove that $B$ is a $w$-local ring (`def-w-local-w-contractible`), namely: (i) $Y_0$ is closed in $Y$, and (ii) every point $y \in Y$ specializes to a unique closed point $y_0 \in Y_0$.
5. First establish property (i): $Y_0$ is closed in $Y$.
6. Because $A$ is $w$-contractible, `def-w-local-w-contractible` guarantees in particular that $A$ is $w$-local.
7. Therefore $X_0 = \operatorname{MaxSpec}(A)$ is a closed subset of $X$, and every $x \in X$ specializes to a unique closed point $x_0 \in X_0$.
8. Apply `lem-finite-map-closed-separated` to the finite ring homomorphism $A \to B$:
9. It shows that $f : Y \to X$ is closed, integral, separated, and has finite fibers.
10. Apply `lem-closed-points-preimage` to the integral ring map $A \to B$: a point $y \in Y$ is closed in $Y$ if and only if $f(y) \in X$ is closed in $X$.
11. Equivalently, $Y_0 = f^{-1}(X_0)$ as subsets of $Y$.
12. Because $f : Y \to X$ is continuous and $X_0$ is closed in $X$ (step 7), the preimage $Y_0 = f^{-1}(X_0)$ is closed in $Y$, proving property (i).
13. Next verify that every point $y \in Y$ admits AT LEAST ONE closed specialization $y_0 \in Y_0$.
14. Indeed, every prime ideal $\mathfrak{q} \subset B$ is contained in at least one maximal ideal $\mathfrak{n} \subset B$ (by Zorn's lemma, as $B$ is unital); in scheme terms, $y \rightsquigarrow y_0$ for some $y_0 \in Y_0$.
15. Alternatively, $\overline{\{y\}} = \operatorname{Spec}(B / \mathfrak{q})$ is nonempty and quasi-compact, so it contains a closed point $y_0 \in Y_0$.
16. It remains to prove uniqueness in property (ii): every point $y \in Y$ specializes to AT MOST ONE closed point $y_0 \in Y_0$.
17. Fix an arbitrary point $y \in Y$, and suppose $y_1, y_2 \in Y_0$ are two closed points of $Y$ such that $y \rightsquigarrow y_1$ and $y \rightsquigarrow y_2$.
18. Because $f : Y \to X$ is continuous, $f$ preserves specialization: $y \rightsquigarrow y_1$ implies $f(y) \rightsquigarrow f(y_1)$, and $y \rightsquigarrow y_2$ implies $f(y) \rightsquigarrow f(y_2)$.
19. By step 11 ($Y_0 = f^{-1}(X_0)$), both $f(y_1)$ and $f(y_2)$ belong to $X_0$.
20. Because $A$ is $w$-local (step 7), the point $f(y) \in X$ specializes to a UNIQUE closed point $x_0 \in X_0$.
21. Therefore $f(y_1) = x_0 = f(y_2)$, meaning both $y_1$ and $y_2$ lie in the same finite fiber $f^{-1}(x_0)$.
22. Now use the fact that $f : Y \to X$ is separated (`lem-finite-map-closed-separated`, step 9) to force $y_1 = y_2$.
23. Represent each specialization $y \rightsquigarrow y_1$ and $y \rightsquigarrow y_2$ in $Y$ via valuation rings dominating the localizations $\mathcal{O}_{Y, y_1}$ and $\mathcal{O}_{Y, y_2}$ with generic point mapping to $y$ (which map into $X$ with specialization $f(y) \rightsquigarrow x_0$).
24. Applying `lem-separated-valuative-uniqueness` to the separated morphism $f : Y \to X$ above the unique specialization $f(y) \rightsquigarrow x_0$ shows that the lift of $f(y) \rightsquigarrow x_0$ starting at $y$ has a unique closed endpoint in $f^{-1}(x_0)$, forcing $y_1 = y_2$!
25. Thus every point $y \in Y$ specializes to a unique closed point $y_0 \in Y_0$, proving property (ii).
26. Notice that combining properties (i) and (ii) shows that $B$ is a $w$-local ring (`def-w-local-w-contractible`).
27. Let us also verify the local-ring consequence along `lem-w-contractible-local-strictly-henselian`: for every maximal ideal $\mathfrak{m} \subset A$, $A_{\mathfrak{m}}$ is strictly henselian.
28. Hence for every $x_0 \in X_0$, the base change $B \otimes_A A_{x_0}$ is a finite $A_{x_0}$-algebra and splits as a finite product $\prod_{y_0 \in f^{-1}(x_0)} B_{y_0}$ of local rings.
29. Each local factor $B_{y_0}$ is finite over the strictly henselian local ring $A_{x_0}$, hence is itself strictly henselian.
30. Moreover, the closed-point specialization map $Y \to Y_0$ sending $y$ to its unique closed specialization $y_0$ is well-defined by step 25.
31. Check the degenerate case $B = 0$: then $Y = \emptyset$ and $Y_0 = \emptyset$, so both (i) and (ii) hold vacuously.
32. Check the identity map $B = A$: $Y = X$ and $B$ is $w$-local by step 6.
33. Combining steps 12 and 25 establishes that $B$ is $w$-local whenever $A \to B$ is finite and $A$ is $w$-contractible.
