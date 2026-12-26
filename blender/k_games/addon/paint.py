"""The Hex Paint tool: finds the cells under the pointer, highlights them, and paints them."""

import bpy
import gpu
import numpy as np
from bpy.props import BoolProperty, IntProperty
from bpy_extras.view3d_utils import region_2d_to_origin_3d, region_2d_to_vector_3d
from gpu_extras.batch import batch_for_shader

from . import cells, data, layers, ui

# Near the horizon, the pointer can be very far away from the grid. That counts as not pointing at anything.
# Like all lengths in cells.py, this is in units of the grid's scale.
REACH = 4 * data.MAX_SIZE


def ground_under(region, region_3d, x, y):
    """The place at z = 0 that's under a point of the viewport, or None if there isn't one."""
    origin = region_2d_to_origin_3d(region, region_3d, (x, y))
    direction = region_2d_to_vector_3d(region, region_3d, (x, y))
    if abs(direction.z) < 1e-6:
        return None
    steps = -origin.z / direction.z
    if region_3d.is_perspective and steps <= 0:
        return None
    return (origin + direction * steps).xy


def cell_under(region, region_3d, scale, x, y):
    """The (q, r) of the cell under a point of the viewport, even outside of the grid, or None."""
    place = ground_under(region, region_3d, x, y)
    if place is None or max(abs(place.x), abs(place.y)) > REACH * scale:
        return None
    return cells.cell_at(place.x / scale, place.y / scale)


_filled = (None, None, np.zeros(0, np.int64))


def _connected(layer, number):
    """Like cells.connected(), but remembers the last area, because the highlight needs it for every mouse move."""
    global _filled
    size, stored, area = _filled
    if size != layer.size or stored != layer.cells or number not in area:
        area = cells.connected(layer.read_cells(), number, layer.size)
        _filled = (layer.size, layer.cells, area)
    return area


def target(layer, tool, cell):
    """The numbers of the cells that a click on a cell is about."""
    if tool.has_brush:
        return cells.numbers_inside(cells.brush(cell, tool.brush_size), layer.size)
    numbers = cells.numbers_inside(cell, layer.size)
    if tool.mode == "FILL" and len(numbers):
        return _connected(layer, numbers[0])
    return numbers


class KGAMES_OT_paint(bpy.types.Operator):
    bl_idname = "k_games.paint"
    bl_label = "Hex Paint"
    bl_description = "Paint the cells of the active hex layer"
    bl_options = {"UNDO"}

    pick: BoolProperty(
        name="Pick Color",
        description="Pick up the color of the cell instead of painting",
        options={"SKIP_SAVE"},
    )

    @classmethod
    def poll(cls, context):
        return ui.can_change(context) and context.region_data is not None

    def invoke(self, context, event):
        scene_data = context.scene.k_games
        tool = context.window_manager.k_games_tool
        problem = self.problem(context)
        if problem:
            self.report({"INFO"}, problem)
            return {"CANCELLED"}

        layer = scene_data.active_layer
        cell = self.cell_under_pointer(context, event)
        if self.pick or tool.mode == "PICK":
            return self.pick_color(context, cell)
        self.color = data.EMPTY if tool.mode == "ERASE" else tool.color_in(scene_data.palette)
        if tool.mode == "FILL":
            numbers = target(layer, tool, cell) if cell is not None else ()
            changed = len(numbers) and layers.paint(context.scene, layer, numbers, self.color)
            return {"FINISHED"} if changed else {"CANCELLED"}

        self.before = layer.cells
        self.last_cell = None
        self.stroke_to(context, cell)
        context.window_manager.modal_handler_add(self)
        return {"RUNNING_MODAL"}

    def modal(self, context, event):
        layer = context.scene.k_games.active_layer
        if event.type in {"MOUSEMOVE", "INBETWEEN_MOUSEMOVE"}:
            self.stroke_to(context, self.cell_under_pointer(context, event))
        elif event.type == "LEFTMOUSE" and event.value == "RELEASE":
            # Only a finished operator makes an undo step, so a stroke that changed nothing doesn't.
            return {"FINISHED"} if layer.cells != self.before else {"CANCELLED"}
        elif event.type in {"ESC", "RIGHTMOUSE"} and event.value == "PRESS":
            layer.cells = self.before
            layers.set_cells(context.scene, layer, layer.read_cells())
            return {"CANCELLED"}
        return {"RUNNING_MODAL"}

    def problem(self, context):
        """Why painting isn't possible right now, or None."""
        layer = context.scene.k_games.active_layer
        if layer is None or layer.type != "HEX":
            return "Add or choose a hex layer in the k-games tab of the sidebar (N)"
        if context.scene.k_games.layer_in(context.space_data, "HEX") is None:
            return "The layer is hidden"
        return "The layer is locked" if layer.locked else None

    def cell_under_pointer(self, context, event):
        x, y = event.mouse_region_x, event.mouse_region_y
        return cell_under(context.region, context.region_data, context.scene.k_games.active_layer.scale, x, y)

    def stroke_to(self, context, cell):
        """Paints everything from the last position to this one, because a fast pointer skips cells."""
        if cell is not None:
            layer = context.scene.k_games.active_layer
            brush_size = context.window_manager.k_games_tool.brush_size
            path = cells.line(cell if self.last_cell is None else self.last_cell, cell)
            path = path[cells.distance(path[:, 0], path[:, 1]) < layer.size + brush_size]
            numbers = cells.numbers_inside(cells.brush(path, brush_size), layer.size)
            if len(numbers):
                layers.paint(context.scene, layer, numbers, self.color)
        self.last_cell = cell

    def pick_color(self, context, cell):
        layer = context.scene.k_games.active_layer
        tool = context.window_manager.k_games_tool
        numbers = cells.numbers_inside(cell, layer.size) if cell is not None else ()
        color = layer.read_cells()[numbers[0]] if len(numbers) else data.EMPTY
        if color != data.EMPTY:
            tool.color = color
            if tool.mode == "PICK":
                tool.mode = "BRUSH"
        # The tool's settings aren't part of undo, so this mustn't make an undo step.
        return {"CANCELLED"}


