+++
title = "IsoNet"
summary = "A face-guided speech extractor for a 9.4 cm, four-microphone array."
topics = ["Digital Signal Processing","Machine Learning"]
label = "Research"
status = "research"
featured = true
related = ["research/isonet"]
role = "Co-author"
recognition = ["KU Hackfest 2025 winner, team award"]
+++

## Selecting a speaker

A camera provides the face to listen to, while a compact microphone array records everyone in the room. With only 9.4 cm across the array, timing differences between microphones are small. The system needs to combine that weak spatial evidence with information about the selected face.

## From microphone channels to a speech mask

The model takes the complex short-time Fourier transform of all four microphone channels. A separate spatial encoder uses GCC-PHAT to estimate relative delays between channels. The selected face embedding and the spatial representation condition the U-Net at its bottleneck. The network estimates a time-frequency mask, with an auxiliary direction-of-arrival task encouraging its representation to preserve spatial information.

## What the evaluation showed

On the preprint's simulated hard test set, covering input SNR from −1 to 10 dB, IsoNet reached **9.31 dB SI-SDR**, an improvement of **4.85 dB** over the input mixture. The speech intelligibility measure STOI rose from 0.72 to 0.84. The ablation results help explain the design choice: removing spatial or visual inputs reduced performance.

These results come from simulated reverberant mixtures. Performance in recorded rooms is a separate question. [Read the method, ablations and limitations in the v3 preprint](https://arxiv.org/html/2605.14736v3).
