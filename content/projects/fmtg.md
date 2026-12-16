+++
title = "FMTG wireless relay network"
summary = "An on-demand relay protocol tested on ESP32 nodes with nRF24L01 radios."
topics = ["Networking","RF Engineering","Embedded Systems"]
label = "Research"
status = "research"
featured = true
related = ["research/wireless-relay"]
role = "Co-author"
technologies = ["ESP32","nRF24L01"]
+++

## Find a path when a message needs one

FMTG lets radios reach a destination beyond direct range through intermediate nodes. A sender broadcasts a discovery packet. Relays forward the discovery, and an acknowledgement travels back through the chain so the intermediate nodes can install forwarding state for the session. The protocol avoids periodic discovery broadcasts while the network is idle.

## Fit the protocol to the radio

The published prototype pairs an ESP32 with nRF24L01 radio modules. The packet format uses **28 bytes**, including an **11-byte header**. The paper describes assigning channels and recording the upstream and downstream nodes in each relay's forwarding table. If a link breaks, nearby nodes can attempt to repair the path without starting a complete discovery again.

## Range and trade-off

The authors report about **15 m** for a direct link and **38 m** across four hops in their test setup. Relaying increases reach when intermediate nodes are positioned to bridge the gaps. An isolated destination still requires an intermediate path, and the reported distances depend on node placement and the radio environment.

[Read the packet fields, relay state machine and range tests in the journal paper](https://www.nepjol.info/index.php/kjse/article/download/93838/71114).