class KGAMES_OT_resize_brush(bpy.types.Operator):
    bl_idname = "k_games.resize_brush"
    bl_label = "Resize Hex Brush"
    bl_description = "Make the brush of the Hex Paint tool bigger or smaller"
    bl_options = {"INTERNAL"}

    step: IntProperty(default=1)

    def execute(self, context):
        context.window_manager.k_games_tool.brush_size += self.step
        return {"FINISHED"}

# A ribbon along an edge has four points at each end, from one side to the other. The outer ones are transparent,
# which makes the sides smooth. Between them are three strips of two triangles.
RIBBON_ALPHA = np.array((0, 1, 1, 0))
RIBBON_TRIANGLES = np.array([corners for i in range(3) for corners in ((i, i + 4, i + 5), (i, i + 5, i + 1))])
# How far a sharp corner can stick out, in units of half the thickness.
MAX_MITER = 4


def ribbons(edges, following, thickness):
    """The points of a ribbon along each edge: (edges, 2, 4, 2). They meet at the corners without gaps.

    The edges are pairs of points in pixels, and following is what cells.next_edges() returns.
    """
    along = edges[:, 1] - edges[:, 0]
    along /= np.maximum(np.linalg.norm(along, axis=1), 1e-9)[:, None]
    sideways = np.stack([along[:, 1], -along[:, 0]], 1)
    both = sideways + sideways[following]
    miter_at_end = both / np.maximum((both**2).sum(1) / 2, 2 / MAX_MITER**2)[:, None]
    miter_at_start = np.empty_like(miter_at_end)
    miter_at_start[following] = miter_at_end
    miters = np.stack([miter_at_start, miter_at_end], 1)
    half = max(thickness, 1) / 2
    offsets = np.array((-half - 0.5, -half + 0.5, half - 0.5, half + 0.5))
    return edges[:, :, None] + miters[:, :, None] * offsets[:, None]


