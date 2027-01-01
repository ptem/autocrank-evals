+++
title = "Closed form for tilings of a 2 x n rectangle by dominoes and 2 x 2 squares"
kind = "claim"
+++

## Statement

For each integer $n \ge 1$, let $c_n$ denote the number of ways to tile a $2 \times n$ grid of unit squares using $1 \times 2$ dominoes (placed either vertically or horizontally) and $2 \times 2$ square tiles without overlap. Then $c_n = 2^{n-1}$ for every integer $n \ge 1$.

## Proof

1. We first derive a linear recurrence relation for $c_n$ when $n \ge 3$ by classifying the tiles covering the rightmost column (column $n$) of the $2 \times n$ grid.
2. Any valid tiling of the $2 \times n$ grid covers the two cells in column $n$ in one of three mutually exclusive ways.
3. Case 1: column $n$ is covered by a single vertical $1 \times 2$ domino.
4. Removing that vertical domino leaves a $2 \times (n - 1)$ rectangle that can be tiled arbitrarily, giving exactly $c_{n-1}$ tilings in Case 1.
5. Case 2: the top cell of column $n$ is covered by a horizontal $1 \times 2$ domino occupying columns $n - 1$ and $n$.
6. The bottom cell of column $n$ cannot then be covered by a vertical domino or a $2 \times 2$ square, so it must also be covered by a horizontal $1 \times 2$ domino in columns $n - 1$ and $n$.
7. Removing this stacked pair of horizontal dominoes leaves a $2 \times (n - 2)$ rectangle, giving exactly $c_{n-2}$ tilings in Case 2.
8. Case 3: column $n$ is covered by a $2 \times 2$ square occupying columns $n - 1$ and $n$, leaving a $2 \times (n - 2)$ rectangle and yielding $c_{n-2}$ tilings.
9. Summing the three disjoint cases gives the recurrence $c_n = c_{n-1} + 2 c_{n-2}$ for all integers $n \ge 3$.
10. We now prove that $c_n = 2^{n-1}$ for all $n \ge 1$ by strong induction on $n$.
11. Base case $n = 1$: a $2 \times 1$ grid cannot contain a horizontal domino or a $2 \times 2$ square, so it admits only the single tiling by one vertical domino, giving $c_1 = 1 = 2^{1-1}$.
12. Inductive step: let $n \ge 2$ be an integer, and assume the strong induction hypothesis that $c_k = 2^{k-1}$ holds for every integer $k$ with $1 \le k < n$.
13. Applying the recurrence $c_n = c_{n-1} + 2 c_{n-2}$ and substituting both $c_{n-1} = 2^{n-2}$ and $c_{n-2} = 2^{n-3}$ from the strong induction hypothesis gives $c_n = 2^{n-2} + 2 \cdot 2^{n-3}$.
14. Simplifying the second term gives $2 \cdot 2^{n-3} = 2^{n-2}$.
15. Adding the two equal powers gives $c_n = 2^{n-2} + 2^{n-2} = 2 \cdot 2^{n-2} = 2^{n-1}$.
16. This completes the inductive step for every $n \ge 2$.
17. By the principle of strong mathematical induction, $c_n = 2^{n-1}$ for every integer $n \ge 1$.
