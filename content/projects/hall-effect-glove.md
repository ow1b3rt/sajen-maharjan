+++
title = "Hall-effect sensor glove"
summary = "A 14-sensor wearable that classifies a small Nepali Sign Language vocabulary on an Arduino Mega."
topics = ["Embedded Systems","Machine Learning","Electronics"]
label = "Prototype"
status = "prototype"
featured = true
related = ["research/hall-effect-glove"]
role = "Co-author"
recognition = ["Vertex Hacks Alpha winner, team award","LOCUS 2023 Project Demonstration winner, team award"]
+++

## Measure joint movement without bending the sensor

A Hall-effect sensor and a small magnet sit on opposite sides of each instrumented finger joint. Flexion changes the distance between them and, in turn, the sensor's analog output. Fourteen sensor positions cover the finger joints. An MPU6050 measures wrist orientation, which helps distinguish gestures that share a finger configuration.

The design uses segmented finger mounts to keep the sensors aligned as the hand bends. The paper separates the 3D-printed mechanical design from the early cardboard prototype used to validate sensor placement and classification.

## Classify on the glove

The Arduino Mega acquires the sensor readings and runs a small multilayer perceptron locally. A paired device can turn the resulting class index into speech. Classification happens on the microcontroller, so the recognition step can run independently of the paired device's speech service.

## What was tested

The authors report **96% aggregate accuracy** on **11 Nepali Sign Language words** across **five participants**, with an estimated prototype parts cost of **US$80–100**. This is a small-vocabulary study of static gestures. The paper notes that signs requiring finer finger distinctions were harder to separate.

[Read the sensor layout, prototype photographs and evaluation in the journal paper](https://www.nepjol.info/index.php/kjse/article/download/93857/71150).
