# Changelog

## 0.1.0

### New
- First release of the ACIS Exporter for SolidCraft 0.54.0 and later.
- Writes the open design's exact solids as an ACIS file: `.sat` text (save format 400) or `.sab` binary (save format 700).
- One ACIS body per solid, in millimetres, on the same planes, cylinders, cones, spheres and tori as the design.
- Rebuilds each solid from SolidCraft's read-only commands and checks it against the design's volume before writing.
- A body with a spline face, an edge it cannot rebuild exactly, or a mesh is refused with the reason.
