"""Tests the paint tool, the sidebar tab and the Outliner in a real window, with simulated clicks and keys."""

import os
import sys
import tempfile
import time
import traceback

import bpy
import numpy as np
from bl_ext.user_default.k_games import cells, layers, picture
from bpy_extras.view3d_utils import location_3d_to_region_2d

START = time.time()
SCREENSHOTS = os.environ.get("K_GAMES_SCREENSHOTS") or tempfile.gettempdir()
# Far away from the camera, so that the cube in the middle isn't in the way when selecting.
FREE_CELL = (3, -4)

failures = []


def check(name, actual, expected):
    has_array = isinstance(actual, np.ndarray) or isinstance(expected, np.ndarray)
    is_ok = np.array_equal(actual, expected) if has_array else actual == expected
    print(f"{'ok  ' if is_ok else 'FAIL'} {name}" + ("" if is_ok else f": got {actual}, expected {expected}"), flush=True)
    if not is_ok:
        failures.append(name)


def window():
    return bpy.context.window_manager.windows[0]


def scene():
    return window().scene


def data():
    return scene().k_games


def layer():
    return data().active_layer


def tool():
    return bpy.context.window_manager.k_games_tool


def preferences():
    return bpy.context.preferences.addons["bl_ext.user_default.k_games"].preferences


def colors():
    return layer().read_cells()[: cells.cell_count(layer().size)].copy()


def drawn_cells():
    """How many cells the active layer really shows."""
    drawn = data().grease_pencil.layers[len(data().layers) - 1 - data().active]
    return 0 if drawn.hide else len(drawn.frames[0].drawing.strokes)


def cells_with(color):
    return np.nonzero(colors() == color)[0].tolist()


def number(cell):
    return int(cells.cell_numbers(*cell))


def area(kind):
    return max((area for area in window().screen.areas if area.type == kind), key=lambda area: area.height)


def region(area, kind="WINDOW"):
    return next(region for region in area.regions if region.type == kind)


def pixel(cell, offset=(0, 0)):
    """Where a cell is in the window. The offset is in units of the layer's scale."""
    q, r = cell
    scale = layer().scale
    point = (scale * (cells.SQRT3 * (q + r / 2) + offset[0]), scale * (1.5 * r + offset[1]), 0)
    view = area("VIEW_3D")
    x, y = location_3d_to_region_2d(region(view), view.spaces.active.region_3d, point)
    return region(view).x + x, region(view).y + y


def outliner_row(row):
    view = region(area("OUTLINER"))
    return view.x + 90, view.y + view.height - (row + 0.5) * 20 * bpy.context.preferences.system.ui_scale - 2


def event(kind, value, position, **modifiers):
    window().event_simulate(type=kind, value=value, x=int(position[0]), y=int(position[1]), **modifiers)


def drag(positions, end=("LEFTMOUSE", "RELEASE"), **modifiers):
    event("MOUSEMOVE", "NOTHING", positions[0])
    # Blender has to notice what's under the pointer first.
    yield 0.2
    event("LEFTMOUSE", "PRESS", positions[0], **modifiers)
    yield 0.05
    for position in positions[1:]:
        event("MOUSEMOVE", "NOTHING", position)
        yield 0.05
    event(*end, positions[-1])
    yield 0.05
    if end[0] != "LEFTMOUSE":
        event("LEFTMOUSE", "RELEASE", positions[-1])
    # Two clicks in a short time would be a double click.
    yield 0.4


def click(position, **modifiers):
    yield from drag([position], **modifiers)


def press(key, position, **modifiers):
    event("MOUSEMOVE", "NOTHING", position)
    yield 0.1
    event(key, "PRESS", position, **modifiers)
    yield 0.05
    # Without the modifiers, because otherwise, Blender thinks that those keys stay down.
    event(key, "RELEASE", position)
    yield 0.3


def type_number(position, digit):
    """Clicks a number field, which selects its value, and types a new one."""
    yield from click(position)
    window().event_simulate(type="NUMPAD_" + digit, value="PRESS", unicode=digit, x=int(position[0]), y=int(position[1]))
    yield 0.05
    event("NUMPAD_" + digit, "RELEASE", position)
    yield from press("RET", position)


