+++
title = "Design and Implementation of a Multi-Purpose Low-Cost Hall-Effect Sensor Glove for Sign Language Recognition"
summary = "Non-contact articulation sensing and on-device gesture classification for a limited Nepali Sign Language vocabulary."
topics = ["Embedded Systems","Machine Learning"]
status = "documented"
authors = ["Dinanath Padhya","Jenish Pant","Krishna Acharya","Sajen Maharjan","Sudip Kumar Thakur"]
date = "2026-05-05"
venue = "KEC Journal of Science and Engineering, 10(1), 96–102"
journal = "KEC Journal of Science and Engineering"
volume = "10"
issue = "1"
first_page = "96"
last_page = "102"
label = "Journal article"
doi = "10.3126/kjse.v10i1.93857"
url = "https://doi.org/10.3126/kjse.v10i1.93857"
pdf = "https://www.nepjol.info/index.php/kjse/article/download/93857/71150"
related = ["projects/hall-effect-glove"]
source = "https://doi.org/10.3126/kjse.v10i1.93857"
+++

## Abstract

The project investigates whether Nepali Sign Language gestures can be recognized with an inexpensive wearable whose sensors withstand repeated finger movement. The glove measures changes in magnetic field as the fingers bend. Its 14 Hall-effect sensor nodes span the distal and proximal interphalangeal joints and the metacarpophalangeal joints. An MPU6050 records wrist orientation, which helps distinguish signs with similar finger positions. An Arduino Mega runs a multilayer perceptron locally and sends the predicted gesture to a paired device.

The authors report **96% aggregate accuracy** on **11 Nepali Sign Language words** with five participants. They also report stable signals across repeated flexion cycles in their tests. The estimated bill of materials was **US\$80–100**, compared with roughly US\$3,100 for the commercial glove cited in the study. The evaluation establishes a proof of concept for a small vocabulary of static gestures. The paper identifies closely related signs that require finer finger movement as a challenge for expanding that vocabulary. [Journal article and original abstract](https://doi.org/10.3126/kjse.v10i1.93857)
