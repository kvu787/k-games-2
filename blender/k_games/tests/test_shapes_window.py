"""Tests drawing and selecting shapes in a real window, with simulated clicks and keys."""

import os
import sys

import bmesh
import bpy
import numpy as np
from bl_ext.user_default.k_games import layers, vector

sys.path.append(os.path.dirname(__file__))
from windowing import *  # noqa: E402, F403


# A place without shapes, which the sidebar doesn't cover.
FREE = (-7, 4)


def shapes(place=None):
    return vector.shapes(layer() if place is None else data().layers[place])


def selected():
    return sorted(object.name for object in window().view_layer.objects if object.select_get())


def edited():
    return window().view_layer.objects.active


def splines():
    return [(len(spline.bezier_points), spline.use_cyclic_u) for spline in edited().data.splines]


def mesh_parts():
    mesh = bmesh.from_edit_mesh(edited().data)
    return len(mesh.verts), len(mesh.edges), [face.material_index for face in mesh.faces]


def ctrl_right_click(position):
    event("MOUSEMOVE", "NOTHING", position)
    yield 0.2
    event("RIGHTMOUSE", "PRESS", position, ctrl=True)
    yield 0.05
    event("RIGHTMOUSE", "RELEASE", position, ctrl=True)
    yield 0.05
    event("LEFT_CTRL", "RELEASE", position)
    yield 0.3


def color_at(pixels, x, y):
    """The palette number of what's at a place in the picture, or the RGB if it isn't in the palette."""
    x, y = pixel_of(x, y)
    rgb = tuple(pixels[int(y), int(x)].tolist())
    return next((number for number, color in enumerate(data().palette) if tuple(color.rgb) == rgb), rgb)


