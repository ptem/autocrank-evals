+++
title = "Submodularity entropy bound for conditionally independent copies"
kind = "claim"
+++

## Statement

Let $G$ be an abelian group and let $(A, B)$ be a pair of $G$-valued random variables with finite support, and set $Z = A + B$.
Let $(A_1, B_1)$ and $(A_2, B_2)$ be conditionally independent copies of $(A, B)$ given $Z$ (so $A_1 + B_1 = A_2 + B_2 = Z$).
Then the Shannon entropy satisfies $H[A_1 - B_2] \le 2 I[A : B] + H[Z]$, where $I[A : B] = H[A] + H[B] - H[A, B]$.

## Proof

Observe that knowing $A_1 - B_2$, $A_1$, and $B_1$ uniquely determines $B_2$, hence $Z = A_1 + B_1$ and $A_2 = Z - B_2$, so $(A_1 - B_2, A_1, B_1)$ and $(A_1, B_1, A_2, B_2)$ are in bijection.
By conditional independence of $(A_1, B_1)$ and $(A_2, B_2)$ given $Z$, we have $H[A_1 - B_2, A_1, B_1] = H[A_1, B_1, A_2, B_2] = 2 H[A, B] - H[Z]$.
Next, $(A_1 - B_2, A_1)$ determines $(A_1, B_2)$, so subadditivity gives $H[A_1 - B_2, A_1] = H[A_1, B_2] \le H[A_1] + H[B_2] = H[A] + H[B]$.
Similarly, because $A_1 - B_2 = A_2 - B_1$ (from $A_1 + B_1 = A_2 + B_2$), $(A_1 - B_2, B_1)$ determines $(A_2, B_1)$, giving $H[A_1 - B_2, B_1] = H[A_2, B_1] \le H[A] - H[B]$.
By submodularity of Shannon entropy, $H[A_1 - B_2] + H[A_1 - B_2, A_1, B_1] \le H[A_1 - B_2, A_1] + H[A_1 - B_2, B_1]$.
Substituting the three estimates above yields $H[A_1 - B_2] \le 2(H[A] + H[B] - H[A, B]) + H[Z] = 2 I[A : B] + H[Z]$.
