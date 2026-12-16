+++
title = "Wireframe projection"
summary = "Rotate a cube and compare how perspective and orthographic cameras treat depth."
topics = ["Computer Graphics","Mathematics"]
status = "documented"
label = "WASM experiment"
module = "wireframe"
+++

## Try it

Tilt the cube, then move the camera farther away. In **Perspective**, nearby vertices affect the shape more because they divide by a smaller depth. Switch to **Orthographic** and move the camera again. The camera depth numbers change while the cube's projected coordinates stay fixed.

{{lab:wireframe}}

## From a point to a pixel

The kernel applies yaw about the vertical axis followed by pitch about the horizontal axis. It then translates each rotated vertex along the camera axis, producing a positive depth $z$. Matrix multiplication depends on order, so swapping the two rotations would generally give a different cube orientation.

Perspective uses a depth-dependent scale. For focal scale $f$, the camera-plane coordinates are

$$x_s=\frac{f x}{z},\qquad y_s=\frac{f y}{z}$$

The orthographic version uses a fixed scale. The workbench uses the same scale that perspective assigns to depth 4.5. The browser then centers the coordinates in the plot and flips the vertical axis for screen coordinates.

## Read the measurements

The depth range covers all eight vertices in camera space. The marker identifies vertex 1, and its plotted coordinates provide a way to compare projections numerically. The visualization draws all twelve edges so that the geometry remains visible through the cube.
