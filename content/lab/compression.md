+++
title = "Run-length compression"
summary = "Compare count-byte pairs with a mixed literal-and-repeat format on the same input."
topics = ["Compression","Algorithms"]
status = "documented"
label = "WASM experiment"
module = "compression"
+++

## Try it

Run **Grouped A and B**, then choose **Alternating A and B**. The inputs have the same byte frequencies. Look at the output sizes and open **Inspect encoded bytes** to see how the formats represent each arrangement.

{{lab:compression}}

## How the formats work

**Run pairs** store two bytes for each run: a count from 1 to 255 and the repeated byte. A run longer than 255 bytes continues in a new pair. Alternating data puts every byte in its own run, so the encoded stream is twice the input size.

**Mixed blocks** use a one-byte header. A header from 0 to 127 is followed by that many literal bytes plus one. A header from 128 to 255 is followed by a single repeated byte, with a run length from 3 to 130. By putting short runs into literal blocks, the format avoids writing a separate count for every alternating byte.

## Read the measurements

Both formats operate on UTF-8 bytes. The table shows the size of the bare streams and the fraction of the original size. The kernel verifies each decoded stream byte for byte. Timing covers the encoder and integrity check in one browser call. Small measurements can round to zero at the browser's timer resolution.
