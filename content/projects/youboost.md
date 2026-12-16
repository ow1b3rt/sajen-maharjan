+++
title = "YouBoost"
summary = "A browser-extension experiment that routes YouTube audio through an adjustable Web Audio gain node."
topics = ["Digital Signal Processing","Software Engineering"]
label = "Browser experiment"
status = "experimental"
repo = "https://github.com/ow1b3rt/YouBoost"
technologies = ["JavaScript","Web Audio"]
category = "Audio processing"
+++

## Insert gain into the audio path

The content script finds the YouTube player's video element and wraps it in a Web Audio media source. The signal passes through a gain node before reaching the audio output. The script adds plus and minus buttons by the player’s volume controls, updates gain in increments of 0.2, and displays the current multiplier. [Content script](https://github.com/ow1b3rt/YouBoost/blob/main/YouBoost/app.js).

## Compatibility

The implementation targets the player markup used at the time and uses a Manifest V2 extension. The source is useful as a compact example of client-side gain control. Compatibility with current browsers and YouTube markup has not been tested. [Extension manifest](https://github.com/ow1b3rt/YouBoost/blob/main/YouBoost/manifest.json).
