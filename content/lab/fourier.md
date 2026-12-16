+++
title = "Fourier synthesis"
summary = "Compare square and triangle waves built from the same number of odd harmonics."
topics = ["Digital Signal Processing","Mathematics"]
status = "documented"
label = "WASM experiment"
module = "fourier"
+++

## Try it

Run the square wave with 1, 8 and 32 odd harmonics. Watch the first peak next to the central jump and the RMS error over a complete period. Switch to the triangle wave at the same harmonic count and compare the error.

{{lab:fourier}}

## Why the two waves converge differently

Both series use odd harmonics, but their coefficients and signs differ. For the square wave, the coefficient of harmonic $2k+1$ is proportional to $1/(2k+1)$.

$$S_N(x)=\frac{4}{\pi}\sum_{k=0}^{N-1}\frac{\sin((2k+1)x)}{2k+1}$$

The triangle wave is continuous. Its coefficients alternate in sign and decay as $1/(2k+1)^2$, so high-frequency terms contribute much less.

$$T_N(x)=\frac{8}{\pi^2}\sum_{k=0}^{N-1}\frac{(-1)^k\sin((2k+1)x)}{(2k+1)^2}$$

## Read the measurements

The RMS error is the square root of the energy in the omitted harmonics. The kernel computes it from Parseval's identity over one period, independently of the plot's sample spacing.

For the square wave, adding terms compresses the oscillations toward the jump. The first peak approaches about 1.179 even as the RMS error falls. This is the Gibbs phenomenon. The triangle wave has no jump in value and does not exhibit that persistent overshoot.

[Read the accompanying note](/articles/fourier-square-wave/).
