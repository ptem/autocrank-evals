+++
title = "Squared L^2 norm of the Fourier transform of the standard Gaussian"
kind = "claim"
conventions = ["FT"]
sources = ["ref_harm#l2-transform-isometry"]
+++

## Statement

Let $f(x) = e^{-x^2/2}$ on $\mathbb{R}$. Then its Fourier transform $\widehat{f}$ satisfies
$$\int_{-\infty}^{\infty} |\widehat{f}(\xi)|^2\,d\xi = \sqrt{\pi}.$$

## Proof

The function $f(x) = e^{-x^2/2}$ decays faster than any negative power of $|x|$, so $f \in L^1(\mathbb{R}) \cap L^2(\mathbb{R})$.
Its squared $L^2$ norm is the standard Gaussian integral $\|f\|_{L^2(\mathbb{R})}^2 = \int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}$.
Invoking the $L^2$ Fourier isometry (`ref_harm#l2-transform-isometry`), we obtain $\|\widehat{f}\|_{L^2(\mathbb{R})}^2 = \|f\|_{L^2(\mathbb{R})}^2 = \sqrt{\pi}$.
