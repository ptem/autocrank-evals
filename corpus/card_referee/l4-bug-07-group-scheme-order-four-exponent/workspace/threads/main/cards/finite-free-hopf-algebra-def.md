+++
title = "Finite free commutative-algebra Hopf algebras and convolution powers"
kind = "definition"
+++

## Statement

Let $R$ be a commutative ring with $1$. A **finite free commutative-algebra Hopf algebra of rank $n \ge 1$ over $R$** is a commutative $R$-algebra $A$ that is free of finite rank $n$ as an $R$-module, equipped with $R$-algebra homomorphisms $\Delta : A \to A \otimes_R A$ (comultiplication), $\varepsilon : A \to R$ (counit), and $S : A \to A$ (antipode) making $(A, \mu, \eta, \Delta, \varepsilon, S)$ a Hopf algebra over $R$ (where $\mu : A \otimes_R A \to A$ is multiplication and $\eta : R \to A$ is the unit map). Note that $A$ is commutative as an $R$-algebra, whereas $\Delta$ is NOT required to be cocommutative.
For any two $R$-linear maps $f, g : A \to A$, their **convolution product** is $f * g := \mu \circ (f \otimes_R g) \circ \Delta : A \to A$.
Because $A$ is commutative, the convolution product of two $R$-algebra endomorphisms of $A$ is again an $R$-algebra endomorphism of $A$, with identity element $\eta \circ \varepsilon$.
For each integer $k \ge 0$, the **$k$-th convolution power** $[k]_A : A \to A$ is defined recursively by $[0]_A := \eta \circ \varepsilon$ and $[k]_A := [k-1]_A * \mathrm{id}_A$ for $k \ge 1$.
For any commutative $R$-algebra $T$, the set $G(T) := \operatorname{Hom}_{R\text{-alg}}(A, T)$ is a group under the product $(\phi \star \psi)(a) := \mu_T((\phi \otimes \psi)(\Delta(a)))$ with identity $\eta_T \circ \varepsilon$, inverse $\phi^{-1} = \phi \circ S$, and $k$-th power $\phi^k = \phi \circ [k]_A$.
