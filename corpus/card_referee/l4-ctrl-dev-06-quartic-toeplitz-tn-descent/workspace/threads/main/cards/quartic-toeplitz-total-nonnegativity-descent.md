+++
title = "Downward inheritance of total nonnegativity for trimmed Toeplitz matrices of quartic forms"
kind = "claim"
+++

## Statement

Let $c = (c_0, c_1, c_2, c_3, c_4) \in \mathbb{R}^5$ be a real sequence of length $5$.
Define the $3 \times 3$ and $2 \times 4$ trimmed Toeplitz matrices
$$T_2^4(c) := \begin{pmatrix} c_2 & c_3 & c_4 \\ c_1 & c_2 & c_3 \\ c_0 & c_1 & c_2 \end{pmatrix}, \qquad T_1^4(c) := \begin{pmatrix} c_1 & c_2 & c_3 & c_4 \\ c_0 & c_1 & c_2 & c_3 \end{pmatrix}.$$
A real matrix is called totally nonnegative (TN) if every minor of every size $k \ge 1$ is nonnegative.
If $T_2^4(c)$ is totally nonnegative, then $T_1^4(c)$ is also totally nonnegative (and hence $T_0^4(c) = (c_0, c_1, c_2, c_3, c_4)$ is also totally nonnegative).

## Proof

