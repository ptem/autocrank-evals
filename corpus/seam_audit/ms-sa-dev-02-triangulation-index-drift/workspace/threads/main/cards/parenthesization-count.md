+++
title = "Counting Full Binary Parenthesizations"
kind = "claim"
deps = ["main/polygon-triangulations"]
+++

## Statement
For every integer $n \ge 2$, the number of full parenthesizations of a nonassociative product $x_1 x_2 \cdots x_n$ of $n$ factors equals $C_n$.

## Proof
Given a full parenthesization of $x_1 x_2 \cdots x_n$, construct its dual planar polygon by labeling $n$ consecutive sides along the top by the individual factors $x_1, \dots, x_n$ and the single bottom base edge by the final product $x_1 \cdots x_n$. Each binary multiplication $(A)(B)$ corresponds to gluing two adjacent edges labeled $A$ and $B$ into a triangle whose third edge carries the product label $AB$. This yields a bijection between full parenthesizations of $n$ factors and triangulations of a labeled convex $(n + 2)$-gon. Applying Proposition~\ref{proposition:polygon-triangulations} with $m = n$ gives $C_n$ full parenthesizations.
