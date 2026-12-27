"""Tests drawing, editing and selecting tracks in a real window, with simulated clicks and keys."""

import os
import sys

import bpy
import numpy as np
from bl_ext.user_default.k_games import fills, track
from mathutils import Quaternion

sys.path.append(os.path.dirname(__file__))
from windowing import *  # noqa: E402, F403

ROAD, RED, WHITE = 1, 4, 5
# With a bend that's tighter than the width of the barriers.
BEND = [(50, -10), (50, 20), (30, 42), (6, 44), (3, 36), (0, 32), (-3, 36), (-6, 44), (-45, 40), (-48, -30), (0, -46)]


def look_at(x, y, distance):
    """Shows this place from above, with room for the sidebar."""
    region_3d = area("VIEW_3D").spaces.active.region_3d
    region_3d.view_perspective = "ORTHO"
    region_3d.view_rotation = Quaternion()
    region_3d.view_distance = distance
    region_3d.view_location = (x + distance / 5, y, 0)


def edges_near(shown, x, y, reach):
    """Whether any edge of the areas is this close, so that the pixel there can be a mix of two colors."""
    edges = shown.outlines().edges
    starts, ways = edges[:, 0], edges[:, 1] - edges[:, 0]
    along = ((np.array((x, y)) - starts) * ways).sum(1) / np.maximum((ways**2).sum(1), 1e-30)
    nearest = starts + np.clip(along, 0, 1)[:, None] * ways
    return np.hypot(*(nearest - (x, y)).T).min() < reach


def check_picture(name, x, y, distance, count=400):
    """Compares the screen with what the picture should be, at random places around this one."""
    space = area("VIEW_3D").spaces.active
    look_at(x, y, distance)
    space.overlay.show_overlays = space.show_gizmo = False
    yield 0.5
    pixels = screenshot(name.replace(" ", "_"))
    space.overlay.show_overlays = space.show_gizmo = True
    shown = track.fills(layer())
    left, bottom = pixel_of(x, y)
    size = pixel_of(x + 1, y)[0] - left
    wrong, seen = [], set()
    places = np.random.default_rng(1).uniform(-0.22 * distance, 0.22 * distance, (count, 2)) + (x, y)
    for place in places.tolist():
        if edges_near(shown, *place, 1.5 / size):
            continue
        number = shown.at(*place)
        expected = None if number is None else int(shown.colors[number])
        actual = color_at(pixels, *place)
        seen.add(expected)
        if (actual if isinstance(actual, int) else None) != expected:
            wrong.append((place, actual, expected))
    check(f"the screen shows the right colors: {name}", wrong[:3], [])
    check(f"all of them: {name}", seen >= {ROAD, RED, WHITE}, True)


def selected():
    return sorted(object.name for object in window().view_layer.objects if object.select_get())


def control_point(number):
    """Undo replaces the objects, so they have to be looked up every time."""
    return bpy.data.objects["Road"].data.splines[0].points[number].co.xy


def steps():
    yield 1.0
    view = area("VIEW_3D")
    space = view.spaces.active
    space.show_region_ui = True
    yield 0.5
    region(view, "UI").active_panel_category = "k-games"
    bpy.data.objects.remove(bpy.data.objects["Cube"])
    bpy.ops.ed.undo_push(message="Start")
    yield 0.5

    print("== A new track", flush=True)
    yield from click(in_sidebar(0.4, 82))
    check("the button adds a track", [(kept.name, kept.type) for kept in data().layers], [("Track Layer", "TRACK")])
    yield from check_picture("new track", 0, 0, 140)
    look_at(0, 0, 140)
    yield 0.3

    print("== Colors", flush=True)
    yield from click(in_sidebar(0.666, 380))
    yield from click(in_sidebar(0.5, 281))
    check("a button colors the road", (layer().road_color, color_at(screenshot("color"), 24, 24)), (2, 2))
    yield from press("Z", pixel_of(0, 60), ctrl=True)
    check("undo changes it back", (layer().road_color, color_at(screenshot("color"), 24, 24)), (ROAD, ROAD))

    print("== Selecting", flush=True)
    set_tool("k_games.shape_select")
    yield 0.3
    yield from click(pixel_of(10, 10))
    check("clicking inside the island selects it", selected(), ["Island"])
    yield from click(pixel_of(24, 24))
    check("clicking the road selects its curve", selected(), ["Road"])

    print("== Editing", flush=True)
    yield from press("TAB", pixel_of(0, 60))
    check("Tab opens the curve", (bpy.context.mode, bpy.context.view_layer.objects.active.name), ("EDIT_CURVE", "Road"))
    set_tool("builtin.select")
    yield 0.3
    start = tuple(control_point(2))
    check("the road isn't there yet", color_at(screenshot("before_drag"), 1, 45) == ROAD, False)
    event("MOUSEMOVE", "NOTHING", pixel_of(*start))
    yield 0.2
    event("LEFTMOUSE", "PRESS", pixel_of(*start))
    yield 0.1
    for step in range(1, 6):
        event("MOUSEMOVE", "NOTHING", pixel_of(start[0], start[1] + 2 * step))
        yield 0.1
    yield 0.3
    check("the picture follows while dragging", color_at(screenshot("while_dragging"), 1, 45), ROAD)
    event("LEFTMOUSE", "RELEASE", pixel_of(start[0], start[1] + 10))
    yield 0.4
    check("the point moved", control_point(2)[1] > start[1] + 7, True)
    yield from press("Z", pixel_of(0, 60), ctrl=True)
    check("undo moves it back", tuple(control_point(2)), start)
    check("undo stays in Edit Mode", bpy.context.mode, "EDIT_CURVE")
    yield from click(in_sidebar(0.4, 303))
    check("Done goes back to Object Mode", bpy.context.mode, "OBJECT")
    # In Object Mode, another button is at the same place.
    check("and changes nothing else", layer().barrier_color_1, RED)

    print("== Tight bends", flush=True)
    points = bpy.data.objects["Road"].data.splines[0].points
    points.add(len(BEND) - len(points))
    for point, place in zip(points, BEND):
        point.co = (*place, 0, 1)
    layer().barrier_width = 4
    layer().barrier_length = 6
    yield 0.4
    check("there's nothing to warn about", track.warnings(layer()), [])
    yield from check_picture("tight bend", 0, 0, 140)
    yield from check_picture("tight bend up close", 0, 36, 30)
    layer().barrier_width = 12
    yield 0.4
    yield from check_picture("very wide barriers", 0, 36, 60)
    layer().barrier_width = 1.5

    print("== Adding an island", flush=True)
    look_at(0, 0, 140)
    scene().cursor.location = (-34, 0, 0)
    yield 0.3
    yield from click(in_sidebar(0.4, 199))
    yield 0.5
    name = bpy.context.view_layer.objects.active.name
    check("the button makes an island", (bpy.context.mode, name), ("EDIT_CURVE", "Island.001"))
    pixels = screenshot("island")
    tool_now = window().workspace.tools.from_space_view3d_mode("EDIT_CURVE", create=False)
    check("the tool for selecting is active", tool_now.idname, "builtin.select")
    yield from press("TAB", pixel_of(0, 60))
    check("it fits into the road", track.warnings(layer()), [])
    shown = track.fills(layer())
    check("it's a hole in the road", (shown.at(-34, 0), color_at(pixels, -34, 6)), (None, ROAD))
    bpy.data.objects["Island.001"].location.x = -80
    yield 0.4
    check("outside of the road, there's a warning", track.warnings(layer()), ["Island.001: it's outside of the road"])
    screenshot("warning")


run(steps())
