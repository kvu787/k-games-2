# k-games 2: design

A Blender 5.2 add-on, written from scratch. It doesn't share code with `experiment\blender\k_games`.

Nothing is built yet. Statements marked **(tested)** worked in throwaway prototypes in Blender 5.2.6. Everything else is a plan.

## Goal

Draw the flat ground of a game world in Blender:

- Everything lies exactly at Z=0.
- Every shape has one well-defined place in the render order, so there's no z-fighting.
- The user sees that order as a list with folders, and changes it by dragging.
- The code stays small, because Blender's own features do most of the work.

## Terms

| Term | Meaning |
| --- | --- |
| Ground plane | Everything that the add-on manages at Z=0. For now, that's all the add-on does. |
| Ground plane object (GPO) | One thing on the ground plane. It's one Blender object, and one row in the list. |
| Type | What kind of GPO it is. The first two are Filled Curve and Track. |
| View | The Grease Pencil object that shows all GPOs in the right order. |

## What the user sees

One tab in the 3D viewport's sidebar, called **k-games 2**, with these parts from top to bottom:

1. **Add Filled Curve** and **Add Track**. The first one that's added also sets up the ground plane.
2. **Make Selected a...** turns selected curve objects into a type. Curves only become GPOs through these buttons, so other curves in the scene are left alone.
3. **The list.** The top row is in front. This is Blender's own Grease Pencil layer list.
4. **New Folder**.
5. **The settings** of the active GPO, such as its color.

| To do this | Do that |
| --- | --- |
| Change the order | Drag a row or a folder **(tested)** |
| Select a GPO | Click its row or its line **(tested)**. Clicking the filled area doesn't work. |
| Change its shape | Select it and press `Tab`. The fill follows while editing **(tested)**. |
| Rename | `F2` on the row, or rename the object **(tested)** |
| Hide | The eye in the row **(tested)**. It also hides the curve's line. |
| Protect | The lock in the row. The curve can't be selected in the viewport then. |
| Duplicate | `Shift+D`. The copy goes directly above the original, in the same folder **(tested)**. |
| Delete | Delete the object, or press `X` on the row **(tested)**. Deleting a folder deletes everything in it. |

New GPOs go directly above the active row, or to the top if there's none.

## How it works

```text
Curve object                     View (Grease Pencil object)
  its loops                        its own layers = the list
    |                                |
    v                                |
  node group of its type             |
    |  flat, colored areas           |
    v                                v
    +-------> node group of the view <
                    |
                    v
      one layer per GPO, in the order of the list
```

Python never copies shapes. Blender's nodes do that, so the picture is always up to date, and undo works by itself. Python only keeps the list and the objects in step.

### What's in the file

- **Collection `Ground Plane`** has all GPOs. Folders only exist in the list, not as collections.
- **Object `Ground Plane`** is the view. It can't be selected or moved. Its own layers are empty: each one is a row of the list, and has the same name as its GPO. Its layer groups are the folders.
- **Each GPO** is a curve object with one modifier. The modifier's node group is the type, and the modifier's inputs are the settings. Neither is stored anywhere else.

A GPO is set to 2D with Fill Mode None, and doesn't render by itself. Its Z location and its X and Y rotation are locked at 0.

### What a type has to deliver

A type's node group turns the object's curve into closed curves with these attributes. The view knows nothing else about types.

| Attribute | On | Meaning |
| --- | --- | --- |
| `fill_id` | Every curve | Curves with the same number are one area, and a curve inside of another one is a hole. Never 0. |
| `fill_color` | Every curve | The color |
| `hide_stroke` | Every curve | Always true, because only the areas should be visible |

The order of the curves is the order inside the GPO, from the bottom to the top.

### The node group of the view

1. Get every object of the collection as a separate instance.
2. Set Z to 0, in case something was lifted. Without this, one lifted shape makes other objects on the ground look wrong **(tested)**.
3. Turn every instance into a layer with the name of its object.
4. Put the empty layers of the list in front, and merge layers with the same name. This gives the shapes the order of the list **(tested)**.
5. Drop layers that aren't in the list, or that are hidden there **(tested)**.

### Type: Filled Curve

Fills every closed loop. A loop inside of another one is a hole. Open loops are left out **(tested)**.

| Setting | Default |
| --- | --- |
| Color | Green |

### Type: Track

You draw the edges of the road, not a center line. The largest loop is the outer edge, and all others are islands. The direction of a loop doesn't matter **(tested)**.

Barriers lie along every loop, on the side away from the road:

- Every loop has an even number of barriers so that the two colors take turns. It's the number that comes closest to the wanted length, and all barriers of a loop are equally long **(tested)**.
- Barriers are below the road, and start a bit under it. Otherwise, thin gaps show up in sharp bends **(tested)**.
- A barrier is made of short four-sided pieces. That's why bends that are tighter than the barrier is wide work without special code **(tested)**.

| Setting | Default |
| --- | --- |
| Road | Dark gray |
| Barrier 1, Barrier 2 | Red, white |
| Barrier Width | 1.5 m |
| Barrier Length | 15 m |

Scaling a track in Object Mode would also scale its barriers, so the scale is locked at 1. Scale the points in Edit Mode instead.

The road and its barriers are one GPO, so nothing can be between them. If two tracks overlap, the barriers of the upper one cover the road of the lower one.

### Keeping the list and the objects in step

The name connects a row and its object. Blender makes sure that both are unique. Each GPO also remembers the name of its row, which shows what happened when the names differ:

