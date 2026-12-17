+++
title = "IsoNet: Face-Guided Speech Extraction for Compact Microphone Arrays"
summary = "A camera-guided, four-microphone approach to isolating a selected talker in compact devices."
topics = ["Digital Signal Processing","Machine Learning"]
status = "documented"
authors = ["Dinanath Padhya","Sajen Maharjan","Binita Adhikari","Ishwor Raj Pokharel"]
date = "2026-05-14"
venue = "arXiv"
label = "Preprint"
doi = "10.48550/arXiv.2605.14736"
url = "https://arxiv.org/abs/2605.14736"
pdf = "https://arxiv.org/pdf/2605.14736v3"
related = ["projects/isonet"]
source = "https://arxiv.org/abs/2605.14736"
updated = "2026-10-29"
revisions = ["2026-05-14 · v1","2026-05-15 · v2","2026-10-29 · v3"]
+++

## Abstract

Closely spaced microphones provide limited spatial resolution for separating nearby talkers. IsoNet lets a listener select a face in the camera view and extracts that person’s voice from a four-microphone array with a 9.4 cm aperture. The U-Net estimates a speech mask from complex multichannel spectra. Its bottleneck combines a face embedding with GCC-PHAT delay features, and an auxiliary task trains the network to estimate the target’s direction. Training uses simulated reverberant VoxCeleb mixtures and varies the signal-to-noise ratio (SNR) through a curriculum.

On the hard test set, spanning −1 to 10 dB input SNR, the full model achieved **9.31 dB SI-SDR**, a **4.85 dB** improvement over the input mixture. PESQ rose from 1.40 to 2.13 and STOI from 0.72 to 0.84. At −1 to 1 dB SNR the SI-SDR improvement reached 5.71 dB. On the same hard test set, IsoNet surpassed delay-and-sum and MVDR beamformers given the true target direction by 9.7 and 10.9 dB SI-SDR, respectively.

Ablation experiments showed complementary gains from the visual and spatial inputs. The 4.91-million-parameter variant using audio and spatial cues scored within 0.16 dB of the full model and processed four-second clips at about 26 times real time on an RTX 3050 GPU. The quality results come from simulated mixtures. [Official abstract and revision history](https://arxiv.org/abs/2605.14736v3)