def steps():
    yield 1.0
    view = area("VIEW_3D")
    space = view.spaces.active
    space.show_region_ui = True
    yield 0.5
    region(view, "UI").active_panel_category = "k-games"
    bpy.data.objects.remove(bpy.data.objects["Cube"])
    layers.add(scene(), "HEX")
    layers.set_cells(scene(), layer(), np.zeros(271, int))
    layers.add(scene(), "VECTOR")
    tool().color = 2
    bpy.ops.ed.undo_push(message="Layers")
    yield 0.5

    print("== Drawing a curve", flush=True)
    yield from click(in_sidebar(0.4, 199))
    yield 0.6
    check("the button starts a curve", (bpy.context.mode, edited().name), ("EDIT_CURVE", "Curve Shape"))
    check("seen from above", (space.region_3d.view_perspective, space.region_3d.view_rotation.angle < 1e-3), ("ORTHO", True))
    for number, place in enumerate(((-3, 1), (-1, 3), (1, 2)), 1):
        yield from click(pixel_of(*place))
        check(f"click {number} adds a point", splines(), [(number, False)])
    yield from click(pixel_of(-3, 1))
    check("clicking the first point closes it", splines(), [(3, True)])
    yield from press("Z", pixel_of(*FREE), ctrl=True)
    check("undo opens it again", splines(), [(3, False)])
    yield from press("Z", pixel_of(*FREE), ctrl=True, shift=True)
    pixels = screenshot("1_curve")
    check("the inside is filled while drawing", color_at(pixels, -1, 2), 2)
    yield from click(in_sidebar(0.4, 303))
    check("Done goes back to Object Mode", bpy.context.mode, "OBJECT")
    yield from press("Z", pixel_of(*FREE), ctrl=True)
    yield from press("Z", pixel_of(*FREE), ctrl=True, shift=True)
    check("undo and redo work there too", [shape.name for shape in shapes()], ["Curve Shape"])

    print("== Drawing a mesh", flush=True)
    tool().color = 3
    yield 0.2
    yield from click(in_sidebar(0.4, 238))
    yield 0.4
    check("the button starts a mesh", (bpy.context.mode, edited().name), ("EDIT_MESH", "Mesh Shape"))
    for number, place in enumerate(((-3, -3), (0, -4), (1, -2), (-1, -0.5)), 1):
        yield from ctrl_right_click(pixel_of(*place))
        check(f"Ctrl + right-click {number} adds a vertex", mesh_parts(), (number, number - 1, []))
    yield from press("A", pixel_of(*FREE))
    yield from press("F", pixel_of(*FREE))
    check("F fills them with the selected color", mesh_parts(), (4, 4, [3]))
    screenshot("2_mesh")
    yield from click(in_sidebar(0.32, 325))
    check("clicking a color changes the selected faces", (mesh_parts(), tool().color), ((4, 4, [1]), 1))
    yield from press("Z", pixel_of(*FREE), ctrl=True)
    check("undo changes them back", mesh_parts(), (4, 4, [3]))
    for key in ("G", "Z", "NUMPAD_1", "RET"):
        window().event_simulate(
            type=key, value="PRESS", unicode="1" if key == "NUMPAD_1" else None, x=int(pixel_of(*FREE)[0]), y=int(pixel_of(*FREE)[1])
        )
        yield 0.05
        event(key, "RELEASE", pixel_of(*FREE))
        yield 0.1
    yield 0.5
    heights = {round(vertex.co.z, 3) for vertex in bmesh.from_edit_mesh(edited().data).verts}
    check("moving them up doesn't last", heights, {0})
    yield from press("TAB", pixel_of(*FREE))
    check("Tab leaves Edit Mode", bpy.context.mode, "OBJECT")
    check("the picture shows the face", color_at(screenshot("2_after"), -1, -2), 3)

    print("== Adding a circle", flush=True)
    scene().cursor.location = (-6, 0, 2)
    tool().color = 1
    yield from click(in_sidebar(0.4, 219))
    yield 0.4
    check("the button makes a closed curve", (bpy.context.mode, splines()), ("EDIT_CURVE", [(4, True)]))
    yield from press("TAB", pixel_of(*FREE))
    check("it's at the 3D cursor, but on the ground", edited().location[:], (-6, 0, 0))
    check("the picture shows it", color_at(screenshot("3_circle"), -5.8, 0.2), 1)

    print("== Selecting", flush=True)
    set_tool("k_games.shape_select")
    yield 0.3
    yield from click(pixel_of(-7, -5))
    check("clicking the ground selects nothing", selected(), [])
    yield from click(pixel_of(-1, 2))
    check("clicking inside a curve selects it", selected(), ["Curve Shape"])
    yield from click(pixel_of(-1, -2))
    check("clicking inside a mesh selects only that", selected(), ["Mesh Shape"])
    yield from click(pixel_of(-1, 2), shift=True)
    check("Shift + click adds to the selection", selected(), ["Curve Shape", "Mesh Shape"])
    screenshot("4_selected")
    before = [shape.location.copy() for shape in shapes()]
    yield from drag([pixel_of(-1, 2), pixel_of(-0.8, 2), pixel_of(0, 2.5), pixel_of(1, 3)])
    moved = [shape.location - location for shape, location in zip(shapes(), before)]
    check("dragging moves both", [move.length > 1.5 for move in moved], [True, True, False])
    check("by the same distance", (moved[0] - moved[1]).length < 1e-5, True)
    check("the picture follows", color_at(screenshot("4_moved"), -1 + moved[0].x, 2 + moved[0].y), 2)
    yield from press("Z", pixel_of(*FREE), ctrl=True)
    check("undo moves them back", [shape.location for shape in shapes()], before)
    yield from click(pixel_of(-1, 2), shift=True)
    check("Shift + click also takes away", selected(), ["Mesh Shape"])

    print("== Order and colors", flush=True)
    top = shapes()[-1]
    top.location = (-1, 2, 0)
    bpy.ops.ed.undo_push(message="Move")
    yield 0.3
    check("the circle covers the curve", color_at(screenshot("5_above"), -1, 2), 1)
    yield from click(pixel_of(-1, 2))
    check("a click selects the topmost shape", selected(), [top.name])
    yield from click(in_sidebar(0.295, 259))
    check("the button puts it at the bottom", (shapes()[0] == top, color_at(screenshot("5_below"), -0.8, 2.1)), (True, 2))
    yield from click(in_sidebar(0.157, 259))
    check("another one raises it", shapes().index(top), 1)
    yield from click(in_sidebar(0.69, 320))
    check("clicking a color changes the selected shape", (top.k_games.color, color_at(screenshot("5_color"), -0.8, 2.1)), (3, 3))

    print("== Layers", flush=True)
    layers.add(scene(), "VECTOR")
    yield 0.4
    yield from click(pixel_of(-1, -2))
    check("shapes of other layers can't be selected", selected(), [])
    check("but they stay in the picture", color_at(screenshot("6_other_layer"), -1, -2), 3)
    layers.move(scene(), 1)
    layers.move(scene(), 1)
    yield from click(in_sidebar(0.4, 199))
    yield 0.4
    for place in ((-8, -6), (1, -6), (1, 5), (-8, 5), (-8, -6)):
        yield from click(pixel_of(*place))
    yield from press("TAB", pixel_of(*FREE))
    pixels = screenshot("6_below")
    check("a shape in the lowest layer is below everything", [color_at(pixels, *place) for place in ((-1, -2), (-5, -4.5))], [3, 0])
    data().layers[1].visible = False
    yield 0.4
    pixels = screenshot("6_hidden")
    check("hiding the hex layer uncovers it", [color_at(pixels, *place) for place in ((-1, -2), (-5, -4.5))], [3, 3])


run(steps())
