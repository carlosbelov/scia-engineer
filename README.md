<h1 align="center">Scia Engineer - Structural Analysis and Eurocode Design on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Scia Engineer - structural analysis, BIM workflows, Eurocode checks, drawing generation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Scia Engineer on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📥 Launch the Installer</h2>

<p align="center">
  <a href="https://carlosbelov.github.io/scia-engineer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Scia Engineer

Scia Engineer is a structural analysis and design application for Windows developed by SCIA (part of the Nemetschek Group). It covers finite element modeling, BIM-based model exchange, Eurocode compliance checks, and automated drawing generation for steel, concrete and timber structures.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (1909 or later) | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 6-core 3.5 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 20 GB free disk space | SSD with 40 GB free |
| Model size | Single-user models up to 50,000 nodes | 100,000+ nodes with 32 GB RAM |

## Recipes

### Recipe 1: Import an IFC model from a BIM authoring tool

Bring architectural geometry into Scia Engineer for structural coordination.

1. Open **File > Import > IFC** and select the `.ifc` file exported from Revit or Archicad.
2. Choose the mapping template for structural elements (beams, columns, slabs) in the import dialog.
3. Set **Import as** to native Scia objects rather than reference geometry so elements editable.
4. Confirm with **OK** and check the model in the 3D view for missing or duplicated members.

**Gotcha:** IFC files exported without load-bearing flags may arrive as generic solids, so verify element types before meshing.

### Recipe 2: Run a Eurocode EN 1993 steel member check

Verify a steel member against EN 1993-1-1 within an existing analysis model.

1. Open **Design > Steel Design** and select the member or group to check.
2. Set the **National Annex** and material in the **Design Settings** dialog.
3. Assign buckling lengths under **Buckling and Lateral Torsional Buckling**.
4. Click **Run Check** and review the unity check results in the **Design Report** pane.

**Gotcha:** Buckling lengths default to member length; override them for columns with intermediate bracing or the check will be conservative or wrong.

### Recipe 3: Generate a 2D drawing from the model

Produce an editable section or elevation drawing for documentation.

1. Go to **Drawing > New Drawing** and pick a 2D view (section, elevation or plan).
2. Define the cut plane in the view properties and choose the scale.
3. Use **Dimensions > Auto Dimension** to place member and node dimensions.
4. Export with **File > Export > DXF or DWG** to share with drafting.
​
**Gotcha:** Drawings reference the live model, so re-running the analysis after a change requires regenerating the drawing to update dimensions.

### Recipe 4: Set up a load combination for EN 1990

Create ULS and SLS combinations for a Eurocode project.

1. Open **Loads > Combinations** and choose **Generate Combinations**.
2. Select the **EN 1990** combination rule set and the matching National Annex.
3. Pick load cases into categories (permanent, variable, wind, snow) in the generator dialog.
4. Confirm to generate and review the combination list in the **Combinations** table.

**Gotcha:** Load cases must have categories assigned before generation, otherwise they are treated as permanent and combinations will be invalid.

### Recipe 5: Exchange data with Allplan or Revit via SAF

Round-trip analytical model data between Scia Engineer and a BIM authoring tool.

1. In the other application, export the analytical model as a `.saf` file.
2. Open **File > Import > SAF** in Scia Engineer and load the file.
3. Map element types and cross-sections in the import assistant.
4. Save the project as `.esa` and verify supports and load cases.
​
**Gotcha:** SAF transfers the analytical model only; reinforcement and non-structural geometry will not come across.

### Recipe 6: Produce a calculation report as PDF

Export analysis and design results as a paginated calculation report.

1. Open **Report > Setup Report** and select which tables and result types to include.
2. Arrange sections in the report tree (input, results, unity checks, drawings).
3. Set page format, header and logo in **Report Properties**.
4. Click **Generate Report** and choose PDF as output format.

**Gotcha:** Large models produce very long reports; filter result tables by member group or selection before exporting.

## FAQ
​
### Can Scia Engineer import a Revit model directly without IFC?

Yes, through the SAF (Structural Analysis Format) exchange or the dedicated Revit link add-in. The IFC route also works but transfers less analytical information. Use SAF when you need load cases and supports preserved.

### Does Scia Engineer support multiple National Annexes in one project?

A project uses one National Annex at a time, set in the design settings. To compare Annexes, duplicate the project file, change the annex, and re-run the design checks side by side.

### Can I run Scia Engineer on a machine without a dedicated GPU?

The application launches and models edit fine on integrated graphics, but the 3D view and large mesh displays slow down noticeably. Design checks are CPU-bound, so GPU choice mainly affects visual performance.

### What file extensions does Scia Engineer use for models and exchange?

Native projects are `.esa`, with `.esa` plus a project folder for referenced data. Import handles IFC and SAF, export supports DXF, DWG, IFC and PDF. Older `.scd` files can be converted through the import wizard.

## Notes

Scia Engineer is a trademark of SCIA nv, part of the Nemetschek Group. Windows is a trademark of Microsoft Corporation. Feature names, file formats and dialog paths reflect recent releases and may differ on older versions. Refer to SCIA documentation for version-specific behavior.

<!-- m:11ff378bba -->

