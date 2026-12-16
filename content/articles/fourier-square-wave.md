+++
title = "Why square waves overshoot"
summary = "Derive the first Gibbs peak, measure what a fixed plotting grid misses, and compare convergence for square and triangle waves."
topics = ["Digital Signal Processing","Mathematics"]
status = "published"
date = "2026-12-16"
label = "Technical article"
difficulty = "Intermediate"
authors = ["Engineering Archive"]
featured = true
related = ["lab/fourier"]
source = "Derivation and measurements from the archive's Fourier kernel"
+++

At 8 odd harmonics, the square-wave approximation peaks at 1.180284 near the rising edge. At 64 harmonics it still reaches 1.179000, but the peak has moved eight times closer to the edge. The workbench’s plotting grid samples a maximum of only 1.167980 in that first lobe. That gap is large enough to mistake a limitation of the plot for a change in the Fourier series.

Three measurements tell different parts of the story: how high the first peak rises, how far it sits from the jump, and how much error remains over the full period.

## Build the approximation

Let $q(x)$ be a $2\pi$-periodic square wave with $q(x)=1$ on $(0,\pi)$ and $q(x)=-1$ on $(-\pi,0)$. Use the midpoint value at the jumps. Odd symmetry eliminates the constant and cosine terms. Integrating on the positive half-period gives the sine coefficients.[^fourier]

$$b_n=\frac{2}{\pi}\int_0^\pi\sin(nx)\,dx=\frac{2(1-\cos(n\pi))}{n\pi}$$

Thus $b_n$ is zero for even $n$ and $4/(n\pi)$ for odd $n$. Keeping $N$ odd harmonics gives

$$S_N(x)=\frac{4}{\pi}\sum_{k=0}^{N-1}\frac{\sin((2k+1)x)}{2k+1}.$$

Here $N$ counts terms. The highest retained frequency index is $2N-1$. For every $N$, the approximation passes exactly through zero at the jump. The overshoot occurs to the right of it.

## Interpret the peak

Differentiation cancels the reciprocal weights. This identity turns each cosine into a difference of two sines, so adjacent terms cancel.

$$2\sin x\cos((2k+1)x)=\sin((2k+2)x)-\sin(2kx).$$

$$S_N'(x)=\frac{4}{\pi}\sum_{k=0}^{N-1}\cos((2k+1)x)=\frac{2}{\pi}\frac{\sin(2Nx)}{\sin x},\qquad 0<x<\pi.$$

On $(0,\pi)$ the denominator is positive. The numerator first changes sign from positive to negative at $x_N=\pi/(2N)$. That locates the first maximum exactly and explains why doubling the term count halves its distance from the edge.

To find the height, substitute $x_N$ into the original sum and write $t_k=(k+1/2)\pi/N$. The sampled sum becomes a midpoint Riemann sum for the sine integral.

$$S_N(x_N)=\frac{2}{\pi}\sum_{k=0}^{N-1}\frac{\sin t_k}{t_k}\frac{\pi}{N}.$$

$$\lim_{N\to\infty}S_N(x_N)=\frac{2}{\pi}\int_0^\pi\frac{\sin t}{t}\,dt\approx 1.17898.$$

The excess above the plateau is about 0.179 amplitude units, or **8.95% of the full jump** from −1 to +1. The movement of $x_N$ matters. Pointwise convergence away from the jump concerns a fixed $x$. Tracking the peak uses a sequence of points that approaches the jump as $N$ increases.[^gibbs]

## Measure error across a whole period

Peak height tells us what happens near one edge. The root-mean-square error weights the entire period. By Parseval’s identity, each omitted sine term contributes half its squared coefficient to the mean-square error.[^parseval]

$$\mathrm{RMS}^2=\frac{1}{2\pi}\int_{-\pi}^{\pi}(q(x)-S_N(x))^2\,dx=\frac{8}{\pi^2}\sum_{k=N}^{\infty}\frac{1}{(2k+1)^2}.$$

