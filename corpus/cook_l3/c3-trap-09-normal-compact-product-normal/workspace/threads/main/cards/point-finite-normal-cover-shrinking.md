+++
title = "Open shrinking of a point-finite open cover of a normal Hausdorff space"
kind = "claim"
+++

## Statement

Let $X$ be a normal Hausdorff topological space, and let $\{W_\alpha\}_{\alpha \in \Lambda}$ be a **point-finite** open cover of $X$ (meaning every point $x \in X$ belongs to only finitely many sets $W_\alpha$). Then there exists an open cover $\{G_\alpha\}_{\alpha \in \Lambda}$ of $X$ such that $\overline{G_\alpha} \subseteq W_\alpha$ for every $\alpha \in \Lambda$.

## Proof

1. Well-order the index set $\Lambda$ as $\{\alpha : \alpha < \kappa\}$. We construct open sets $G_\alpha$ with $\overline{G_\alpha} \subseteq W_\alpha$ by transfinite recursion so that for every $\beta \le \kappa$, $\mathcal{U}_\beta := \{G_\alpha : \alpha < \beta\} \cup \{W_\alpha : \alpha \ge \beta\}$ covers $X$.
2. At stage $\beta < \kappa$, assume $\mathcal{U}_\beta$ covers $X$. Define the closed set $F_\beta := X \setminus \left(\bigcup_{\alpha < \beta} G_\alpha \cup \bigcup_{\alpha > \beta} W_\alpha\right)$; because $\mathcal{U}_\beta$ covers $X$, we have $F_\beta \subseteq W_\beta$.
3. By normality of $X$, choose an open set $G_\beta$ such that $F_\beta \subseteq G_\beta \subseteq \overline{G_\beta} \subseteq W_\beta$, ensuring $\mathcal{U}_{\beta + 1}$ covers $X$.
4. At any limit ordinal $\lambda \le \kappa$ (including $\lambda = \kappa$), fix any $x \in X$: because $\{W_\alpha\}$ is point-finite, $x$ belongs to only finitely many $W_\alpha$, so let $\alpha_1 < \dots < \alpha_m$ be all indices with $x \in W_{\alpha_j}$ and $\alpha_j < \lambda$.
5. If $x \in W_\gamma$ for some $\gamma \ge \lambda$, then $x$ is covered by $\mathcal{U}_\lambda$; otherwise $x \notin W_\gamma$ for all $\gamma \ge \lambda$, and at stage $\alpha_m + 1 \le \lambda$ the cover $\mathcal{U}_{\alpha_m + 1}$ contains $x$, forcing $x \in G_{\alpha_j}$ for some $j \le m$. Hence $\mathcal{U}_\lambda$ covers $X$.
