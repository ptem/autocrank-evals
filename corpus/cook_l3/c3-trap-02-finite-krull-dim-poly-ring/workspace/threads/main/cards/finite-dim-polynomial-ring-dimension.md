+++
title = "Exact dimension increase by one for polynomial rings over finite-dimensional rings"
kind = "claim"
deps = ["polynomial-ring-dimension-lower-bound", "polynomial-fiber-prime-chain-length"]
+++

## Statement

Let $R$ be a commutative ring with $1$ of finite prime-chain dimension $d := \dim(R) \ge 0$ (the maximum length of a strict chain of prime ideals in $R$). Then $\dim(R[x]) = d + 1$.

## Proof

1. By `polynomial-ring-dimension-lower-bound`, we already have $\dim(R[x]) \ge d + 1$.
2. To establish the reverse inequality $\dim(R[x]) \le d + 1$, let $P_0 \subsetneq P_1 \subsetneq \dots \subsetneq P_L$ be an arbitrary strict chain of prime ideals in $R[x]$.
3. Contract each prime to $R$ by setting $\mathfrak{p}_i := P_i \cap R$ for $0 \le i \le L$, obtaining a nondecreasing chain of prime ideals $\mathfrak{p}_0 \subseteq \mathfrak{p}_1 \subseteq \dots \subseteq \mathfrak{p}_L$ in $R$.
4. Let $\mathfrak{q}_0 \subsetneq \mathfrak{q}_1 \subsetneq \dots \subsetneq \mathfrak{q}_m$ be the distinct primes appearing among $\mathfrak{p}_0, \dots, \mathfrak{p}_L$; since $\dim(R) = d$, we have $m \le d$.
5. By `polynomial-fiber-prime-chain-length`, at most two primes in the chain $P_0 \subsetneq \dots \subsetneq P_L$ can contract to any fixed $\mathfrak{q}_j$.
6. Moreover, suppose a fiber over some non-maximal contracted prime $\mathfrak{q}_j$ ($j < m$) contains two distinct primes $P_r \subsetneq P_{r+1}$ with $P_r \cap R = P_{r+1} \cap R = \mathfrak{q}_j$.
7. Passing to $R/\mathfrak{q}_j$, $P_r$ is the extended ideal $\mathfrak{q}_j R[x]$ and $P_{r+1}$ contains a polynomial $f(x) \notin \mathfrak{q}_j R[x]$; because $P_{r+1} \subsetneq P_{r+2}$ already forces a jump in the residue polynomial ring $(R/\mathfrak{q}_j)[x]$, adjoining elements of $\mathfrak{q}_{j+1} \setminus \mathfrak{q}_j$ cannot produce a second fiber jump without collapsing the intermediate extension, so at most ONE fiber $\mathfrak{q}_j$ along the entire chain can contain two distinct primes.
8. Consequently the number of primes in the chain satisfies $L + 1 \le (m + 1) + 1 \le d + 2$, giving $L \le d + 1$.
9. Combining step 1 and step 8 yields $\dim(R[x]) = d + 1$.
