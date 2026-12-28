# k-games 2: design

A new Blender 5.2 add-on for drawing the flat ground of a game world. Everything lies exactly at Z=0, and every shape has one place in the render order, so there's no z-fighting.

## Terms

- **Ground plane:** everything the add-on manages at Z=0. The add-on may do other things later.
- **Ground plane object (GPO):** one thing on the ground plane. It's one Blender object, and one row in the list.

## The list

A tab in the sidebar shows all GPOs in render order, with the front at the top. It's Blender's own Grease Pencil layer list, so it already has folders, drag-and-drop, renaming and hiding.

- Clicking a row selects the object, and the other way around.
- Deleting a row deletes the object. Deleting a folder deletes everything in it.
- A folder's contents are always next to each other in the order.
- The sort direction can't be flipped.

## Types

Curves only become GPOs through the add-on's buttons. The first two types are:

- **Filled Curve:** fills closed NURBS curves with a color. Loops inside of it are holes.
- **Track:** closed NURBS curves that are the edges of a road. The largest loop is the outer edge, and the others are islands. Barriers in two alternating colors appear along every edge, on the side away from the road. Their width and length can be set.

Mesh outlines and others can come later.

## How it works

1. Each type is a node group on the object. It turns the curve into flat, colored areas, and has the type's settings.
2. One Grease Pencil object collects the areas of all GPOs, and draws them in the order of the list. It's only for display: the curves, their settings and the list are the real data.
3. Python only keeps the list and the objects in step when something is added, renamed, duplicated, deleted or undone. They're connected by name.

A new type only needs a new node group. Nothing else has to know about it.

The add-on also changes two Blender settings, because the ground looks wrong without them:

- The color of Solid viewports is set to Attribute. Otherwise, the ground is black.
- The Depth pass is on. Otherwise, the ground covers the objects on it in final renders.

## Not in the first version

- Export to the game
- Images and gradients as fills
- Selecting a GPO by clicking its filled area
