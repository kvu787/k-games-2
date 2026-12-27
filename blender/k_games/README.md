# k-games

A Blender 5.2 add-on for drawing a flat picture with layers. It's for making 2D game worlds, and exports them to glTF.

## Install or update

1. Close Blender.
2. Double-click `Install.cmd`.

It uses the newest Blender 5.2 in `%UserProfile%\Program`. For another one, run `Install.ps1 -BlenderPath <path of blender.exe>`.

## Uninstall

1. In every file that has layers you don't want to keep, remove all layers and save the file. Do this first: without the add-on, the picture and its materials stay in the file.
2. Go to Edit > Preferences > Get Extensions > Installed.
3. Open the menu at the right of **k-games**, and click **Uninstall**.

The Add-ons page of the preferences can only turn it off.

## Layers

In the 3D viewport, press `N`, click the **k-games** tab, and add a layer. All layers are exactly at height 0, and each one covers the layers below it in the list. Double-click a name to change it. The eye hides a layer in the viewport, in renders and in exported files. The lock protects it from changes.

You always work on the active layer, which is the one that's selected in the list. Everything in the tab works immediately, and can be undone, except the choice of color, mode, brush size and highlights. Layers can only be changed in Object Mode, because undo doesn't work for them in the other modes.

All layers share one **palette**. Click a color to use it for painting and new shapes. This also gives it to the selected shapes. Below the palette, change it with the color picker, a hex value, or exact RGB values, and everything that has the color changes too. If you remove a color, everything that had it gets the first one.

## Hex layers

A hex layer is a hexagon-shaped grid of cells. Each cell has a color, or is empty, and then the layers below show through. A new layer is empty.

- **Size** is the number of cells from the center to a corner: 1 is one cell, 2 is seven, 3 is nineteen. Cells that disappear when you make the grid smaller keep their colors.
- **Scale** is the distance from the center to a corner of every cell. At 2 m, a cell is 4 m from corner to opposite corner.

To paint, switch to Object Mode and choose the **Hex Paint** tool at the bottom of the toolbar.

| Input | Action |
| --- | --- |
| Drag | Paint or erase |
| `Ctrl` + click | Pick up the color of a cell |
| `[` and `]` | Smaller or bigger brush |
| `Esc` or right-click while dragging | Cancel the stroke |

The mode is in the tab, and also in the bar at the top of the viewport. **Erase** makes cells empty. **Fill** paints a cell and all connected cells of the same color, so on a new layer, it fills everything. **Pick** picks up a color and goes back to **Brush**.

## Vector layers

A vector layer is a stack of shapes. Each shape is a normal Blender object, either a curve or a mesh, so all of Blender's tools for editing them work. While the layer is active, its shapes have lines around them. The picture shows the filled areas, and updates while you edit.

- **Add Curve** looks from above and starts the Curve Pen tool. Click to add points, drag to bend the curve, and click the first point to close it. Every closed curve is filled, and curves inside of it cut holes. Bezier, NURBS and poly curves all work. A curve has one color.
- **Add Circle** does the same, but starts with a circle at the 3D cursor.
- **Add Mesh** starts an empty mesh. `Ctrl` + right-click adds a vertex that's connected to the last one, and `F` connects or fills what's selected. Every face has its own color: new ones get the selected one, and clicking a color changes the selected faces.
- To finish, click **Done** or press `Tab`. To edit a shape again, select it and press `Tab`.
- The four arrows bring the selected shapes to the top, up, down, or to the bottom of the stack.

With the **Shape Select** tool at the bottom of the toolbar, you can click anywhere inside a shape to select it, or drag it to move it. `Shift` + click selects several. Blender's own selection tools only react to the lines.

Only the shapes of the active layer can be selected. Whatever is open, such as a curve that isn't closed or an edge without a face, is only visible while its layer is active. The tab tells you about it.

Shapes are always at height 0. If something moves them up or tilts them, they go right back.