def in_sidebar(x, y):
    """A place in the sidebar: x from 0 to 1, y in units from the top."""
    sidebar = region(area("VIEW_3D"), "UI")
    scale = bpy.context.preferences.system.ui_scale
    return sidebar.x + sidebar.width * x, sidebar.y + sidebar.height - y * scale


def screenshot(name):
    """The pixels of the whole window, by row from the bottom and column."""
    path = os.path.join(SCREENSHOTS, name + ".png")
    with bpy.context.temp_override(window=window()):
        bpy.ops.screen.screenshot(filepath=path)
    image = bpy.data.images.load(path)
    image.colorspace_settings.name = "Non-Color"
    width, height = image.size
    pixels = np.empty(width * height * image.channels, np.float32)
    image.pixels.foreach_get(pixels)
    bpy.data.images.remove(image)
    pixels = np.rint(pixels.reshape(height, width, -1)[..., :3] * 255).astype(int)
    if pixels.mean() < 1:
        raise RuntimeError("Blender couldn't read what's in its window, so this says nothing about the add-on. Try again.")
    return pixels


def edges_of(cell):
    """The two ends of each of the six edges of a cell, in pixels of the window."""
    q, r = cell
    center = np.array((cells.SQRT3 * (q + r / 2), 1.5 * r))
    edges = cells.outline(np.array([number(cell)]), layer().size)
    return np.array([[pixel(cell, end - center) for end in edge] for edge in edges])


def has_color(pixels, color):
    return np.abs(pixels - np.multiply(color, 255)).max(-1) < 3


def highlighted_edges(cell, pixels):
    """How many of the six edges of a cell have a line in the color of the cell highlight."""
    middles = edges_of(cell).mean(1).astype(int)
    color = preferences().cell_highlight_color
    return sum(bool(has_color(pixels[y - 3 : y + 4, x - 3 : x + 4], color).any()) for x, y in middles)


def distance_to_edges(cell, shape):
    """How far each pixel of the window is outside of a cell, or inside if it's negative."""
    y, x = np.indices(shape) + 0.5
    edges = edges_of(cell)
    middle = edges.mean((0, 1))
    distances = []
    for start, end in edges:
        across = np.array((end[1] - start[1], start[0] - end[0])) / np.linalg.norm(end - start)
        across *= np.sign(across @ (start - middle))
        distances.append((x - start[0]) * across[0] + (y - start[1]) * across[1])
    return np.max(distances, 0)


def set_tool(name):
    view = area("VIEW_3D")
    with bpy.context.temp_override(window=window(), area=view, region=region(view)):
        bpy.ops.wm.tool_set_by_id(name=name)


def active_tools():
    """The tools for Object Mode of all workspaces that have one."""
    tools = [workspace.tools.from_space_view3d_mode("OBJECT", create=False) for workspace in bpy.data.workspaces]
    return {tool.idname for tool in tools if tool}


def outliner_filters():
    spaces = [space for screen in bpy.data.screens for area in screen.areas for space in area.spaces]
    return {space.filter_state for space in spaces if space.type == "OUTLINER"}


def selected():
    return sorted(object.name for object in window().view_layer.objects if object.select_get())


def active():
    return getattr(window().view_layer.objects.active, "name", None)