def draw_cell_highlight(context, xy):
    """Draws a line around the cells that a click would paint. xy is in pixels of the window."""
    preferences = data.preferences()
    if not preferences.cell_highlight:
        return
    region, region_3d = context.region, context.region_data
    if region_3d is None or region.type != "WINDOW":
        return
    layer = context.scene.k_games.layer_in(context.space_data, "HEX")
    if layer is None or layer.locked:
        return
    cell = cell_under(region, region_3d, layer.scale, xy[0] - region.x, xy[1] - region.y)
    if cell is None:
        return
    numbers = target(layer, context.window_manager.k_games_tool, cell)
    if not len(numbers):
        return

    outline = cells.outline(numbers, layer.size)
    points = np.zeros((len(outline), 2, 4))
    points[..., :2] = outline * layer.scale
    points[..., 3] = 1
    points = points @ np.array(region_3d.perspective_matrix).T
    depth = points[..., 3:]
    edges = (points[..., :2] / np.maximum(depth, 1e-6) + 1) / 2 * (region.width, region.height)
    edges += (region.x, region.y)

    thickness = preferences.cell_highlight_thickness * context.preferences.system.ui_scale
    ribbon = ribbons(edges, cells.next_edges(outline), thickness)
    ribbon = ribbon[(depth > 1e-6).all((1, 2))]  # The others are behind the view.
    positions = np.zeros((ribbon.size // 2, 3), np.float32)
    positions[:, :2] = ribbon.reshape(-1, 2)
    colors = np.empty((len(positions), 4), np.float32)
    colors[:, :3] = preferences.cell_highlight_color
    colors[:, 3] = np.tile(RIBBON_ALPHA, len(positions) // 4)
    triangles = (8 * np.arange(len(ribbon))[:, None, None] + RIBBON_TRIANGLES).reshape(-1, 3).astype(np.int32)

    shader = gpu.shader.from_builtin("SMOOTH_COLOR")
    batch = batch_for_shader(shader, "TRIS", {"pos": positions, "color": colors}, indices=triangles)
    gpu.state.blend_set("ALPHA")
    batch.draw(shader)
    gpu.state.blend_set("NONE")


class HexPaintTool(bpy.types.WorkSpaceTool):
    bl_space_type = "VIEW_3D"
    bl_context_mode = "OBJECT"
    bl_idname = "k_games.hex_paint"
    bl_label = "Hex Paint"
    bl_description = (
        "Paint the cells of the active hex layer.\n"
        "\u2022 Ctrl-click picks up the color of a cell.\n"
        "\u2022 [ and ] change the size of the brush"
    )
    bl_icon = "brush.sculpt.paint"
    bl_cursor = "PAINT_CROSS"
    bl_keymap = (
        ("k_games.paint", {"type": "LEFTMOUSE", "value": "PRESS"}, None),
        ("k_games.paint", {"type": "LEFTMOUSE", "value": "PRESS", "ctrl": True}, {"properties": [("pick", True)]}),
        (
            "k_games.resize_brush",
            {"type": "LEFT_BRACKET", "value": "PRESS", "repeat": True},
            {"properties": [("step", -1)]},
        ),
        (
            "k_games.resize_brush",
            {"type": "RIGHT_BRACKET", "value": "PRESS", "repeat": True},
            {"properties": [("step", 1)]},
        ),
    )

    def draw_settings(context, layout, _tool):
        ui.draw_tool_settings(context, layout)

    def draw_cursor(context, _tool, xy):
        draw_cell_highlight(context, xy)


def put_tool_away():
    """Goes back to Blender's own tool wherever Hex Paint is active.

    Otherwise, it stays active without the add-on, and Blender keeps calling its draw_cursor().
    """
    default = "builtin.select_box"
    workspaces = set()
    for workspace in bpy.data.workspaces:
        tool = workspace.tools.from_space_view3d_mode(HexPaintTool.bl_context_mode, create=False)
        if tool and tool.idname == HexPaintTool.bl_idname:
            # Only the name matters, because Blender sets up the rest when somebody opens the workspace or enters the
            # mode. But it crashes if one of the other strings is missing.
            strings = ("keymap", "gizmo_group", "data_block", "operator", "idname_fallback", "keymap_fallback")
            tool.setup(idname=default, **dict.fromkeys(strings, ""))
            workspaces.add(workspace)
    for window in bpy.context.window_manager.windows:
        for area in window.screen.areas:
            if window.workspace in workspaces and area.type == HexPaintTool.bl_space_type:
                with bpy.context.temp_override(window=window, area=area):
                    if bpy.context.mode == HexPaintTool.bl_context_mode:
                        bpy.ops.wm.tool_set_by_id(name=default)


CLASSES = (KGAMES_OT_paint, KGAMES_OT_resize_brush)


def register():
    for cls in CLASSES:
        bpy.utils.register_class(cls)
    bpy.utils.register_tool(HexPaintTool, separator=True)


def unregister():
    put_tool_away()
    bpy.utils.unregister_tool(HexPaintTool)
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
