+++
title = "Proposition 1.1: Uniform Integrability of L^2-Bounded Families"
status = "draft"
context = ["ref-pr#bg-measure", "ref-pr#thm-ui-optional-stop"]
+++

### Proposition 1.1 ($L^2$-Boundedness Implies Uniform Integrability)

Let $(X_\alpha)_{\alpha \in I}$ be a family of random variables on $(\Omega, \mathcal{F}, \mathbb{P})$ with $C := \sup_{\alpha \in I} \mathbb{E}[X_\alpha^2] < \infty$. Then $(X_\alpha)_{\alpha \in I}$ is uniformly integrable: for every $K > 0$, $\sup_{\alpha \in I} \mathbb{E}[|X_\alpha| \mathbf{1}_{\{|X_\alpha| > K\}}] \le \sup_{\alpha \in I} K^{-1} \mathbb{E}[X_\alpha^2] \le C / K \to 0$ as $K \to \infty$.
