<h1 align="center">Solidworks Sustainability 2026 - Lifecycle Assessment Add-In for Windows 10/11</h1>

<p align="center"><i>A Dassault Systèmes add-in for SOLIDWORKS that measures the environmental footprint of a product design. Design engineers and sustainability leads use it to compare materials and estimate carbon, energy, and water impact before a part is manufactured.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Solidworks Sustainability 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://litian86.github.io/solidworks-sustainability-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Solidworks Sustainability 2026

Solidworks Sustainability 2026 is a lifecycle assessment add-in from Dassault Systèmes that plugs directly into the SOLIDWORKS design environment on Windows. Unlike standalone carbon accounting spreadsheets, it reads the actual geometry, material assignment, and manufacturing process already defined in a part or assembly, so the environmental numbers follow the model rather than a manual estimate. That tight coupling to the CAD tree is what separates it from generic LCA software that expects you to re-enter bill-of-materials data by hand.

The add-in was built for the routine moments in product development when material and process choices are still open: an engineer weighing aluminum against glass-filled nylon, a team preparing an environmental compliance export for a customer, or a project lead checking whether a design change moved the carbon number. It works on native SOLIDWORKS part and assembly files, reads material libraries and process definitions from the installed SOLIDWORKS data, and produces reports that sit alongside the rest of the design documentation on the same workstation. Because it runs inside SOLIDWORKS rather than beside it, it coexists with PDM vaults, simulation studies, and drawing packages without a separate export step.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909 or later) | Windows 11 64-bit, current release |
| CPU | Quad-core x64, 2.5 GHz | Eight-core x64, 3.0 GHz or faster |
| RAM | 16 GB | 32 GB or more for large assemblies |
| GPU or network | DirectX 11 capable GPU with 4 GB VRAM | Certified workstation GPU with 8 GB VRAM |
| Storage | 10 GB free for add-in and report cache | SSD with 25 GB free for report history and exports |
| SOLIDWORKS version | SOLIDWORKS 2024 SP3 | SOLIDWORKS 2026, matching service pack |

## What It Does

* Calculates the carbon footprint of a part or assembly from its assigned material, mass, and manufacturing process.
* Estimates energy consumption and water use across the lifecycle stages defined for the selected process.
* Compares two or more material choices side by side and shows the delta in each impact category on a dashboard.
* Exports environmental compliance reports to PDF and spreadsheet formats for customer or regulatory submission.
* Reads material and process data from the installed SOLIDWORKS libraries and updates results when the model changes.
* Flags design changes that increase impact by a chosen threshold and lists them in a report summary.
* Stores assessment history against the model file so earlier results can be revisited after a revision.

## Why It's Useful

If you have ever been asked by a customer or an internal sustainability team for the carbon footprint of a part, you know the hard part is not the arithmetic. It is finding the mass, confirming which material grade is actually assigned, and matching it to a process definition. Doing that in a spreadsheet means a copy of the data that goes stale the moment a designer changes the wall thickness. Having the number come out of the same model the shop will build removes that drift.

Material selection is where most of the environmental impact of a design gets locked in, and it happens in meetings where people are comparing cost and strength, not carbon. Being able to switch a material in the task pane and watch the footprint and water numbers move in the same view turns that into a design decision rather than a report written afterward. It also means a proposal to change material can be backed by a number the customer will accept.

The compliance export matters for teams selling into markets that ask for environmental documentation with the drawing package. Producing that from the design tool avoids a second pass through a consultant or a separate LCA package, and it keeps the report versioned with the model it describes.

## Getting Started

1. Run the Solidworks Sustainability 2026 installer and let it register the add-in with your existing SOLIDWORKS installation, then restart SOLIDWORKS.
2. Open SOLIDWORKS and confirm the Sustainability tab appears on the CommandManager; if it does not, go to Tools > Add-Ins and tick the Sustainability checkbox.
3. Open a part or assembly you want to assess and click the Sustainability tab, then choose Assess to launch the task pane.
4. In the task pane, confirm the material, mass, and manufacturing process are read correctly from the model, and set the region or energy mix that matches where the product will be made.
5. Click Calculate to generate the first footprint result, then use the Compare view to test one alternative material against the current one.
6. Choose Export Report and save the PDF alongside the drawing package to confirm the full path from model to report works end to end.

## Common Tasks

**Compare two materials for the same part.** Open the part, click the Sustainability tab, and choose Compare. Pick the current material as the baseline and add a candidate from the material library; the dashboard updates the carbon, energy, and water deltas as each is added.

**Export a compliance report for a customer.** With the assessment open, click Export Report and select PDF as the format. Choose the lifecycle stages to include and save the file into the project folder so it versions with the drawing.

**Check whether a design revision raised the footprint.** Open the new revision and run Assess; the task pane shows the previous result stored against the file. Compare the two figures in the history panel to see which impact categories moved.

**Set a regional energy mix before calculating.** In the task pane open the Process settings and choose the grid region that matches the manufacturing location. Recalculate so the energy and carbon figures reflect the actual supply mix.

## FAQ

### Does the add-in change my SOLIDWORKS model files when I run an assessment?

No. It reads material, mass, and process data from the model and stores assessment results in a sidecar record, leaving the part and assembly geometry untouched.

### Can I run an assessment on an assembly that pulls parts from a PDM vault?

Yes, provided the vault is checked out or the referenced parts are available locally. The add-in reads the resolved assembly tree, so unresolved components will be reported as missing rather than estimated.

### Where does the material and process data come from?

It reads from the SOLIDWORKS material libraries and process definitions installed with your SOLIDWORKS version. If your organization maintains a custom material library, the add-in will use those entries once they are loaded in SOLIDWORKS.

### What happens to stored assessment history if I upgrade SOLIDWORKS?

History records are kept per model file and are read by the matching add-in version. Upgrading SOLIDWORKS and the add-in together preserves history; a mismatched service pack may require re-running the assessment.

## Notes

Solidworks and SOLIDWORKS are trademarks of Dassault Systèmes. Solidworks Sustainability 2026 is a Dassault Systèmes product; this page describes it for Windows users and is not an official Dassault Systèmes publication. Feature availability depends on your SOLIDWORKS license and service pack.