| What the add-on finds | What it does |
| --- | --- |
| A GPO without a remembered row | It's new: adds a row |
| Two GPOs with the same remembered row | One is a copy: adds a row above the original's |
| A GPO with a different name than its row | The object was renamed: renames the row |
| One GPO lost its row, and one row has no GPO | The row was renamed: renames the object |
| A row without a GPO | The object was deleted: removes the row |
| A GPO that lost its row | The row was deleted: deletes the object |

If a name is already taken, for example by a folder, both get the next free one.

This only looks at the current state, never at what happened before. So it can run after every change, after undo and redo, and after opening a file, and it changes nothing if everything is right **(tested, except for opening a file)**.

Clicking a row selects its object, and selecting an object highlights its row **(tested)**.

### Colors

Colors are stored on the shapes, so there are no materials. They show up in EEVEE and Cycles renders **(tested)**. This has two consequences:

- **Solid viewports** only show these colors if Viewport Shading > Color is set to Attribute. Otherwise, the ground is black. The add-on sets this when it creates the ground plane, and shows a button to fix it if it's different later. Objects without color attributes look the same as before **(tested)**.
- **Fills are flat.** Images and gradients would need materials.

In Material Preview and in renders, Blender's default view transform (AgX) changes the colors a bit. The add-on doesn't touch that.

### Renders

The add-on turns on the **Depth** pass of the view layer. Without it, the ground covers everything that stands on it in final renders **(tested)**.

## Code

```text
experiment\blender\k_games_2\
  DESIGN.md
  README.md             For users
  Install.cmd, Install.ps1, Test.ps1, KGames2.psm1
  addon\
    blender_manifest.toml
    __init__.py         Turns everything on and off
    node_builder.py     A short way to write node groups in Python
    ground_plane.py     Makes the collection and the view with its node group
    gpo_types\
      __init__.py       The list of all types
      filled_curve.py
      track.py
    sync.py             Keeps the list and the objects in step
    operators.py        The buttons
    ui.py               The tab
  tests\
```

- **IDs** use `k_games_2` everywhere, so both add-ons can be installed at the same time.
- **Dependencies** go one way: `ui` -> `operators` -> `sync` -> `ground_plane` -> `gpo_types` -> `node_builder`.
- **Node groups are written in Python**, not stored in a .blend file, so changes to them can be reviewed. When a file opens, the add-on rebuilds its node groups, so they always match the installed version.

To add a type, add one file to `gpo_types` with its name, its node group with the settings, and the shape that a new one starts with. The buttons, the list and the settings pick it up from there.

## Tests

`Test.ps1` installs the add-on into a temporary profile. Most tests run without a window:

- **Order:** renders overlapping shapes, and compares the colors with the expected order, also with folders and hidden rows.
- **Depth:** compares objects on the ground with the same scene on a mesh ground.
- **Sync:** every row of the table above, plus undo, redo, and saving and opening.
- **Track:** the number, colors and sides of the barriers, and tight bends.

One test uses a window on a hidden desktop: clicking, dragging and renaming rows, editing a curve, and the colors on the screen.

## Decisions

| Decision | Instead of | Why |
| --- | --- | --- |
| Grease Pencil for display only | Grease Pencil as the data | The game can't use it. The curves and the list are what matters. |
| Blender's own list | Our own list | It has folders and drag-and-drop, and always shows the real order. |
| One order for everything | Layers where the order inside doesn't matter | There's never a tie, and no rule about overlaps. |
| Nodes | Copying shapes with Python | Much less code. The old add-on needs a lot to keep its copy right. |
| Settings in the modifier | Settings in the add-on's own data | They're only in one place, and get copied with the object. |
| A track is drawn by its edges | A center line with a width | Full control over the road's width and islands |
| A track is one object | One object for each island | It's one row, and can't fall apart |

## Limits

- The list always has the front at the top. Its direction can't be changed.
- Everything in a folder is next to each other in the order. So a folder can't have one shape below a road and one above it, if the road isn't in it.
- The list has two Grease Pencil icons that do nothing here: masks and onion skinning.
- A track shows the outlines of its barrier pieces in the viewport, but not in renders.
- One ground plane per file, in one scene.

## Not in the first version

- **Export to the game.** It should read the loops, types, settings and order, not the Grease Pencil shapes.
- More types: mesh outlines (a prototype worked), text, hex grids
- Selecting a GPO by clicking its filled area
- A shared color palette
- Warnings, for example about open loops or loops that cross each other

## Speed

Time for one change after moving a point, without drawing **(measured)**:

| Scene | Time |
| --- | --- |
| 100 filled curves | 3 ms |
| 500 filled curves | 16 ms |
| Track with a radius of 400 m, 2,500 barrier pieces | 3 ms |
| Track with a radius of 1.5 km, 10,000 barrier pieces | 6 ms |

## Still to find out while building

- **Barrier detail:** the prototype uses 8 pieces per barrier. Long barriers in tight bends may need more.
- **Barrier outlines:** whether the lines in the viewport are too distracting, and how to get rid of them.
- **Locks and eyes on folders:** they have to reach the curves inside.

## Build order

Each step is one or a few commits, and works by itself:

1. The add-on's frame, installation and tests, with nothing in it
2. The ground plane with Filled Curve: order, colors and depth
3. The list, and keeping it in step with the objects
4. The buttons, folders and settings
5. Track
6. README
