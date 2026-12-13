<h1 align="center">Revvity Chemdraw - Chemical Structure Drawing and Property Prediction for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0891b2?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Revvity Chemdraw - chemical structure editor, property prediction, molecular modeling, NMR simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Revvity Chemdraw on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://fasttreeowl95.github.io/revvity-chemdraw/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Revvity Chemdraw

Revvity ChemDraw is a Windows desktop application from Revvity for drawing chemical structures, predicting molecular properties, and preparing compounds for synthesis. Computational chemists use it to sketch reactions, estimate spectra, and check physicochemical values before committing to lab work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB |
| GPU or network | DirectX 11 capable GPU | Dedicated GPU, 4 GB VRAM |
| Storage | 4 GB free space | 10 GB SSD free space |
| Structure format support | CDXML, MOL, SDF | CDXML, MOL, SDF, SMILES, InChI |

## Recipes

### Recipe 1: Draw a structure and save it as CDXML

Sketch a molecule and keep it in the editable native format.

1. Choose File > New and pick the document size.
2. Select the Solid Bond tool and click-drag to lay out the carbon skeleton.
3. Use the Text tool to type heteroatom labels on the vertices.
4. Choose File > Save As, set the type to CDXML, and name the file.

**Gotcha:** Saving as CDXML preserves atom labels and drawing objects, but plain MOL export drops custom annotations.

### Recipe 2: Predict a physicochemical property set

Get estimated values such as logP, molecular weight, and pKa before synthesis.

1. Draw or open the target structure.
2. Choose View > Show Chemical Properties Window.
3. Select the property group you want from the dropdown.
4. Read the predicted values and copy them into your notes.

**Gotcha:** Predictions assume a neutral, standard-state molecule, so salts and charged species need cleanup first.

### Recipe 3: Simulate a proton NMR spectrum

Generate a predicted 1H NMR trace to compare against expected lab data.

1. Select the full structure with the Lasso tool.
2. Open Structure > Predict NMR Spectrum.
3. Pick the nucleus and solvent from the dialog.
4. Review the spectrum window and adjust peak labels as needed.

**Gotcha:** Prediction speed scales with atom count, so large flexible molecules can take noticeably longer.

### Recipe 4: Build a reaction scheme with arrows and conditions text

Lay out a multi-step synthesis as a clean figure.

1. Draw reactants and products on the same canvas.
2. Select the Reaction Arrow tool and drag between them.
3. Use the Text tool to add reagents and conditions above the arrow.
4. Group the whole scheme and align elements with the Align toolbar.

**Gotcha:** Arrows snap to atom centers, so disable snapping in preferences when placing arrows in free space.
​
### Recipe 5: Check structure valences before submission
​
Catch bad valences and overlapping bonds before exporting.

1. Choose Structure > Check Structure.
2. Review the flagged atoms in the results panel.
3. Correct valences with the Text tool or by editing bond orders.
4. Re-run the check until no warnings remain.

**Gotcha:** Aromatic rings drawn with alternating double bonds sometimes flag as odd valences until you apply the Aromatic bond type.

### Recipe 6: Export a structure for a report or database

Produce a clean image or machine-readable file for downstream use.

1. Select the structure and choose File > Export.
2. Choose PNG for reports or SDF for a compound database.
3. Set resolution or record options in the export dialog.
4. Save and open the file to confirm atoms and labels survived.

**Gotcha:** Very high PNG resolutions can clip atom labels if the bounding box is set too tight, so preview before saving.

## FAQ

### How do I move a CDXML file between ChemDraw and another drawing tool?
​
Save as CDXML for round-trip editing. Most other editors read MOL or SDF better, so export a copy in that format for interchange.

### Why does my predicted spectrum differ from the experimental one?

Predictions use a fixed model and standard conditions. Solvent, temperature, and conformational effects in the real sample shift peaks, so treat output as a reference not a match.

### Can I reuse a drawn template across many documents?

Yes. Save the structure to a templates folder and insert it from the Templates panel. Templates keep bond lengths and label styles consistent.

### What happens to custom annotations when I export to SDF?

SDF stores atoms and bonds only. Free text, arrows, and other drawing objects are dropped, so keep a CDXML copy of annotated schemes.
​
## Notes

Revvity ChemDraw is a trademark of Revvity, Inc. Windows is a trademark of Microsoft Corporation. Feature names, menu paths, and file formats referenced here follow the vendor documentation and may change between releases.

<!-- m:611e4a9f77 -->

