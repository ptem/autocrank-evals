+++
title = "Levelwise colimits are colimits in the functor category"
kind = "claim"
deps = ["functor-colimit-def"]
+++

## Statement

Let $K$ and $B$ be small categories, let $\mathcal{C}$ be a locally small category, and let $(L, \lambda)$ be a cocone under a diagram $F : K \to \operatorname{Fun}(B, \mathcal{C})$.
If $(L, \lambda)$ is a levelwise colimit, then $(L, \lambda)$ is a colimit of $F$ in $\operatorname{Fun}(B, \mathcal{C})$.

## Proof

1. Let $(M, \mu)$ be an arbitrary cocone under $F$ in $\operatorname{Fun}(B, \mathcal{C})$, so $\mu_k : F(k) \to M$ are natural transformations satisfying $\mu_{k'} \circ F(f) = \mu_k$ for every morphism $f : k \to k'$ in $K$.
2. Fix an object $b \in B$. Applying $\operatorname{ev}_b$ gives a cocone $(M(b), (\mu_{k,b})_{k \in K})$ under $\operatorname{ev}_b \circ F$ in $\mathcal{C}$, since $\mu_{k',b} \circ F(f)_b = (\mu_{k'} \circ F(f))_b = \mu_{k,b}$.
3. Because $(L(b), (\lambda_{k,b})_{k \in K})$ is a colimit of $\operatorname{ev}_b \circ F$ in $\mathcal{C}$, there exists a unique morphism $\theta_b : L(b) \to M(b)$ in $\mathcal{C}$ such that $\theta_b \circ \lambda_{k,b} = \mu_{k,b}$ for all $k \in K$.
4. We verify that the family $\theta = (\theta_b)_{b \in B}$ is a natural transformation $L \to M$. Fix any morphism $u : b \to b'$ in $B$.
5. For every object $k \in K$, naturality of $\lambda_k : F(k) \to L$ and $\mu_k : F(k) \to M$ gives $L(u) \circ \lambda_{k,b} = \lambda_{k,b'} \circ F(k)(u)$ and $M(u) \circ \mu_{k,b} = \mu_{k,b'} \circ F(k)(u)$.
6. Therefore $(\theta_{b'} \circ L(u)) \circ \lambda_{k,b} = \theta_{b'} \circ \lambda_{k,b'} \circ F(k)(u) = \mu_{k,b'} \circ F(k)(u) = M(u) \circ \mu_{k,b} = (M(u) \circ \theta_b) \circ \lambda_{k,b}$.
7. Both $\theta_{b'} \circ L(u)$ and $M(u) \circ \theta_b$ are morphisms $L(b) \to M(b')$ in $\mathcal{C}$ satisfying the same factorization identity against the colimit cocone $(L(b), (\lambda_{k,b}))$ under $\operatorname{ev}_b \circ F$.
8. By uniqueness in the universal property of the colimit $L(b)$, we conclude $\theta_{b'} \circ L(u) = M(u) \circ \theta_b$, so $\theta : L \to M$ is a natural transformation.
9. By step 3, $(\theta \circ \lambda_k)_b = \theta_b \circ \lambda_{k,b} = \mu_{k,b}$ for all $b \in B$ and $k \in K$, so $\theta \circ \lambda_k = \mu_k$.
10. If $\theta' : L \to M$ is any natural transformation with $\theta' \circ \lambda_k = \mu_k$ for all $k \in K$, then for every $b \in B$ we have $\theta'_b \circ \lambda_{k,b} = \mu_{k,b}$, forcing $\theta'_b = \theta_b$ by uniqueness at $b$; hence $\theta' = \theta$.
