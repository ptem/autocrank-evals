+++
title = "Characteristic divisibility of degrees of odd-characteristic twisted Frobenius congruence primes"
kind = "claim"

[[checks]]
id = "check-twist-congruence-deg"
kind = "falsification"
path = "checks/check-twist-congruence-deg.py"
+++

## Statement

Let $p$ be an odd prime and $q = p^m$ ($m \ge 1$), and let $\mathbb{F}_q[T]$ be the univariate polynomial ring over the finite field $\mathbb{F}_q$. Define the $\mathbb{F}_q$-linear endomorphism $\Phi_T : \mathbb{F}_q[T] \to \mathbb{F}_q[T]$ by $\Phi_T(f) := T f + f^q$, and extend it to any polynomial $A(T) = \sum_{k=0}^d a_k T^k \in \mathbb{F}_q[T]$ via $\Phi_A(f) := \sum_{k=0}^d a_k \Phi_T^k(f)$ (where $\Phi_T^0(f) = f$ and $\Phi_T^k = \Phi_T \circ \Phi_T^{k-1}$). Note that for every monic irreducible $P \in \mathbb{F}_q[T]$, one always has $\Phi_P(1) \equiv 1 \pmod{P}$. If a monic irreducible polynomial $P \in \mathbb{F}_q[T]$ of degree $d \ge 1$ satisfies the squared congruence $\Phi_P(1) \equiv 1 \pmod{P^2}$, then the characteristic $p$ divides $d$.

## Proof
