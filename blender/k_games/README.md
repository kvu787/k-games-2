# Hex Grid

A Blender 5.2 add-on that makes a flat, hexagon-shaped ground grid, and lets you paint its cells.

## Install or update

1. Close Blender.
2. Double-click `Install.cmd`.

It uses the newest Blender 5.2 in `%UserProfile%\Program`. For another one, run `Install.ps1 -BlenderPath <path of blender.exe>`.

## Uninstall

1. In every file that has a grid you don't want to keep, click **Delete Hex Grid** and save the file. Do this first: if you delete the grid without the add-on, its mesh and materials stay in the file.
2. Go to Edit > Preferences > Get Extensions > Installed.
3. Open the menu at the right of **Hex Grid**, and click **Uninstall**.

The Add-ons page of the preferences can only turn it off.

## Use

In the 3D viewport, press `N`, click the **Hex Grid** tab, and click **Create Hex Grid**. Everything in the tab works immediately, and can be undone. Only the choice of color, mode, brush size and highlights isn't part of undo. The grid can only be changed in Object Mode, because undo doesn't work for it in the other modes.

- **Size** is the number of cells from the center to a corner: 1 is one cell, 2 is seven, 3 is nineteen. Cells that disappear when you make the grid smaller keep their colors.
- **Scale** is the distance from the center to a corner of every cell. At 2 m, a cell is 4 m from corner to opposite corner.
- **Palette**: click a color to paint with it. Below the palette, change it with the color picker, a hex value, or exact RGB values. All cells with that color change too. If you remove a color, its cells get the first one.
- **Cell Highlight** shows a line around the cells under the pointer. Click the checkbox to turn it on or off.
- **Grid Highlight** shows lines around all cells, and has a checkbox too. The lines only appear in the viewport, not in renders and exports, and other objects cover them. Turning off Blender's viewport overlays hides them too.
- The settings of both highlights belong to Blender's preferences, so they're the same in all files. The thickness is in pixels, so if you zoom out far enough, the lines of the grid highlight cover the cells.
- **Hide Hex Grid** only hides it in the viewport. It still renders and exports.

To paint, switch to Object Mode and choose the **Hex Paint** tool at the bottom of the toolbar. The cell highlight shows which cells a click changes, even if another object is in front of them.

| Input | Action |
| --- | --- |
| Drag | Paint |
| `Ctrl` + click | Pick up the color of a cell |
| `[` and `]` | Smaller or bigger brush |
| `Esc` or right-click while dragging | Cancel the stroke |

The mode is in the tab, and also in the bar at the top of the viewport. **Fill** paints a cell and all connected cells of the same color. **Pick** picks up a color and goes back to **Brush**.

## Good to know

- Colors are exact in Material Preview, Rendered, EEVEE and Workbench renders, and glTF files. Cycles can be off by 1 out of 255. Solid mode shades the grid like any other object.
- For exact colors, creating a grid sets the scene's view transform to Standard, resets the other color management settings, and turns off dithering. This also changes how other objects look, and deleting the grid doesn't change it back. The tab warns you if one of these settings is different later.
- Only the Hex Grid tab and the Hex Paint tool can change the grid. It can't be selected, and any other change to its object, mesh or materials gets undone right away.
- The grid can't be animated.
- Every scene has its own grid. A copy of a scene starts with a copy of the grid.
- The viewport doesn't show anything beyond 1000 m by default. If a big grid gets cut off, raise **Clip End** in the sidebar's View tab.
- Creating a grid also turns on the **Selectable** filter in the Outliners, so they leave out the grid and everything else that can't be selected. Deleting the grid turns it off again, but only where the add-on turned it on.
- File > Export > glTF 2.0 exports the visible cells as a normal mesh. The **Selected Objects** option leaves the grid out, because it can't be selected.
- Without the add-on, a file with a grid still opens and looks the same, but nothing protects the grid. To find the grid in the Outliner, set its filter from **Selectable** back to **All**. Turning off or uninstalling the add-on only does that in the open file.

## Develop

`addon\__init__.py` explains what each file does. After a change, run the tests:

```powershell
.\Test.ps1
```

They install the add-on into a temporary Blender profile, so your own settings stay the same. One of them clicks through everything in a Blender window. It opens on a hidden desktop, so you won't see it, and you can keep using the computer. That part takes about a minute, and `-NoWindow` skips it.
