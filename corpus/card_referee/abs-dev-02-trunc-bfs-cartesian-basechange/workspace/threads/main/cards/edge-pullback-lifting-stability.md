+++
title = "Base-change stability of distinguished lifting edges along inner fibrations"
kind = "claim"
sources = ["ref-inf#prop-inner-fib"]
+++

## Statement

Let $q : X \to S$ be an inner fibration of simplicial sets, let $f : S' \to S$ be any morphism of simplicial sets, and form the pullback square with projections $p : X' := X \times_S S' \to X$ and $q' : X' \to S'$. Let $e' : \Delta^1 \to X'$ be an edge of $X'$ whose image $e := p \circ e'$ is a $q$-Cartesian edge of $X$. Then $e'$ is a $q'$-Cartesian edge of $X'$.

## Proof

1. First note that $q' : X' \to S'$ is an inner fibration by Proposition 1.1 of `ref-inf#prop-inner-fib`, since inner fibrations are stable under arbitrary base change.
2. By Definition 2.1 of `ref-inf#def-cartesian-edge`, to verify that $e'$ is $q'$-Cartesian it suffices to show that for every integer $n \ge 2$ and every commutative diagram consisting of a horn map $u' : \Lambda^n_n \to X'$ and a simplex $v' : \Delta^n \to S'$ with $q' \circ u' = v'|_{\Lambda^n_n}$ such that the restriction of $u'$ to the final edge $\Delta^{\{n-1,n\}} \subseteq \Lambda^n_n$ coincides with $e'$, there exists a simplex $\sigma' : \Delta^n \to X'$ extending $u'$ and lifting $v'$.
3. Given such a lifting problem $(u', v')$, compose with $p$ and $f$ to obtain $u := p \circ u' : \Lambda^n_n \to X$ and $v := f \circ v' : \Delta^n \to S$. Because $q \circ p = f \circ q'$, we have $q \circ u = q \circ p \circ u' = f \circ q' \circ u' = f \circ v'|_{\Lambda^n_n} = v|_{\Lambda^n_n}$. Moreover, $u|_{\Delta^{\{n-1,n\}}} = p \circ u'|_{\Delta^{\{n-1,n\}}} = p \circ e' = e$.
4. Since $e$ is $q$-Cartesian, Definition 2.1 of `ref-inf#def-cartesian-edge` guarantees a morphism $\sigma : \Delta^n \to X$ satisfying $\sigma|_{\Lambda^n_n} = u$ and $q \circ \sigma = v = f \circ v'$.
5. By the universal property of the pullback $X' = X \times_S S'$, the compatible pair $(\sigma, v')$ induces a unique morphism $\sigma' : \Delta^n \to X'$ satisfying $p \circ \sigma' = \sigma$ and $q' \circ \sigma' = v'$.
6. Restricting to $\Lambda^n_n$ gives $p \circ (\sigma'|_{\Lambda^n_n}) = \sigma|_{\Lambda^n_n} = u = p \circ u'$ and $q' \circ (\sigma'|_{\Lambda^n_n}) = v'|_{\Lambda^n_n} = q' \circ u'$. By uniqueness in the universal property of the pullback $X'$, it follows that $\sigma'|_{\Lambda^n_n} = u'$, completing the desired lift.
