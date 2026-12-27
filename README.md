# KLE Keyboard Plate Importer for SolidCraft

![KLE Keyboard Plate Importer overview](images/workshop-card.png)

Open **Keyboard Layout Editor (KLE)** `.kle` or `.json` files directly in [SolidCraft](https://solidcraft.io/) as ready-to-print or ready-to-cut mechanical keyboard switch plates (`formats@0.2`).

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open **[KLE Keyboard Plate Importer on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/kle-import)** and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-kle-import
   ```

The plugin runs offline in a WebAssembly sandbox and requests no folder access or network permissions.

## Usage (`kle-import.import`)

Open any `.kle` or `.json` layout, either the file KLE downloads as JSON or the text of its **Raw data** tab saved to a file, from **File › Open** (or **File › Import**) and choose **Keyboard Layout Editor (KLE)**:

- **Switch footprint:** `Cherry MX (14 × 14 mm, 19.05 mm pitch)` or `Kailh Choc v1 (13.8 × 13.8 mm, 18 × 17 mm pitch)`
- **Plate:** `Plate thickness` (`1.5 mm` default), `Outer margin`, and `Corner radius`
- **Cutouts:** `Stabilizers (≥ 2U keys)` (`Cherry cutouts (MX datasheet)`, `Costar slots (3.3 × 14 mm)` or `Switch cutout only`) and `Cutout clearance` for 3D-printer tolerances
- **Mounting & Placement:** `M3` / `M2` / `None` corner mounting holes, origin at the plate's center or bottom-left corner

> **Cherry cutouts:** On keys of 3U or longer, the height of the narrow wire channel (4.6 mm) is an estimate from Cherry's drawing, which gives no size for it. The other sizes of the cutout are from the datasheet. The cutouts have not been test-printed yet, so print a small piece first.

## In SolidCraft

![KLE Keyboard Plate Importer in SolidCraft](images/in-app.png)

## Previews

| 4×4 Numpad (`1.5 mm` MX) | Macropad with 2U Stabilizer |
|---|---|
| ![4x4 Numpad plate](images/numpad-4x4.png) | ![Macropad with stabilizer cutouts](images/macropad-stab.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates)** — Generate full macro pads, cases, and switch testers when starting from scratch without a KLE file.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Build split or snap-fit electronics housings for custom keyboard controllers.
- **[KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import)** — Import your keyboard PCB's `.kicad_pcb` outline and mounting holes to check fit against the plate.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Add M2/M3 heat-set insert bosses and check printability before 3D printing.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a layout edge case or missing switch option? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/kle-import) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-kle-import/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

KLE Keyboard Plate Importer is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your keyboard builds, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
