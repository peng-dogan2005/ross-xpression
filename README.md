<h1 align="center">Ross Xpression - Real-Time Broadcast Graphics Compositor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Ross Xpression - broadcast graphics, real-time compositor, data-driven templates, 3D scenes</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ross Xpression on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://peng-dogan2005.github.io/ross-xpression/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Ross Xpression

Ross Xpression is a real-time graphics compositor from Ross Video for broadcast production. It builds and renders 3D scenes and data-driven templates on Windows, driving on-air graphics for news, sports, and live events.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.0 GHz or higher |
| RAM | 16 GB | 32 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 8 GB VRAM |
| Storage | 256 GB SSD | 1 TB NVMe SSD |
| Data feed | Local CSV or XML files | Live MOS or data provider link |

## Recipes

### Recipe 1: Build a lower-third template from a scene

Create a reusable lower-third graphic that binds to name and title fields.

1. Open a new scene in the Scene Editor and add a text object for the name field.
2. In the Object Properties panel, set the text object as a data field and name it NameText.
3. Add a second text object for the title, name it TitleText, and position both over a background shape.
4. Save the scene as an Xpression scene file and open the Template Editor to expose both fields.
5. Publish the template so the data fields appear in the Control Room.

**Gotcha:** Field names are case-sensitive, so a CSV column called "name" will not bind to a field named "NameText".

### Recipe 2: Play out a graphic live from the Control Room

Trigger a prepared scene to air without leaving the operator view.

1. Open the Control Room and select the target scene from the playlist.
2. Set the scene to Preview and confirm the render looks correct in the program monitor.
3. Press Take to send the scene to Program.
4. Use the scene's animation controls to play the in-animation.

**Gotcha:** A scene with an unloaded external texture will take to Program as a blank or checkerboard graphic, so check the asset bin first.

### Recipe 3: Bind a CSV data feed to a template

Drive on-air text from a spreadsheet without retyping each value.

1. Export your data as a UTF-8 CSV with a header row matching your template field names.
2. In the Data tab, add a new CSV source and point it at the file.
3. Map each CSV column to the matching template field in the mapping dialog.
4. Reload the source to confirm values populate in the preview.

**Gotcha:** Excel saves CSV in ANSI by default, which mangles accented characters, so always choose UTF-8 on export.

### Recipe 4: Animate a scene with keyframes
​
Add motion to a graphic using the built-in keyframe timeline.

1. Select the object to animate and open the Animation editor.
2. Move the playhead to the start time and click the keyframe button on the property you want to change.
3. Move the playhead forward and set the new value to create a second keyframe.
4. Adjust the interpolation curve between keys and preview the animation.

**Gotcha:** Keyframes placed on the scene root move every child object, so keyframe the specific object unless you intend global motion.
​
### Recipe 5: Import and place a 3D model in a scene

Add a 3D object to a scene and light it correctly.

1. Place the model file in the scene's asset folder and import it through the Asset Browser.
2. Drag the model into the scene tree and set its position in the Transform panel.
3. Add a light object and adjust intensity and direction for the model.
4. Check the render in the Camera view and save the scene.

**Gotcha:** Models exported with absolute material paths lose their textures on another machine, so pack textures alongside the model file.

### Recipe 6: Export a still frame for approval

Capture a single rendered frame to send to a producer for sign-off.

1. Load the scene in the Scene Editor and set the camera to the desired shot.
2. Use the snapshot or render-frame command to capture the current view.
3. Choose PNG for transparent elements or JPEG for a flat preview.
4. Save to the shared approval folder and note the scene name in the filename.

**Gotcha:** The snapshot captures the viewport, not the final program render, so verify resolution settings in the render dialog before exporting.

## FAQ

### How do I update a graphic that is already on air?

Select the on-air scene in the Control Room and edit its data fields or play the relevant animation while it stays in Program. Reload the source if the change comes from a CSV or data provider.

### Why does my template show placeholder text instead of my data?

The field names in the template do not match the column headers in your data source, or the source has not been reloaded. Check the Data tab mapping and press reload.

### Can I run Xpression on a laptop for remote production?

Yes, provided the laptop meets the GPU and RAM requirements. Integrated graphics will limit 3D scene performance and multi-layer compositing.

### How do I move a finished scene to another machine?

Copy the scene file together with its asset folder, keeping relative paths intact. Missing textures and fonts are the usual cause of a broken transfer.

## Notes

Ross Xpression is a product of Ross Video. Windows is a trademark of Microsoft Corporation. Feature names, file formats, and interface labels belong to their respective owners and may change between releases.

<!-- m:cd01d04a6a -->
