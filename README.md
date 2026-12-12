<h1 align="center">Quadspinner Gaea: Procedural Terrain and Erosion Toolkit on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Quadspinner Gaea - procedural terrain, erosion simulation, mask-based texturing, heightfield export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Quadspinner Gaea on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://dedi-wei1995.github.io/quadspinner-gaea/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Quadspinner Gaea

Quadspinner Gaea is a Windows desktop application from Quadspinner for building terrains procedurally. It combines node-based terrain construction, erosion simulation, and mask-driven texturing, then exports heightfields and color maps for rendering or game engines.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or faster |
| RAM | 8 GB | 32 GB |
| GPU | OpenGL 4.3 capable, 2 GB VRAM | Discrete GPU, 8 GB VRAM |
| Storage | 2 GB free for install | SSD with 20 GB free for build caches |
| Build resolution | 1024 x 1024 output | 4096 x 4096 or higher with tiled builds |

## Recipes

### Recipe 1: Build a base terrain from a mountain primitive

Start a new scene and shape a first landform before adding detail.

1. Choose File > New, then set the Build resolution in the New Terrain dialog.
2. Add a Mountain node from the Primitives group and connect it to the output.
3. Drag the Height and Scale sliders to set peak amplitude and footprint.
4. Insert a Warp node between Mountain and output to break up radial symmetry.

**Gotcha:** Very high Height values clip against the terrain bounds, so lower Scale before raising Height past the default range.

### Recipe 2: Apply hydraulic erosion without blowing out detail

Run erosion that carves channels while keeping original shapes readable.

1. Insert an Erosion node after your terrain chain and set the Erosion type to Hydraulic.
2. Lower the Duration slider to around 0.3 for a first pass, then build upward.
3. Enable the Deposits output and route it to a separate Combine node.
4. Blend the eroded result back over the base using a Mask from the Flow output.

**Gotcha:** Stacking multiple hydraulic passes at full strength flattens ridges, so keep each pass short and chain two or three instead of one long run.

### Recipe 3: Mask a texture layer by slope and altitude

Restrict a material to cliff faces and upper elevations only.

1. Add a Slope node and a Height node, then feed both into a Combine node set to Multiply.
2. Connect the Combine output to the Mask input of a Texture or Color node.
3. Assign your rock or snow texture in the Colorize node and confirm placement in the 3D view.
4. Adjust the Slope range so steep faces read clearly and gentle ground stays masked out.

**Gotcha:** Slope masks use the surface normal, so a warp applied after the mask source shifts the masked area and needs re-checking.

### Recipe 4: Export a heightfield for Unity or Unreal

Produce a clean 16-bit heightmap ready for import into a game engine.

1. Open the Build tab and confirm the resolution matches your target terrain size.
2. Right-click the output node and choose Save > Heightfield.
3. Pick RAW or PNG, set bit depth to 16, and confirm the vertical range mapping.
4. Import into the engine and set the matching terrain scale so world units line up.

**Gotcha:** 8-bit PNG exports band visibly on large terrains, so always pick 16-bit or RAW when the engine supports it.

### Recipe 5: Create a tiled build for a large world

Render a terrain larger than one texture can hold by splitting it into tiles.

1. In the Build settings, enable Tiled Build and set the tile count per axis.
2. Choose an overlap percentage so erosion seams blend across tile edges.
3. Run the build and monitor each tile in the Build progress panel.
4. Stitch the exported tiles in your engine or compositor using the overlap band.

**Gotcha:** Setting overlap to zero produces visible seams at tile borders because erosion cannot cross the tile boundary.

### Recipe 6: Save a reusable preset from a finished graph

Turn a tuned node chain into a preset you can drop into future scenes.

1. Select the nodes you want to keep, from the source node through the output.
2. Right-click the selection and choose Create Preset.
3. Name the preset, pick a category, and confirm the saved thumbnail.
4. Drag the preset from the Presets panel into a new graph to test it.
​
**Gotcha:** A preset keeps node settings but not external file links, so any referenced texture paths must be re-linked after insertion.

## FAQ

### How do I stop erosion from softening my whole terrain?
​
Blend the eroded output over the original with a mask taken from the Flow or Wear output, so only carved areas change and untouched ridges keep their sharp form.

### What file format should I use for a heightmap in Unreal Engine?

Use 16-bit RAW or 16-bit PNG and match the terrain scale in the engine to the vertical range you set in the Build dialog, otherwise the landscape will look flat or spiked.

### Can I reuse a node graph across different projects?

Yes. Save the selection as a preset or save the full graph as a project file, then load it into another scene and relink any external masks or textures.

### Why does my tiled build show lines between tiles?

The overlap value is too low or zero. Raise it so erosion crosses tile edges, then re-run the build and stitch using the same overlap band.

## Notes

Quadspinner and Gaea are trademarks of Quadspinner. Windows is a trademark of Microsoft Corporation. Feature names, menus, and export options reflect the current desktop release and may differ between versions.

<!-- m:4a49a96095 -->
