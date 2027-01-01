+++
title = "Uniform absolute continuity for setwise convergent sequences of finite signed measures"
kind = "claim"
sources = ["ref-an#measure-metric"]
+++

## Statement

Let $(X, \Sigma, \mu)$ be a finite positive measure space, and let $(\nu_n)_{n \ge 1}$ be a sequence of finite signed measures on $(X, \Sigma)$ such that $\nu_n \ll \mu$ for every $n \ge 1$ and the finite limit $\lim_{n \to \infty} \nu_n(E) \in \mathbb{R}$ exists for every $E \in \Sigma$. Then $(\nu_n)_{n \ge 1}$ is uniformly absolutely continuous with respect to $\mu$: for every $\varepsilon > 0$, there exists $\delta > 0$ such that for every $A \in \Sigma$ with $\mu(A) < \delta$, $\sup_{n \ge 1} |\nu_n(A)| \le \varepsilon$.

## Proof

1. Work in the complete metric space $(\Sigma_\mu, d_\mu)$ of $\mu$-equivalence classes of sets in $\Sigma$ equipped with $d_\mu([A], [B]) = \mu(A \triangle B)$ (Lemma 1.0 of `ref-an#measure-metric`). Because each $\nu_n \ll \mu$, Lemma 1.0 shows that $[E] \mapsto \nu_n(E)$ is well-defined and continuous on $(\Sigma_\mu, d_\mu)$.
2. Fix $\varepsilon > 0$. For each integer $m \ge 1$, define
   $$F_m := \left\{[E] \in \Sigma_\mu : |\nu_j(E) - \nu_k(E)| \le \frac{\varepsilon}{3} \text{ for all } j, k \ge m\right\}.$$
   Each set $\{[E] \in \Sigma_\mu : |\nu_j(E) - \nu_k(E)| \le \varepsilon / 3\}$ is closed in $\Sigma_\mu$ by continuity of $\nu_j - \nu_k$, so $F_m$ is an intersection of closed sets and hence closed.
3. For every $E \in \Sigma$, the real sequence $(\nu_n(E))_{n \ge 1}$ converges and is therefore Cauchy, so $[E] \in F_m$ for some $m \ge 1$. Thus $\Sigma_\mu = \bigcup_{m=1}^\infty F_m$.
4. By Lemma 2.2 of `ref-an#measure-metric` (complete metric density lemma), some $F_N$ contains a nonempty open ball $B([E_0], r) = \{[E] \in \Sigma_\mu : \mu(E \triangle E_0) < r\}$ for some $E_0 \in \Sigma$ and $r > 0$.
5. Take any $A \in \Sigma$ with $\mu(A) < r$, and set $E_1 := E_0 \cup A$ and $E_2 := E_0 \setminus A$. Then $E_1 \triangle E_0 = A \setminus E_0 \subseteq A$ and $E_2 \triangle E_0 = A \cap E_0 \subseteq A$, so $d_\mu([E_1], [E_0]) \le \mu(A) < r$ and $d_\mu([E_2], [E_0]) \le \mu(A) < r$. Hence both $[E_1]$ and $[E_2]$ lie in $B([E_0], r) \subseteq F_N$.
6. Observe that $E_2 \subseteq E_1$ and $E_1 \setminus E_2 = (E_0 \cup A) \setminus (E_0 \setminus A) = A$, so by additivity of signed measures $\nu_n(A) = \nu_n(E_1) - \nu_n(E_2)$ for every $n \ge 1$. Therefore, for every $n \ge N$,
   $$|\nu_n(A) - \nu_N(A)| = |(\nu_n(E_1) - \nu_N(E_1)) - (\nu_n(E_2) - \nu_N(E_2))| \le \frac{\varepsilon}{3} + \frac{\varepsilon}{3} = \frac{2\varepsilon}{3}.$$
7. Because the finitely many measures $\nu_1, \dots, \nu_N$ each satisfy $\nu_k \ll \mu$ (hence are continuous at $[\emptyset]$ in $(\Sigma_\mu, d_\mu)$ by Lemma 1.0), there exists $\delta \in (0, r)$ such that $\mu(A) < \delta$ implies $|\nu_k(A)| \le \varepsilon / 3$ for all $1 \le k \le N$.
8. Consequently, whenever $A \in \Sigma$ has $\mu(A) < \delta$: for $1 \le n \le N$ we have $|\nu_n(A)| \le \varepsilon / 3 \le \varepsilon$, and for $n > N$ Step 6 gives $|\nu_n(A)| \le |\nu_n(A) - \nu_N(A)| + |\nu_N(A)| \le 2\varepsilon / 3 + \varepsilon / 3 = \varepsilon$.
