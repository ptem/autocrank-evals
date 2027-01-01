+++
title = "Colimits and levelwise colimits in functor categories"
kind = "definition"
+++

## Statement

Let $K$ and $B$ be small categories and let $\mathcal{C}$ be a locally small category.
Denote by $\operatorname{Fun}(B, \mathcal{C})$ the category of functors $B \to \mathcal{C}$ and natural transformations between them, and for each object $b \in B$ denote by $\operatorname{ev}_b : \operatorname{Fun}(B, \mathcal{C}) \to \mathcal{C}$ the evaluation functor sending $H \mapsto H(b)$ and $\alpha \mapsto \alpha_b$.
Given a diagram $F : K \to \operatorname{Fun}(B, \mathcal{C})$, a cocone $(L, \lambda)$ under $F$ consists of an object $L \in \operatorname{Fun}(B, \mathcal{C})$ and natural transformations $\lambda_k : F(k) \to L$ ($k \in K$) such that $\lambda_{k'} \circ F(f) = \lambda_k$ for every morphism $f : k \to k'$ in $K$.
Such a cocone $(L, \lambda)$ is a colimit in $\operatorname{Fun}(B, \mathcal{C})$ if for every cocone $(M, \mu)$ under $F$ there exists a unique natural transformation $\theta : L \to M$ with $\theta \circ \lambda_k = \mu_k$ for all $k \in K$.
It is a levelwise colimit if for every object $b \in B$, the evaluated cocone $(L(b), (\lambda_{k,b})_{k \in K})$ is a colimit of $\operatorname{ev}_b \circ F : K \to \mathcal{C}$ in $\mathcal{C}$.