def steps():
    yield 1.0
    # A taller Outliner, because all rows have to be visible.
    area("PROPERTIES").type = "OUTLINER"
    view = area("VIEW_3D")
    space = view.spaces.active
    space.show_region_ui = True
    yield 0.5
    region(view, "UI").active_panel_category = "k-games"
    yield 0.5

    pixel_of_nothing = region(view).x + 300, region(view).y + 100

    print("== Layers", flush=True)
    screenshot("1_before")
    shading = (space.shading.type, space.shading.light, space.shading.color_type)
    yield from click(in_sidebar(0.4, 43))
    check("the button adds a layer", len(data().layers), 1)
    check("that doesn't change the viewport", (space.shading.type, space.shading.light, space.shading.color_type), shading)
    yield from press("Z", pixel_of_nothing, ctrl=True)
    check("undo removes it", (len(data().layers), len(bpy.data.grease_pencils)), (0, 0))
    yield from press("Z", pixel_of_nothing, ctrl=True, shift=True)
    check("redo brings it back", (len(data().layers), data().object in scene().objects[:]), (1, True))
    yield from click(in_sidebar(0.838, 43))
    screenshot("1_menu")
    yield from click(in_sidebar(0.95, 65))
    check("+ opens a menu, which adds another one", [layer.name for layer in data().layers], ["Hex Layer 2", "Hex Layer"])
    yield from click(in_sidebar(0.4, 67))
    check("clicking a layer makes it active", data().active, 1)
    yield from click(in_sidebar(0.838, 107))
    check("the arrow moves it up", ([layer.name for layer in data().layers], data().active), (["Hex Layer", "Hex Layer 2"], 0))
    yield from click(in_sidebar(0.638, 67))
    yield from click(in_sidebar(0.71, 67))
    check("the eye and the lock work", [(layer.visible, layer.locked) for layer in data().layers], [(True, False), (False, True)])
    check("and don't make another layer active", data().active, 0)
    yield 0.3
    screenshot("1_layers")
    yield from click(in_sidebar(0.838, 81))
    check("duplicating works", (len(data().layers), layer().name, data().active), (3, "Hex Layer 3", 0))
    yield from click(in_sidebar(0.838, 62))
    yield from click(in_sidebar(0.4, 67))
    yield from click(in_sidebar(0.838, 62))
    check("- removes the active one", ([layer.name for layer in data().layers], data().active), (["Hex Layer"], 0))

    print("== Sidebar", flush=True)
    layers.set_cells(scene(), layer(), np.zeros(271, int))
    bpy.ops.ed.undo_push(message="Fill the layer")
    yield from type_number(in_sidebar(0.4, 199), "5")
    check("typing a size resizes the grid", (layer().size, drawn_cells()), (5, 61))
    yield from press("Z", pixel(FREE_CELL), ctrl=True)
    check("undo resizes it back", (layer().size, drawn_cells()), (10, 271))
    before = colors()
    yield from type_number(in_sidebar(0.4, 219), "2")
    check("typing a scale changes it", layer().scale, 2)
    check("the colors stay the same", colors(), before)
    layer().scale = 1
    yield from click(in_sidebar(0.7, 241))
    check("clicking Erase changes the mode", tool().mode, "ERASE")
    yield from click(in_sidebar(0.4, 241))
    check("clicking Brush changes it back", tool().mode, "BRUSH")
    yield from click(in_sidebar(0.51, 341))
    check("clicking a color selects it", tool().color, 2)
    yield from click(in_sidebar(0.838, 341))
    check("+ adds a color and selects it", (len(data().palette), tool().color), (5, 4))
    yield from click(in_sidebar(0.838, 361))
    check("- removes it", (len(data().palette), tool().color), (4, 3))
    screenshot("2_sidebar")

    print("== Selecting", flush=True)
    set_tool("builtin.select")
    window().view_layer.objects.active = bpy.data.objects["Cube"]
    yield from click(pixel(FREE_CELL))
    check("clicking a cell selects nothing", selected(), [])
    yield from press("A", pixel(FREE_CELL))
    check("A selects everything else", selected(), ["Camera", "Cube", "Light"])
    yield from press("TAB", pixel(FREE_CELL))
    check("Tab edits the cube, not the picture", (bpy.data.objects["Cube"].mode, data().object.mode), ("EDIT", "OBJECT"))
    screenshot("2_edit_mode")
    # A line above it says to switch to Object Mode, so the field is lower.
    yield from type_number(in_sidebar(0.4, 223), "5")
    check("typing a size in Edit Mode doesn't work", layer().size, 10)
    yield from press("TAB", pixel(FREE_CELL))
    filters = {space.filter_state for area in window().screen.areas for space in area.spaces if space.type == "OUTLINER"}
    check("the Outliner leaves out the picture", filters, {"SELECTABLE"})
    yield from click(outliner_row(3))
    check("the Outliner still selects the cube", selected(), ["Cube"])
    yield from click(outliner_row(5))
    check("there's nothing where the picture would be", "k-games" in selected() or active() == "k-games", False)
    area("OUTLINER").spaces.active.filter_state = "ALL"
    area("OUTLINER").tag_redraw()
    yield 0.4
    yield from click(outliner_row(5))
    check("without the filter, the picture doesn't get selected", "k-games" in selected() or active() == "k-games", False)
    screenshot("2_outliner")
    deleted = data().object.session_uid
    yield from press("DEL", outliner_row(5))
    yield 0.3
    is_new = data().object.session_uid != deleted
    check("deleting it in the Outliner makes a new one", (is_new, data().object in scene().objects[:]), (True, True))
    area("OUTLINER").spaces.active.filter_state = "SELECTABLE"
    print("== Brush", flush=True)
    set_tool("k_games.hex_paint")
    yield 0.3
    tool().color = 1
    yield from click(pixel((2, -3)))
    check("a click paints one cell", cells_with(1), [number((2, -3))])
    check("painting selects nothing", selected(), [])
    start, end = (-2, -2), (5, -5)
    tool().color = 2
    line = sorted(cells.cell_numbers(*cells.line(start, end).T).tolist())
    yield from drag([pixel(start), pixel(end)])
    check("a fast stroke has no gaps", cells_with(2), line)
    before = colors()
    tool().color = 3
    yield from drag([pixel((0, -5)), pixel((3, -5)), pixel((3, -3)), pixel((0, -2))])
    after = colors()
    check("a stroke with corners paints", len(cells_with(3)) >= 9, True)
    yield from press("Z", pixel(FREE_CELL), ctrl=True)
    check("undo removes the whole stroke", colors(), before)
    check("undo keeps the selected color", tool().color, 3)
    yield from press("Z", pixel(FREE_CELL), ctrl=True, shift=True)
    check("redo brings the stroke back", colors(), after)
    yield from drag([pixel((-3, 0)), pixel((-3, -3))], end=("ESC", "PRESS"))
    check("Esc cancels the stroke", colors(), after)
    yield from press("RIGHT_BRACKET", pixel(FREE_CELL))
    check("] makes the brush bigger", tool().brush_size, 2)
    tool().color = 1
    yield from click(pixel((4, -4)))
    circle = cells.numbers_inside(cells.brush((4, -4), 2), layer().size)
    check("brush size 2 paints seven cells", (len(circle), set(colors()[circle].tolist())), (7, {1}))
    yield from press("LEFT_BRACKET", pixel(FREE_CELL))
    check("[ makes it smaller", tool().brush_size, 1)

    print("== Erase", flush=True)
    before = colors()
    tool().mode = "ERASE"
    line = cells.cell_numbers(*cells.line((-4, 3), (2, 3)).T)
    yield from drag([pixel((-4, 3)), pixel((2, 3))])
    wanted = before.copy()
    wanted[line] = -1
    check("a stroke makes cells empty", colors(), wanted)
    check("they aren't drawn anymore", drawn_cells(), (wanted >= 0).sum())
    screenshot("3_erased")
    yield from press("Z", pixel(FREE_CELL), ctrl=True)
    check("undo brings them back", (np.array_equal(colors(), before), drawn_cells()), (True, 271))
    tool().mode = "BRUSH"

    print("== Bar at the top", flush=True)
    sidebar = region(view, "UI")
    mode_buttons = np.s_[sidebar.y : sidebar.y + sidebar.height, sidebar.x : sidebar.x + sidebar.width // 2]
    before = screenshot("3_brush")[mode_buttons]
    bar = region(view, "TOOL_HEADER")
    yield from click((bar.x + 165 * bpy.context.preferences.system.ui_scale, bar.y + bar.height / 2))
    check("clicking Fill changes the mode", tool().mode, "FILL")
    check("the sidebar shows it", np.array_equal(screenshot("3_fill")[mode_buttons], before), False)
    tool().mode = "BRUSH"
    yield 0.3
    check("a script's change shows up too", np.array_equal(screenshot("3_brush")[mode_buttons], before), True)

    print("== Cell highlight", flush=True)
    check("it's on at first", preferences().cell_highlight, True)
    # In the sky, because Blender also changes the border of the area that has the pointer.
    viewport = region(view)
    sky = viewport.x + viewport.width * 0.4, viewport.y + viewport.height * 0.85
    event("MOUSEMOVE", "NOTHING", sky)
    yield 0.4
    without = screenshot("3_no_highlight")
    check("there's no highlight without the pointer", highlighted_edges(FREE_CELL, without), 0)
    distance = np.abs(distance_to_edges(FREE_CELL, without.shape[:2]))
    # The sidebar shows the settings, so it changes too.
    distance = distance[:, : sidebar.x]
    for color, thickness in (((1, 1, 1), 3), ((1, 0, 1), 12)):
        preferences().cell_highlight_color, preferences().cell_highlight_thickness = color, thickness
        event("MOUSEMOVE", "NOTHING", pixel(FREE_CELL))
        yield 0.4
        pixels = screenshot(f"3_highlight_{thickness}")[:, : sidebar.x]
        half = thickness * bpy.context.preferences.system.ui_scale / 2
        # At the sides of the line, one pixel is a mix, and everything can be off by half a pixel.
        inside, outside = distance < half - 1.5, distance > half + 1.5
        missing = (~has_color(pixels[inside], color)).sum()
        check(f"thickness {thickness}: the line is there, also at the corners", missing, 0)
        is_changed = (pixels != without[:, : sidebar.x]).any(-1)
        check(f"thickness {thickness}: nothing else is", is_changed[outside].sum(), 0)
    # Closes all other panels, because there isn't enough room for this one.
    yield from click(in_sidebar(0.4, 455), ctrl=True)
    screenshot("3_highlights_panel")
    yield from type_number(in_sidebar(0.4, 157), "7")
    check("typing a thickness changes it", preferences().cell_highlight_thickness, 7)
    preferences().property_unset("cell_highlight_color")
    preferences().property_unset("cell_highlight_thickness")
    for is_on, edges in ((False, 0), (True, 6)):
        yield from click(in_sidebar(0.08, 119))
        check(f"clicking the checkbox turns it {'on' if is_on else 'off'}", preferences().cell_highlight, is_on)
        event("MOUSEMOVE", "NOTHING", pixel(FREE_CELL))
        yield 0.4
        pixels = screenshot(f"3_highlight_{'on' if is_on else 'off'}")
        check(f"then {edges} edges of the cell have a line", highlighted_edges(FREE_CELL, pixels), edges)

    print("== Grid highlight", flush=True)
    in_viewport = np.s_[viewport.y : viewport.y + viewport.height, viewport.x : sidebar.x]
    check("it's on at first", preferences().grid_highlight, True)
    yield from click(in_sidebar(0.08, 181))
    check("clicking the checkbox turns it off", preferences().grid_highlight, False)
    event("MOUSEMOVE", "NOTHING", sky)
    yield 0.4
    without = screenshot("3_grid_off")
    distance = distance_to_edges(FREE_CELL, without.shape[:2])
    top_of_cube = [
        np.add(location_3d_to_region_2d(viewport, space.region_3d, (x, y, 1)), (viewport.x, viewport.y)).astype(int)
        for x in np.linspace(-0.8, 0.8, 9)
        for y in np.linspace(-0.8, 0.8, 9)
    ]
    yield from click(in_sidebar(0.08, 181))
    check("clicking it again turns it back on", preferences().grid_highlight, True)
    for color, thickness in (((0, 0, 0), 3), ((0.2, 0.5, 0.8), 12)):
        preferences().grid_highlight_color, preferences().grid_highlight_thickness = color, thickness
        event("MOUSEMOVE", "NOTHING", sky)
        yield 0.4
        pixels = screenshot(f"3_grid_{thickness}")
        half = thickness * bpy.context.preferences.system.ui_scale / 2
        missing = (~has_color(pixels[np.abs(distance) < half - 1.5], color)).sum()
        check(f"thickness {thickness}: the lines are there, also at the corners", missing, 0)
        is_changed = (pixels != without).any(-1)
        check(f"thickness {thickness}: the inside of a cell isn't", is_changed[distance < -half - 1.5].sum(), 0)
        check(f"thickness {thickness}: an object covers them", sum(is_changed[y, x] for x, y in top_of_cube), 0)
    space.overlay.show_overlays = False
    yield 0.4
    count = has_color(screenshot("3_grid_no_overlays")[in_viewport], color).sum()
    check("they're gone without overlays", count, 0)
    space.overlay.show_overlays = True
    layer().visible = False
    yield 0.4
    count = has_color(screenshot("3_grid_hidden")[in_viewport], color).sum()
    check("they're gone while the layer is hidden", count, 0)
    layer().visible = True
    # From here, the ground is only a line. An error while drawing would make the whole test fail.
    view_before = space.region_3d.view_matrix.copy(), space.region_3d.view_perspective
    space.region_3d.view_perspective = "ORTHO"
    space.region_3d.view_rotation = (0.5**0.5, 0.5**0.5, 0, 0)
    yield 0.4
    count = has_color(screenshot("3_grid_side")[in_viewport], color).sum()
    check("exactly from the side, they don't cover anything", count, 0)
    space.region_3d.view_matrix, space.region_3d.view_perspective = view_before
    yield 0.3
    yield from type_number(in_sidebar(0.4, 220), "7")
    check("typing a thickness changes it", preferences().grid_highlight_thickness, 7)
    preferences().property_unset("grid_highlight_color")
    preferences().property_unset("grid_highlight_thickness")

    print("== Pick and fill", flush=True)
    tool().color = 0
    yield from click(pixel((2, -3)), ctrl=True)
    check("Ctrl-click picks a color", tool().color, colors()[number((2, -3))])
    before = colors()
    tool().mode, tool().color = "PICK", 0
    yield from click(pixel((4, -4)))
    check("Pick picks a color and goes back to the brush", (tool().color, tool().mode), (1, "BRUSH"))
    check("picking paints nothing", colors(), before)
    tool().mode, tool().color = "FILL", 3
    wanted = colors()
    wanted[cells.connected(wanted, number((-3, 1)), layer().size)] = 3
    event("MOUSEMOVE", "NOTHING", pixel((-3, 1)))
    yield 0.3
    screenshot("4_fill_highlight")
    yield from click(pixel((-3, 1)))
    check("fill paints the connected area", colors(), wanted)
    yield from press("Z", pixel(FREE_CELL), ctrl=True)
    check("undo removes the fill", colors(), before)
    tool().mode = "BRUSH"

    print("== Painting on a smaller grid", flush=True)
    layer().size = 3
    yield 0.3
    tool().brush_size, tool().color = 6, 3
    yield from click(pixel((0, -1)))
    check("all visible cells are painted", set(colors().tolist()), {3})
    layer().size = 10
    check("the hidden ones aren't", colors()[cells.cell_count(3) :], before[cells.cell_count(3) :])
    tool().brush_size = 1

    print("== Scale", flush=True)
    # These two are at the same place, where nothing covers them.
    for scale, cell in ((2, (1, -2)), (0.5, (4, -8))):
        layer().scale = scale
        yield 0.3
        event("MOUSEMOVE", "NOTHING", pixel(cell))
        yield 0.4
        pixels = screenshot(f"5_scale_{scale}")
        check(f"scale {scale}: the highlight is around the cell under the pointer", highlighted_edges(cell, pixels), 6)
        before = colors()
        tool().color = 1 if before[number(cell)] == 2 else 2
        yield from click(pixel(cell))
        check(f"scale {scale}: a click paints only that cell", np.nonzero(colors() != before)[0], [number(cell)])
    layer().scale = 1

    print("== Hidden and locked layers", flush=True)
    for name, value in (("visible", False), ("locked", True)):
        before = colors()
        tool().color = (before[number(FREE_CELL)] + 1) % 4
        setattr(layer(), name, value)
        yield 0.3
        yield from click(pixel(FREE_CELL))
        check(f"a layer with {name} = {value} can't be painted", colors(), before)
        event("MOUSEMOVE", "NOTHING", pixel(FREE_CELL))
        yield 0.3
        check("it has no cell highlight", highlighted_edges(FREE_CELL, screenshot(f"5_{name}")), 0)
        setattr(layer(), name, not value)

    print("== Two layers", flush=True)
    below = colors()
    layers.add(scene(), "HEX")
    layer().size, layer().scale = 5, 1.3
    yield 0.3
    tool().color = 1
    yield from click(pixel((1, -2)))
    check("a click paints only the active layer", (cells_with(1), layer().size), ([number((1, -2))], 5))
    check("not the one below", np.array_equal(data().layers[1].read_cells()[:271], below), True)
    space.overlay.show_overlays = False
    event("MOUSEMOVE", "NOTHING", sky)
    yield 0.4
    pixels = screenshot("5_two_layers")
    x, y = pixel((1, -2))
    check("it's visible above the layer below", pixels[int(y), int(x)], data().palette[1].rgb)
    space.overlay.show_overlays = True
    layers.remove(scene())
    print("== Copied scenes", flush=True)
    first = scene()
    for kind in ("EMPTY", "LINK_COPY", "FULL_COPY"):
        with bpy.context.temp_override(window=window()):
            bpy.ops.scene.new(type=kind)
        yield 0.4
        copy = scene()
        shared = picture._datablocks(copy.k_games) & picture._datablocks(first.k_games)
        check(f"{kind}: the copy has its own picture", (len(shared), data().object in copy.objects[:]), (0, True))
        check(f"{kind}: with the same colors", colors(), before)
        window().scene = first
        yield 0.2
        bpy.data.scenes.remove(copy)

    print("== Exact colors on the screen", flush=True)
    bpy.data.objects["Cube"].hide_set(True)
    for color, rgb in zip(data().palette, ((200, 30, 90), (12, 180, 240), (255, 128, 0), (3, 5, 9))):
        color.rgb = rgb
    layer().size = 5
    layers.set_cells(scene(), layer(), np.arange(len(layer().read_cells())) % 4)
    # Nothing may cover the cells.
    space.overlay.show_overlays = space.show_gizmo = space.show_region_ui = False
    event("MOUSEMOVE", "NOTHING", outliner_row(12))
    for mode in ("SOLID", "MATERIAL", "RENDERED"):
        space.shading.type = mode
        yield 3.0
        pixels = screenshot(f"6_{mode.lower()}")
        wrong = 0
        for i, cell in enumerate(cells.coordinates(4)):
            x, y = pixel(cell)
            wrong += not np.array_equal(pixels[int(y), int(x)], data().palette[i % 4].rgb)
        check(f"all colors are exact in {mode}", wrong, 0)
    space.show_region_ui = True
    scene().view_settings.view_transform = "AgX"
    yield 0.5
    screenshot("7_warning")

    print("== Turning the add-on off in Edit Mode", flush=True)
    space.shading.type = "SOLID"
    space.overlay.show_overlays = True
    bpy.data.objects["Cube"].hide_set(False)
    window().view_layer.objects.active = bpy.data.objects["Cube"]
    # An error while drawing the cell highlight would make the whole test fail.
    places = [pixel(cell) for cell in ((0, -3), (1, -3), (2, -3), (3, -3))]
    set_tool("k_games.hex_paint")
    yield from press("TAB", places[0])
    check("the cube is in Edit Mode", bpy.data.objects["Cube"].mode, "EDIT")
    bpy.ops.preferences.addon_disable(module="bl_ext.user_default.k_games")
    yield from press("TAB", places[0])
    check("back in Object Mode, Hex Paint isn't active", active_tools(), {"builtin.select_box"})
    for place in places:
        event("MOUSEMOVE", "NOTHING", place)
        yield 0.1
    bpy.ops.preferences.addon_enable(module="bl_ext.user_default.k_games")
    yield 0.3
    check("turning it on again brings back the filter of the Outliners", outliner_filters(), {"SELECTABLE"})

    print("== Uninstalling", flush=True)
    layout = window().workspace
    window().workspace = bpy.data.workspaces["Shading"]
    yield 0.5
    set_tool("k_games.hex_paint")
    window().workspace = layout
    yield 0.5
    set_tool("k_games.hex_paint")
    event("MOUSEMOVE", "NOTHING", places[0])
    yield 0.2
    repositories = [repository.module for repository in bpy.context.preferences.extensions.repos]
    bpy.ops.extensions.package_uninstall(repo_index=repositories.index("user_default"), pkg_id="k_games")
    yield 0.5
    folder = os.path.join(bpy.utils.user_resource("EXTENSIONS"), "user_default", "k_games")
    check("the add-on is gone", (hasattr(bpy.types.Scene, "k_games"), os.path.exists(folder)), (False, False))
    check("Hex Paint isn't active in any workspace", active_tools(), {"builtin.select_box"})
    check("the Outliners show everything again", outliner_filters(), {"ALL"})
    for workspace in (layout, bpy.data.workspaces["Shading"]):
        window().workspace = workspace
        yield 0.5
        for place in places:
            event("MOUSEMOVE", "NOTHING", place)
            yield 0.1
    screenshot("8_uninstalled")


def tick(generator=steps()):
    try:
        if time.time() - START > 100:
            raise TimeoutError("The window tests took too long.")
        return next(generator)
    except StopIteration:
        pass
    except Exception:
        traceback.print_exc()
        failures.append("exception")
    print("ALL PASSED" if not failures else f"{len(failures)} FAILED", flush=True)
    sys.stdout.flush()
    bpy.ops.wm.quit_blender()


bpy.context.preferences.view.show_splash = False
bpy.app.timers.register(tick, first_interval=1.0)
