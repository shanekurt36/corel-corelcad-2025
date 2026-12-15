<h1 align="center">Corel Corelcad 2025 - 2D and 3D CAD Drafting for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Corel Corelcad 2025 - DWG compatibility, parametric constraints, 3D solid modeling, CAD drafting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Corel Corelcad 2025 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install Wizard for Windows</h2>
​
<p align="center">
  <a href="https://shanekurt36.github.io/corel-corelcad-2025/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a constraint solver status panel that flags over-constrained sketches before a dimension edit is committed.
* Fixed DWG export dropping linetype scale on layers that use non-metric paper space units.
* Improved viewport regeneration speed for drawings with more than 500 external references by caching block definitions.
* Added sheet set publishing to multi-page PDF with layer-driven bookmark generation.
* Removed the legacy 3Dconnexion driver shim that conflicted with current vendor drivers.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.3.1 | 2025-11-18 | Constraint status panel, DWG linetype fix, XREF cache |
| 2025.3 | 2025-10-07 | Sheet set PDF publish, block palette rework |
| 2025.2.2 | 2025-08-22 | Dimension text overrides, hatch boundary fix |
| 2025.2 | 2025-06-30 | Parametric sketch solver update, grip editing |
| 2025.1 | 2025-04-15 | 3D solid fillet improvements, DWG 2018 defaults |

## Core features

* Opens and saves DWG and DXF, including 2018 through 2024 file versions.
* Parametric constraints for distance, angle, tangent, concentric, and symmetry relations.
* 3D solid modeling with extrude, revolve, loft, sweep, and boolean combine operations.
* Layer management with named layer states, transparency, and per-viewport overrides.
* Associative dimensioning that updates when geometry or constraint values change.
* Block authoring with attribute definitions and dynamic visibility states.
* Sheet layouts with viewports, annotative scaling, and plot style tables.
* Command line and alias customization that imports existing AutoCAD alias definitions.

## Migration from previous versions

Version 2025 moves user settings from the Roaming Profiles folder into the Documents-based user configuration path, so custom tool palettes, aliases, and plot style tables are read from a single location. Drawings saved by 2025 default to the DWG 2018 format; older releases can still open them after installing the current DWG compatibility pack. The legacy 3Dconnexion shim and the old Workspaces file format are no longer read.

Before upgrading on Windows, export your current profile from Tools, Options, Profiles and copy your CUIx and alias files to a backup folder. After installing 2025, run Tools, Options, Migration to import the saved profile, then point the plot style table search path at your backup folder so existing CTB and STB files resolve.

## FAQ
​
### Does Corelcad 2025 keep my existing CUIx customizations?
​
Yes. Customize, Import reads CUIx files from 2023 and 2024 releases directly, including partial menus and custom command aliases.

### Which DWG versions can 2025 save back to?

Saving is supported for DWG 2018, 2013, 2010, and 2007, plus DXF in the same version range. The default is DWG 2018.

### Can I run 2025 alongside an older Corelcad release?

Side-by-side installation works if the older release is 2023 or later. Sharing the same profile path between versions is not supported, so keep separate profiles.

### How are 3D solid edits handled when a constraint conflicts?

The solver blocks the edit and highlights the conflicting constraint in the status panel, with options to relax or delete it before the model rebuilds.

## Notes

Corel and Corelcad are trademarks of Corel Corporation. This page documents release information for Corel Corelcad 2025 on Windows 10 and Windows 11. Product naming and version numbers follow Corel's published release schedule.

<!-- m:93663a4550 -->
