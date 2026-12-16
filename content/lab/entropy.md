+++
title = "Information entropy"
summary = "Compare UTF-8 byte distributions and estimate their ideal memoryless coding cost."
topics = ["Compression","Mathematics"]
status = "documented"
label = "WASM experiment"
module = "entropy"
+++

## Try it

Compare **Grouped A and B** with **Alternating A and B**. Both contain the same counts of A and B, so they have the same byte entropy. Run the same samples in the [compression lab](/lab/compression/) to see how byte order changes what a run-length encoder can exploit.

{{lab:entropy}}

## What counts as a symbol

This experiment counts bytes in UTF-8. A letter can occupy several bytes, and one visible character can be made of multiple code points. The Nepali preset makes the distinction visible in the byte distribution.

If byte value $i$ occurs with measured proportion $p_i$, the estimated Shannon entropy is

$$H=-\sum_i p_i\log_2 p_i$$

## Read the measurements

An input with one repeated byte has zero empirical entropy. An even mixture of two distinct bytes has one bit per byte. The ideal size uses $N H / 8$ for $N$ input bytes and describes a coder that models byte frequencies independently. Headers, the cost of describing the model and the order of the bytes can all affect actual compressed size.
