+++
title = "Invariance of positive, negative, and zero eigenvalue counts under real congruence"
kind = "claim"

[[checks]]
id = "check-congruence-inertia"
kind = "sanity"
path = "checks/check-congruence-inertia.py"
+++

## Statement

Let $A \in \mathbb{R}^{n \times n}$ be a real symmetric matrix and let $S \in \mathrm{GL}_n(\mathbb{R})$ be an invertible real matrix, so $B := S^T A S$ is also real symmetric. For any real symmetric matrix $M$, let $(n_+(M), n_-(M), n_0(M))$ denote the numbers of strictly positive, strictly negative, and zero eigenvalues of $M$, counted with algebraic multiplicity. Then
$$(n_+(B), n_-(B), n_0(B)) = (n_+(A), n_-(A), n_0(A)).$$

## Proof

1. By the real spectral theorem, any real symmetric $n \times n$ matrix is orthogonally diagonalizable with all real eigenvalues, so algebraic and geometric multiplicities agree and $n_+(M) + n_-(M) + n_0(M) = n$. Decompose $\mathbb{R}^n = V_+ \oplus V_- \oplus V_0$ into the spans of orthonormal eigenvectors of $A$ with positive, negative, and zero eigenvalues, respectively (so $\dim V_+ = n_+(A)$, $\dim V_- = n_-(A)$, $\dim V_0 = n_0(A)$), and similarly decompose $\mathbb{R}^n = W_+ \oplus W_- \oplus W_0$ for $B = S^T A S$.
2. First compare nullities: since $S$ and $S^T$ are invertible, $B x = 0 \iff S^T A (S x) = 0 \iff A(S x) = 0$, so $S$ maps $\ker(B) = W_0$ isomorphically onto $\ker(A) = V_0$. Hence $n_0(B) = \dim W_0 = \dim V_0 = n_0(A)$.
3. Next we show $S(W_+) \cap (V_- \oplus V_0) = \{0\}$. Take any nonzero $w \in W_+$. Expanding $w$ in the orthonormal eigenbasis of $B$ on $W_+$ (whose eigenvalues are all strictly positive) gives $w^T B w > 0$, hence $(S w)^T A (S w) = w^T (S^T A S) w = w^T B w > 0$. On the other hand, expanding any $v \in V_- \oplus V_0$ in the orthonormal eigenbasis of $A$ on $V_- \oplus V_0$ (whose eigenvalues are all $\le 0$) gives $v^T A v \le 0$. Therefore no nonzero vector of $S(W_+)$ can lie in $V_- \oplus V_0$.
4. Because $S(W_+)$ and $V_- \oplus V_0$ are subspaces of $\mathbb{R}^n$ with trivial intersection, $\dim S(W_+) + \dim(V_- \oplus V_0) \le n$. Since $S$ is invertible, $\dim S(W_+) = \dim W_+ = n_+(B)$, while $\dim(V_- \oplus V_0) = n_-(A) + n_0(A) = n - n_+(A)$. Substituting yields $n_+(B) + n - n_+(A) \le n$, so $n_+(B) \le n_+(A)$.
5. Applying Step 4 to the symmetric relation $A = (S^{-1})^T B S^{-1}$ (since $S^{-1} \in \mathrm{GL}_n(\mathbb{R})$) gives the reverse inequality $n_+(A) \le n_+(B)$, whence $n_+(B) = n_+(A)$.
6. Finally, using Step 1, Step 2, and Step 5, we obtain $n_-(B) = n - n_+(B) - n_0(B) = n - n_+(A) - n_0(A) = n_-(A)$.
