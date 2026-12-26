+++
title = "Bijectivity of the middle map in a five-stage exact module cascade"
kind = "claim"
+++

## Statement

Let $R$ be a ring with unity, and consider two five-stage sequences of left $R$-modules $A_1 \xrightarrow{f_1} A_2 \xrightarrow{f_2} A_3 \xrightarrow{f_3} A_4 \xrightarrow{f_4} A_5$ and $B_1 \xrightarrow{g_1} B_2 \xrightarrow{g_2} B_3 \xrightarrow{g_3} B_4 \xrightarrow{g_4} B_5$ satisfying $\ker(f_{i+1}) = \operatorname{im}(f_i)$ and $\ker(g_{i+1}) = \operatorname{im}(g_i)$ for $i = 1, 2, 3$.
Let $\alpha_k : A_k \to B_k$ ($k = 1, \dots, 5$) be $R$-module homomorphisms with $g_k \circ \alpha_k = \alpha_{k+1} \circ f_k$ for $k = 1, 2, 3, 4$.
If $\alpha_1$ is surjective, $\alpha_2$ and $\alpha_4$ are bijective, and $\alpha_5$ is injective, then $\alpha_3$ is bijective.

## Proof

Injectivity of $\alpha_3$: let $a_3 \in A_3$ satisfy $\alpha_3(a_3) = 0$. Then $\alpha_4(f_3(a_3)) = g_3(\alpha_3(a_3)) = 0$.
Since $\alpha_4$ is injective, $f_3(a_3) = 0$. From $\ker(f_3) = \operatorname{im}(f_2)$, choose $a_2 \in A_2$ with $f_2(a_2) = a_3$.
Then $g_2(\alpha_2(a_2)) = \alpha_3(f_2(a_2)) = \alpha_3(a_3) = 0$, so from $\ker(g_2) = \operatorname{im}(g_1)$ there exists $b_1 \in B_1$ with $g_1(b_1) = \alpha_2(a_2)$.
Because $\alpha_1$ is surjective, choose $a_1 \in A_1$ with $\alpha_1(a_1) = b_1$. Then $\alpha_2(f_1(a_1)) = g_1(\alpha_1(a_1)) = g_1(b_1) = \alpha_2(a_2)$.
Since $\alpha_2$ is injective, $f_1(a_1) = a_2$, whence $a_3 = f_2(a_2) = f_2(f_1(a_1)) = 0$ because $\operatorname{im}(f_1) = \ker(f_2)$.
Surjectivity of $\alpha_3$: let $b_3 \in B_3$. Since $\alpha_4$ is surjective, pick $a_4 \in A_4$ with $\alpha_4(a_4) = g_3(b_3)$.
Then $\alpha_5(f_4(a_4)) = g_4(\alpha_4(a_4)) = g_4(g_3(b_3)) = 0$ because $\operatorname{im}(g_3) = \ker(g_4)$; injectivity of $\alpha_5$ gives $f_4(a_4) = 0$.
From $\ker(f_4) = \operatorname{im}(f_3)$, pick $a_3 \in A_3$ with $f_3(a_3) = a_4$, and set $b_3' = b_3 - \alpha_3(a_3)$.
We have $g_3(b_3') = g_3(b_3) - g_3(\alpha_3(a_3)) = \alpha_4(a_4) - \alpha_4(f_3(a_3)) = 0$, so $b_3' = g_2(b_2)$ for some $b_2 \in B_2$.
Since $\alpha_2$ is surjective, pick $a_2 \in A_2$ with $\alpha_2(a_2) = b_2$; then $\alpha_3(a_3 + f_2(a_2)) = \alpha_3(a_3) + g_2(\alpha_2(a_2)) = \alpha_3(a_3) + b_3' = b_3$. Thus $\alpha_3$ is bijective.