While a vector layer is active, every new mesh and curve becomes a shape. To add a 3D object instead, make a hex layer active first, or select another collection in the Outliner.

## Track layers

A track is made of closed NURBS curves. The largest one is the edge of the road, and all others are islands in it. The barriers appear by themselves along every curve, on the side away from the road, and follow while you edit. A new track is a simple ring.

- To change a curve, select it and press `Tab`. The **Shape Select** tool also works here: click the road, or inside an island. Move points with `G`. To add one, select two neighbors, right-click and choose **Subdivide**.
- **Add Island** adds a small round curve at the 3D cursor. You can also add NURBS curves in any other way that Blender has. They have to be closed, and their order has to be 3 or higher.
- **Barrier Width** is how far the barriers reach away from the road. It stays the same if you scale a curve.
- **Barrier Length** is about how long each barrier is. All barriers along a curve are equally long, measured on the edge of the road, and there's always an even number of them so that the colors take turns. The add-on picks the closest length that works out.
- **Precision** is how far the road and the barriers may be away from the exact curves. The outer edge of the barriers follows the exact offset of the NURBS curve. A smaller number makes more points.
- **Road**, **Barrier 1** and **Barrier 2** give that part the selected palette color.

In bends that are tighter than the barriers are wide, the barriers fill everything that's within their width, and cover each other. They never cover the road.

The tab warns you about sharp corners, curves that cross, islands outside of the road or inside of each other, and curves that can't be part of a track.

## Highlights

- **Cell Highlight** shows a line around the cells that a click changes, even if another object is in front of them.
- **Grid Highlight** shows lines around all cells of the active hex layer. They only appear in the viewport, not in renders and exports, and other objects cover them. Turning off Blender's viewport overlays hides them too.

The settings of both belong to Blender's preferences, so they're the same in all files. The thickness is in pixels, so if you zoom out far enough, the lines of the grid highlight cover the cells.

## Export

File > Export > glTF 2.0 puts all visible layers into the file as one flat mesh called `k-games`, without overlaps: where layers or shapes cover each other, only the topmost color is there. Each color is one unlit material. The objects of vector and track layers stay out of the file, and everything else in the scene exports as usual.

- The **Selected Objects** option leaves the picture out, because it can't be selected.
- Other formats aren't supported.

## Good to know

- Colors are exact in the viewport, in EEVEE and Workbench renders, and in glTF files.
- For exact colors, adding the first layer sets the scene's view transform to Standard, resets the other color management settings, and turns off dithering. This also changes how other objects look, and removing the layers doesn't change it back. The tab warns you if one of these settings is different later.
- Only the k-games tab and tools can change the picture. It can't be selected, and any other change to it gets undone right away.
- Layers can't be animated, and modifiers have no effect on shapes and tracks.
- Every scene has its own layers. A copy of a scene starts with a copy of them.
- The viewport doesn't show anything beyond 1000 m by default. If a big picture gets cut off, raise **Clip End** in the sidebar's View tab.
- Adding the first layer also turns on the **Selectable** filter in the Outliners, so they leave out the picture and everything else that can't be selected. Removing the last layer turns it off again, but only where the add-on turned it on.
- A track needs gray, red and white. The first one adds the colors that the palette doesn't have yet.
- Without the add-on, a file with layers still opens and looks the same, but nothing protects the picture, and it doesn't export. To find it in the Outliner, set the filter from **Selectable** back to **All**. Turning off or uninstalling the add-on only does that in the open file.
- Painting gets slower on very big grids: at size 100, which is 29,701 cells, everything is still smooth, but at the maximum of 200, the picture only follows about 10 times per second.

## Develop

`addon\__init__.py` explains what each file does. After a change, run the tests:

```powershell
.\Test.ps1
```

They install the add-on into a temporary Blender profile, so your own settings stay the same. Some of them click through everything in a Blender window. It opens on a hidden desktop, so you won't see it, and you can keep using the computer. That part takes two to three minutes, and `-NoWindow` skips it.
