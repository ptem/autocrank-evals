+++
title = "Factorization of the expectation of three pairwise independent variables"
kind = "claim"
+++

## Statement

Let $X, Y, Z$ be real-valued random variables taking finitely many values on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$. Suppose $X, Y, Z$ are pairwise independent: each of the pairs $(X, Y)$, $(Y, Z)$, and $(X, Z)$ is independent. Then $\mathbb{E}[XYZ] = \mathbb{E}[X]\,\mathbb{E}[Y]\,\mathbb{E}[Z]$.

## Proof

1. Let $\mathcal{X}, \mathcal{Y}, \mathcal{Z} \subset \mathbb{R}$ denote the finite sets of values taken with positive probability by $X, Y, Z$, respectively.
2. By definition of expectation for finitely supported random variables, $\mathbb{E}[XYZ] = \sum_{x \in \mathcal{X}} \sum_{y \in \mathcal{Y}} \sum_{z \in \mathcal{Z}} x y z \, \mathbb{P}(X = x, Y = y, Z = z)$.
3. Restrict the outer sum to the set $S := \{(x, y) \in \mathcal{X} \times \mathcal{Y} : \mathbb{P}(X = x, Y = y) > 0\}$, since pairs with $\mathbb{P}(X = x, Y = y) = 0$ contribute zero to the triple sum.
4. For each $(x, y) \in S$ and $z \in \mathcal{Z}$, the definition of conditional probability gives $\mathbb{P}(X = x, Y = y, Z = z) = \mathbb{P}(Z = z \mid X = x, Y = y)\,\mathbb{P}(X = x, Y = y)$.
5. Substituting Step 4 into Step 2 yields $\mathbb{E}[XYZ] = \sum_{(x, y) \in S} x y \, \mathbb{P}(X = x, Y = y) \sum_{z \in \mathcal{Z}} z \, \mathbb{P}(Z = z \mid X = x, Y = y)$.
6. Fix an arbitrary pair $(x, y) \in S$ and value $z \in \mathcal{Z}$.
7. By pairwise independence of $(X, Z)$, we have $\mathbb{P}(Z = z \mid X = x) = \mathbb{P}(Z = z)$.
8. By pairwise independence of $(Y, Z)$, we have $\mathbb{P}(Z = z \mid Y = y) = \mathbb{P}(Z = z)$.
9. Because the event $\{X = x, Y = y\}$ is the intersection of $\{X = x\}$ and $\{Y = y\}$, neither condition individually changes the distribution of $Z$.
10. Consequently, combining Steps 7 and 8 implies $\mathbb{P}(Z = z \mid X = x, Y = y) = \mathbb{P}(Z = z)$ for every $(x, y) \in S$ and $z \in \mathcal{Z}$.
11. Substituting Step 10 into the inner sum of Step 5 gives $\sum_{z \in \mathcal{Z}} z \, \mathbb{P}(Z = z \mid X = x, Y = y) = \sum_{z \in \mathcal{Z}} z \, \mathbb{P}(Z = z) = \mathbb{E}[Z]$.
12. Factoring the constant $\mathbb{E}[Z]$ out of the outer sum gives $\mathbb{E}[XYZ] = \mathbb{E}[Z] \sum_{(x, y) \in S} x y \, \mathbb{P}(X = x, Y = y)$.
13. Extending the sum back over all $(x, y) \in \mathcal{X} \times \mathcal{Y}$ (adding only zero terms) gives $\mathbb{E}[XYZ] = \mathbb{E}[Z] \sum_{x \in \mathcal{X}} \sum_{y \in \mathcal{Y}} x y \, \mathbb{P}(X = x, Y = y)$.
14. By pairwise independence of $(X, Y)$, we have $\mathbb{P}(X = x, Y = y) = \mathbb{P}(X = x)\,\mathbb{P}(Y = y)$ for all $(x, y) \in \mathcal{X} \times \mathcal{Y}$.
15. Substituting Step 14 into Step 13 separates the double sum into $\mathbb{E}[Z] \left(\sum_{x \in \mathcal{X}} x \, \mathbb{P}(X = x)\right)\left(\sum_{y \in \mathcal{Y}} y \, \mathbb{P}(Y = y)\right)$.
16. Recognizing the two factors as $\mathbb{E}[X]$ and $\mathbb{E}[Y]$ gives $\mathbb{E}[XYZ] = \mathbb{E}[X]\,\mathbb{E}[Y]\,\mathbb{E}[Z]$.
17. Thus pairwise independence suffices to factor the triple expectation.