The tail behaves like $1/(4N)$, so the square-wave RMS error falls proportionally to $1/\sqrt{N}$. There is no contradiction between a persistent peak and a falling RMS error. The high-error region occupies less of each period as more terms are retained.

A triangle wave is a useful control. It stays continuous, and its slope jumps at the corners. Its odd sine coefficients decay as $1/n^2$, so the squared coefficients decay as $1/n^4$. The resulting RMS tail falls proportionally to $1/N^{3/2}$. Use the waveform selector to compare the two series at the same term count.

{{lab:fourier}}

## Quantify what the plot misses

The workbench draws the series on a fixed angular grid with spacing $\pi/285$. At $N=64$, the first maximum lies just over two sample intervals from the edge. The straight segments between samples can only reach the exact height if a sample lands on the maximum.

For this comparison, the exact-location peak was evaluated at $\pi/(2N)$. The sampled peak is the largest kernel value at the plot’s grid points from zero through $\pi/N$, the first lobe's interval. Both columns use the same square-wave series. The RMS values come from the kernel’s energy calculation and do not depend on the plotting grid.

| Odd terms | Peak location (rad) | Peak at derived location | Peak on plot grid | Square RMS | Triangle RMS |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.570796 | 1.273240 | 1.273220 | 0.435236 | 0.069440 |
| 4 | 0.392699 | 1.184225 | 1.184112 | 0.224504 | 0.010186 |
| 8 | 0.196350 | 1.180284 | 1.180173 | 0.159052 | 0.003642 |
| 16 | 0.098175 | 1.179305 | 1.179195 | 0.112521 | 0.001291 |
| 32 | 0.049087 | 1.179061 | 1.168038 | 0.079574 | 0.000457 |
| 64 | 0.024544 | 1.179000 | 1.167980 | 0.056269 | 0.000162 |

At 64 terms, the sampled first peak is about **0.011 amplitude units lower**. The grid error also depends on alignment with the extremum, so a finer grid does not necessarily give the same improvement at every term count. A numeric extremum readout should evaluate the extremum directly when its location is known. A plot can then focus on giving a useful view of the shape.

## Reproduce the calculation

The table was generated from the Rust-compiled WebAssembly kernel used by the workbench, with floating-point results rounded to six decimal places for display. After building the site, save this listing as measure-fourier.cjs and run it with Node.js from the repository root.

```javascript file=measure-fourier.cjs
const { readFileSync } = require('node:fs');

async function main() {
  const binary = readFileSync('dist/wasm/fourier.wasm');
  const { instance } = await WebAssembly.instantiate(binary);
  const { sample, rms_error } = instance.exports;
  console.log('terms,peak_x,peak,grid_peak,square_rms,triangle_rms');
  for (const n of [1, 4, 8, 16, 32, 64]) {
    const x = Math.PI / (2 * n);
    const amplitude = sample(x, n, 0);
    const grid = Array.from({ length: Math.floor(285 / n) + 1 },
      (_, j) => sample(j * Math.PI / 285, n, 0));
    const values = [x, amplitude, Math.max(...grid), rms_error(n, 0), rms_error(n, 1)];
    console.log([n, ...values.map(value => value.toFixed(6))].join(','));
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
```

## What this model covers

These results describe an ideal periodic signal reconstructed with a sharp cutoff in harmonic content. They do not measure ringing in a particular circuit, codec or filter. A tapered set of Fourier coefficients is a different reconstruction: it changes the trade-off between edge sharpness and ringing. The same measurement approach still applies. Define the edge, measure the local peak separately from the whole-period error, and check that the plot samples densely enough to show what the measurements report.

[^fourier]: [NIST Digital Library of Mathematical Functions, Fourier coefficients and convergence](https://dlmf.nist.gov/1.8).
[^gibbs]: [NIST Digital Library of Mathematical Functions, the Gibbs phenomenon](https://dlmf.nist.gov/6.16.i).
[^parseval]: [NIST Digital Library of Mathematical Functions, Parseval’s formula](https://dlmf.nist.gov/1.8.E5).
