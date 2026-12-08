# ACIS Exporter

Saves a SolidCraft design's exact solids as an ACIS file: `.sat` text or `.sab` binary. ACIS is the
B-rep format many 3D modellers open and exchange solids in.

This is a plugin for [SolidCraft](https://github.com/tangency-labs/solidcraft) by Tangency Labs, the open-source
parametric CAD app. It is made by [DraftCraft Engineering Ventures {D.E.V.}](https://github.com/DraftCraft-DEV) and is not
part of SolidCraft or made by Tangency Labs. Its partner, the
[ACIS Importer](https://github.com/DraftCraft-DEV/acis-import-plugin), does the other direction; together they
give an ACIS → design → ACIS round trip.

It uses only SolidCraft's public plugin interface (`formats@0.2`), runs in SolidCraft's sandbox with no
network and no file access of its own, and needs SolidCraft 0.54.0 or later. It reads the design only
through read-only commands every SolidCraft has.

## Install

1. Download `acis-exporter.zip` from the [latest release](https://github.com/DraftCraft-DEV/acis-export-plugin/releases/latest).
2. In SolidCraft, open **Preferences › Plugins**, choose **Install plugin…** and pick the `.zip`.
3. The confirmation screen shows what the plugin asks for; **Install** approves it.

## What the exporter writes

File › Export offers two formats: **ACIS text (SAT)** writes a `.sat` file (save format 400), and
**ACIS binary (SAB)** a `.sab` file (save format 700). Either holds one ACIS body per visible solid
of the design, placed where the design shows it, in millimetres, on the design's own exact
surfaces: planes, cylinders, cones, spheres and tori, with their edges.

### How it reads the design

A plugin sees the design only through SolidCraft's read-only commands, and none of them hands
over a solid. Together they say enough to rebuild one exactly:

- `model.faces` gives each face's exact surface (its kind, placement and sizes) and a point on it;
- `model.edges` gives each edge's exact ends and the two faces it joins;
- `inspect.classify_points` gives the outward side of each curved face;
- `inspect.measure` gives each body's exact volume.

Each edge's curve is worked out from the two surfaces it joins: a line, circle or ellipse that
lies on both along its whole length. Each face's edges are put in order in the surface's own
coordinates, which also places seams. The faces are read back as a solid by
[solidcore](https://github.com/tangency-labs/solidcore), SolidCraft's own kernel, and the body is
written only when that solid has the volume and the faces SolidCraft measures for it.

That covers plates, holes, slots, chamfers, countersinks, fillets, pipes and tubes, cones, spheres
and tori. A body with a face on a spline surface (a loft, a sweep, a variable fillet), or an edge
that is none of those curves (where two round faces of different sizes cross), is refused with
the body, face or edge named: the exporter never writes a solid it is not sure of. Mesh bodies
(from STL, OBJ or 3MF) are refused the same way; Convert Mesh makes them solids first. The design
is never changed, and nothing is written unless the whole export succeeds.

## Build and test

Needs Rust with the `wasm32-unknown-unknown` target, [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools)
and the `solidcraft-cli` of a SolidCraft release (v0.54.1 or later).

```sh
cargo test                                          # the translator and the rebuild, natively
scripts/build.sh                                    # the component and target/acis-exporter.zip
solidcraft-cli plugin check acis-exporter
solidcraft-cli plugin test acis-exporter --require-cases   # the test cases on the real SolidCraft host
```

`shared/acis/` is the ACIS translator, ACIS to STEP and STEP to ACIS. The importer and the exporter
carry the same folder, kept in step. It was ported from DraftCraft's ACIS translator and is the same
code SteelCraft uses for its own `.sat` and `.sab` support. It reads ACIS records with
[cadmpeg-asm](https://crates.io/crates/cadmpeg-asm) and builds and checks the solids with
[solidcore](https://github.com/tangency-labs/solidcore), SolidCraft's own kernel.

`tests-data/` holds what SolidCraft 0.54 answers about a few test designs, which the unit tests
answer the exporter with; `scripts/fixtures.py <solidcraft-cli>` makes them again. The test cases in
`acis-exporter/tests` are SolidCraft designs made for them; none comes from another program.

## Releasing

Set `version` in `acis-exporter/plugin.json` and `Cargo.toml`, add its section to `CHANGELOG.md`, then push a tag
`v<version>`. The release workflow checks, tests and publishes `acis-exporter.zip`.

## Credits

Made by DraftCraft Engineering Ventures ({D.E.V.}) for SteelCraft (by D.E.V.) and the SolidCraft community.

SolidCraft is Tangency Labs' project and name; ACIS is Spatial Corp.'s format and name. This plugin uses
them only to say what it is for, and is not made by or affiliated with either.

## Licence

Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.

Licensed under either of

- the Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>), or
- the MIT License ([`LICENSE-MIT`](LICENSE-MIT) or <https://opensource.org/licenses/MIT>),

at your option, the same terms as SolidCraft and every DraftCraft Engineering Ventures project.

The plugin's package links cadmpeg-asm and solidcore, both under the Apache License 2.0; the package as
a whole may be used under the Apache License 2.0.

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in this
work, as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.

`NOTICE` and `ATTRIBUTION.md` list the third-party material and its licences.