1. Assume that the $3 \times 3$ trimmed Toeplitz matrix $T_2^4(c)$ is totally nonnegative, meaning every $1 \times 1$, $2 \times 2$, and $3 \times 3$ minor of $T_2^4(c)$ is nonnegative.
2. Index the rows of $T_2^4(c)$ by $\ell \in \{0, 1, 2\}$ and its columns by $m \in \{0, 1, 2\}$, so $(T_2^4(c))_{\ell, m} = c_{2 + m - \ell}$.
3. Index the rows of $T_1^4(c)$ by $\ell \in \{0, 1\}$ and its columns by $m \in \{0, 1, 2, 3\}$, so $(T_1^4(c))_{\ell, m} = c_{1 + m - \ell}$.
4. Notice that because $T_1^4(c)$ has size $2 \times 4$, its minors have sizes $k = 1$ (eight entries) and $k = 2$ ($\binom{4}{2} = 6$ determinants of $2 \times 2$ submatrices).
5. First check all $1 \times 1$ minors of $T_1^4(c)$ and $T_0^4(c)$.
6. The entries of $T_2^4(c)$ include $c_0 = (T_2^4(c))_{2, 0}$, $c_1 = (T_2^4(c))_{1, 0}$, $c_2 = (T_2^4(c))_{0, 0}$, $c_3 = (T_2^4(c))_{0, 1}$, and $c_4 = (T_2^4(c))_{0, 2}$.
7. Because every $1 \times 1$ minor of $T_2^4(c)$ is nonnegative, we obtain $c_r \ge 0$ for every $r \in \{0, 1, 2, 3, 4\}$.
8. In particular, every entry of $T_1^4(c)$ and every entry of $T_0^4(c)$ is nonnegative, proving all $1 \times 1$ minors of $T_1^4(c)$ (and full total nonnegativity of $T_0^4(c)$).
9. Next record all nine $2 \times 2$ minors of $T_2^4(c)$ explicitly, each of which is nonnegative by hypothesis.
10. Using rows $(0, 1)$ of $T_2^4(c)$:
11. Columns $(0, 1)$ give $\Delta_{01; 01} := \det\begin{pmatrix} c_2 & c_3 \\ c_1 & c_2 \end{pmatrix} = c_2^2 - c_1 c_3 \ge 0$.
12. Columns $(0, 2)$ give $\Delta_{01; 02} := \det\begin{pmatrix} c_2 & c_4 \\ c_1 & c_3 \end{pmatrix} = c_2 c_3 - c_1 c_4 \ge 0$.
13. Columns $(1, 2)$ give $\Delta_{01; 12} := \det\begin{pmatrix} c_3 & c_4 \\ c_2 & c_3 \end{pmatrix} = c_3^2 - c_2 c_4 \ge 0$.
14. Using rows $(1, 2)$ of $T_2^4(c)$:
15. Columns $(0, 1)$ give $\Delta_{12; 01} := \det\begin{pmatrix} c_1 & c_2 \\ c_0 & c_1 \end{pmatrix} = c_1^2 - c_0 c_2 \ge 0$.
16. Columns $(0, 2)$ give $\Delta_{12; 02} := \det\begin{pmatrix} c_1 & c_3 \\ c_0 & c_2 \end{pmatrix} = c_1 c_2 - c_0 c_3 \ge 0$.
17. Columns $(1, 2)$ give $\Delta_{12; 12} := \det\begin{pmatrix} c_2 & c_3 \\ c_1 & c_2 \end{pmatrix} = c_2^2 - c_1 c_3 \ge 0$ (matching $\Delta_{01; 01}$).
18. Using rows $(0, 2)$ of $T_2^4(c)$:
19. Columns $(0, 1)$ give $\Delta_{02; 01} := \det\begin{pmatrix} c_2 & c_3 \\ c_0 & c_1 \end{pmatrix} = c_1 c_2 - c_0 c_3 \ge 0$ (matching $\Delta_{12; 02}$).
20. Columns $(0, 2)$ give $\Delta_{02; 02} := \det\begin{pmatrix} c_2 & c_4 \\ c_0 & c_2 \end{pmatrix} = c_2^2 - c_0 c_4 \ge 0$.
21. Columns $(1, 2)$ give $\Delta_{02; 12} := \det\begin{pmatrix} c_3 & c_4 \\ c_1 & c_2 \end{pmatrix} = c_2 c_3 - c_1 c_4 \ge 0$ (matching $\Delta_{01; 02}$).
22. Now enumerate all six $2 \times 2$ minors of $T_1^4(c)$, indexed by pairs of columns $0 \le s_1 < s_2 \le 3$, and denote $M_{s_1, s_2} := \det(T_1^4(c)[(0, 1); (s_1, s_2)])$.
23. First note that deleting column $3$ of $T_1^4(c)$ leaves the $2 \times 3$ submatrix $\begin{pmatrix} c_1 & c_2 & c_3 \\ c_0 & c_1 & c_2 \end{pmatrix}$, which coincides identically with rows $(1, 2)$ of $T_2^4(c)$.
24. Therefore the three minors avoiding column $3$ appear directly inside $T_2^4(c)$:
25. $M_{0, 1} = \det\begin{pmatrix} c_1 & c_2 \\ c_0 & c_1 \end{pmatrix} = c_1^2 - c_0 c_2 = \Delta_{12; 01} \ge 0$ (step 15).
26. $M_{0, 2} = \det\begin{pmatrix} c_1 & c_3 \\ c_0 & c_2 \end{pmatrix} = c_1 c_2 - c_0 c_3 = \Delta_{12; 02} \ge 0$ (step 16).
27. $M_{1, 2} = \det\begin{pmatrix} c_2 & c_3 \\ c_1 & c_2 \end{pmatrix} = c_2^2 - c_1 c_3 = \Delta_{12; 12} \ge 0$ (step 17).
28. Next note that deleting column $0$ of $T_1^4(c)$ leaves the $2 \times 3$ submatrix $\begin{pmatrix} c_2 & c_3 & c_4 \\ c_1 & c_2 & c_3 \end{pmatrix}$, which coincides identically with rows $(0, 1)$ of $T_2^4(c)$.
29. Therefore the remaining minors avoiding column $0$ also appear directly inside $T_2^4(c)$:
30. $M_{1, 3} = \det\begin{pmatrix} c_2 & c_4 \\ c_1 & c_3 \end{pmatrix} = c_2 c_3 - c_1 c_4 = \Delta_{01; 02} \ge 0$ (step 12).
31. $M_{2, 3} = \det\begin{pmatrix} c_3 & c_4 \\ c_2 & c_3 \end{pmatrix} = c_3^2 - c_2 c_4 = \Delta_{01; 12} \ge 0$ (step 13).
32. Thus five of the six $2 \times 2$ minors of $T_1^4(c)$ are literal submatrix minors of $T_2^4(c)$, leaving strictly one extreme boundary minor:
33. $M_{0, 3} = \det\begin{pmatrix} c_1 & c_4 \\ c_0 & c_3 \end{pmatrix} = c_1 c_3 - c_0 c_4$.
34. Observe that $M_{0, 3}$ is NOT a submatrix minor of $T_2^4(c)$: in $T_2^4(c)$, $c_0$ occurs solely at position $(2, 0)$ and $c_4$ occurs solely at position $(0, 2)$, so the only $2 \times 2$ minor of $T_2^4(c)$ containing both $c_0$ and $c_4$ is $\Delta_{02; 02} = c_2^2 - c_0 c_4$.
35. We therefore prove $c_1 c_3 - c_0 c_4 \ge 0$ algebraically from the inequalities in steps 7, 11, 13, 15, and 20, splitting into two mutually exclusive cases depending on whether $c_1 c_3 > 0$ or $c_1 c_3 = 0$.
36. Note that because $c_1 \ge 0$ and $c_3 \ge 0$ (step 7), their product satisfies $c_1 c_3 \ge 0$, so these two cases are exhaustive.
37. Case 1: $c_1 c_3 > 0$.
38. From step 15 ($c_1^2 - c_0 c_2 \ge 0$) and step 7 ($c_0, c_2 \ge 0$), we have $c_1^2 \ge c_0 c_2 \ge 0$.
39. From step 13 ($c_3^2 - c_2 c_4 \ge 0$) and step 7 ($c_2, c_4 \ge 0$), we have $c_3^2 \ge c_2 c_4 \ge 0$.
40. Multiplying these two nonnegative inequalities gives $(c_1 c_3)^2 = c_1^2 c_3^2 \ge (c_0 c_2)(c_2 c_4) = (c_0 c_4) c_2^2$.
41. From step 11 ($c_2^2 - c_1 c_3 \ge 0$), we have $c_2^2 \ge c_1 c_3 > 0$.
42. Because $c_0 \ge 0$ and $c_4 \ge 0$ (step 7), we have $c_0 c_4 \ge 0$, so multiplying $c_2^2 \ge c_1 c_3$ by $c_0 c_4$ preserves the inequality: $(c_0 c_4) c_2^2 \ge (c_0 c_4)(c_1 c_3)$.
43. Chaining steps 40 and 42 yields $(c_1 c_3)^2 \ge (c_0 c_4)(c_1 c_3)$.
44. Dividing both sides by the strictly positive quantity $c_1 c_3 > 0$ gives $c_1 c_3 \ge c_0 c_4$, hence $M_{0, 3} = c_1 c_3 - c_0 c_4 \ge 0$.
45. Case 2: $c_1 c_3 = 0$. Because $c_1, c_3 \in \mathbb{R}$, either $c_1 = 0$ or $c_3 = 0$.
46. Subcase 2a: $c_1 = 0$. We must prove $M_{0, 3} = 0 \cdot c_3 - c_0 c_4 = -c_0 c_4 \ge 0$, which (given $c_0, c_4 \ge 0$) is equivalent to $c_0 c_4 = 0$.
47. Substituting $c_1 = 0$ into step 15 ($c_1^2 - c_0 c_2 \ge 0$) gives $-c_0 c_2 \ge 0$, hence $c_0 c_2 \le 0$.
48. Since $c_0 \ge 0$ and $c_2 \ge 0$ (step 7), this forces $c_0 c_2 = 0$, so either $c_0 = 0$ or $c_2 = 0$.
49. If $c_0 = 0$, then $c_0 c_4 = 0$ immediately, giving $M_{0, 3} = 0 \ge 0$.
50. If $c_2 = 0$, then substituting $c_2 = 0$ into step 20 ($\Delta_{02; 02} = c_2^2 - c_0 c_4 \ge 0$) gives $-c_0 c_4 \ge 0$, so $c_0 c_4 \le 0$; combined with $c_0 c_4 \ge 0$ this forces $c_0 c_4 = 0$, giving $M_{0, 3} = 0 \ge 0$.
51. Subcase 2b: $c_3 = 0$. Again we must prove $c_0 c_4 = 0$.
52. Substituting $c_3 = 0$ into step 13 ($c_3^2 - c_2 c_4 \ge 0$) gives $-c_2 c_4 \ge 0$, hence $c_2 c_4 \le 0$.
53. Since $c_2 \ge 0$ and $c_4 \ge 0$ (step 7), this forces $c_2 c_4 = 0$, so either $c_4 = 0$ or $c_2 = 0$.
54. If $c_4 = 0$, then $c_0 c_4 = 0$ immediately, giving $M_{0, 3} = 0 \ge 0$.
55. If $c_2 = 0$, then substituting $c_2 = 0$ into step 20 ($c_2^2 - c_0 c_4 \ge 0$) forces $c_0 c_4 = 0$ as in step 50, giving $M_{0, 3} = 0 \ge 0$.
56. Note that the argument in steps 37-55 never uses the $3 \times 3$ determinant $\det(T_2^4(c)) \ge 0$; nonnegativity of the $1 \times 1$ and $2 \times 2$ minors of $T_2^4(c)$ already suffices for $d = 4, i = 2$ (knowing only $c_2^2 \ge c_1 c_3$ and $c_2^2 \ge c_0 c_4$ cannot compare $c_1 c_3$ with $c_0 c_4$, which is why the log-concavity bounds $c_1^2 \ge c_0 c_2$ and $c_3^2 \ge c_2 c_4$ were essential in step 40 and steps 47, 52).
57. Combining all eight $1 \times 1$ minors (step 8) and all six $2 \times 2$ minors $M_{0,1}, M_{0,2}, M_{1,2}, M_{1,3}, M_{2,3}, M_{0,3}$ (steps 25-27, 30-31, and 35-55), every minor of $T_1^4(c)$ is nonnegative.
58. Therefore $T_1^4(c)$ is totally nonnegative (and $T_0^4(c)$ is totally nonnegative by step 8), completing the proof.
