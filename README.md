<h1 align="center">Gaea 2 Indie - Procedural Terrain Generation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Gaea 2 Indie - procedural terrain, erosion simulation, snow and scatter layers, heightfield export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gaea 2 Indie on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Open the Setup Guide</h2>

<p align="center">
  <a href="https://hasanweb03.github.io/gaea-2-indie/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Scatter node that reads slope, altitude and curvature masks and writes instanced meshes alongside the heightfield.
* Fixed snow accumulation producing flat white bands above 60 degrees slope when Snowfall was blended with Thermal erosion.
* Improved bake times for 4K erosion builds by roughly 18 percent through a rewritten flow-map pass in the Erosion node.
* Removed the legacy .tor export target; use .tmd or 16-bit .r16 for terrain data going forward.
* Bumped the bundled OpenVDB library to 12.0.1 and the MSVC redistributable dependency to 14.42.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-03-11 | Scatter node rewrite, faster 4K erosion, snow mask fixes |
| 2026.2 | 2026-01-27 | Multi-layer erosion stack, curvature mask, node graph undo history |
| 2026.1 | 2025-11-18 | New project format .gaea2, tile export, GPU thermal solver |
| 2025.4.2 | 2025-09-30 | Fixed heightfield seams in 8K previews, CLI batch fixes |
| 2025.4.1 | 2025-08-14 | Snowfall node rework, Scatter density maps, OBJ export speedup |

## Core features

* Builds terrain from a node graph that combines noise, ridged multifractal and displacement primitives.
* Simulates hydraulic, thermal and wind erosion with adjustable sediment, bedrock and rain profiles.
* Generates snow and ice masks driven by altitude, slope, aspect and simulated snowfall accumulation.
* Scatters rocks, vegetation and debris through density masks with per-instance scale, rotation and variation.
* Exports heightfields as 8-bit and 16-bit PNG, R16, EXR, TMD and FBX meshes with LOD levels.
* Supports 4K and 8K terrain builds with tiled export for large world chunks.
* Provides a CLI for batch rebuilding graphs and exporting tiles without opening the desktop window.
* Keeps per-node undo history and snapshots so erosion and scatter settings can be compared side by side.
​
## Migration from previous versions

The 2026 release line moves project files from the older .tor format to .gaea2, and the old extension opens in read-only mode without saving. Node output settings are now stored per project rather than in the global settings folder, so custom node presets made in 2025.x must be re-imported through Toolset > Import Preset. The legacy .tor export target has been removed, and the Snowfall node's old "Bands" mode no longer exists as a separate option. Erosion node graphs saved before 2026.1 keep their parameters, but the thermal solver output will differ slightly on the first rebuild.

Before upgrading, open Gaea 2 2025.4 and run File > Export > Export Settings Backup to write a .gaea-backup file outside the Program Files directory. Install 2026.3 over the existing folder, then launch it and choose Toolset > Import Settings Backup to bring across hotkeys, node favorites and the recent-file list. Back up any 2025.x project folders first, since opening them in 2026.3 will rewrite them to .gaea2 on save.

## FAQ

### Do .terrain files from Gaea 1 still open in Gaea 2 Indie?

No. Gaea 1 .terrain files are not readable in Gaea 2, and there is no converter. Export the heightfield from Gaea 1 as 16-bit R16 and import it into Gaea 2 Indie as a Height node.
​
### Can Gaea 2 Indie batch-build terrains without the desktop UI?

Yes. The bundled `gaea-cli.exe` rebuilds a .gaea2 graph and exports tiles or meshes from a script. It uses the same erosion and scatter engines as the desktop build.

### What is the difference between the Indie and Professional node sets?

Indie includes the full erosion, snow, scatter and export node set. It caps terrain builds at 8K and omits the simulation and world-machine nodes found in Professional.

### Where are node presets and hotkeys stored on Windows?

Under `%APPDATA%\Gaea\2.0\`, split into `presets`, `hotkeys` and `settings` subfolders. The Toolset > Import Settings Backup option reads and writes a single .gaea-backup archive from that folder.

## Notes

Gaea is a product of QuadSpinner. Windows, Visual Studio and OpenVDB are trademarks of their respective owners. Node names, file extensions and CLI tool names referenced here belong to their respective products.

<!-- m:045d9b97e8 -->

