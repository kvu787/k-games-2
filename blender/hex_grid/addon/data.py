"""What gets stored.

The scene has everything that matters: the size, the scale, the palette, and one palette number per cell. The
object, its mesh and its materials are only a copy of that, which grid.py makes and repairs.

The settings of the paint tool, the look of the highlights and the filter of the Outliners aren't about a scene, so
they're elsewhere.
"""

import re

import bpy
import numpy as np
from bpy.props import (
    BoolProperty,
    CollectionProperty,
    EnumProperty,
    FloatProperty,
    FloatVectorProperty,
    IntProperty,
    IntVectorProperty,
    PointerProperty,
    StringProperty,
)

from . import cells, grid

DEFAULT_SIZE = 10
# 119,401 cells. This keeps a typo from freezing Blender.
MAX_SIZE = 200
# A cell is stored as one byte, and 0 can't be used because it would end the string.
MAX_COLORS = 255
# Without "ANIMATABLE", because an animation changes a property without calling its update function.
NOT_ANIMATED = set()


def _shape_changed(self, _context):
    grid.shape_changed(self.id_data)


def _color_changed(self, _context):
    grid.color_changed(self.id_data)


def _tool_changed(_self, context):
    """Shows the change in the sidebar and in the bar at the top, whichever of them it came from."""
    for window in context.window_manager.windows:
        for area in window.screen.areas:
            if area.type == "VIEW_3D":
                area.tag_redraw()


def _preferences_changed(self, context):
    # Otherwise, Blender doesn't save them when it closes.
    context.preferences.is_dirty = True
    _tool_changed(self, context)


def _get_swatch(self):
    return tuple(channel / 255 for channel in self.rgb)


def _set_swatch(self, value):
    self.rgb = tuple(round(channel * 255) for channel in value)


def _get_hex(self):
    return "#{:02X}{:02X}{:02X}".format(*self.rgb)


def _set_hex(self, value):
    digits = value.strip().lstrip("#")
    if len(digits) == 3:
        digits = "".join(digit * 2 for digit in digits)
    # Anything else isn't a color, so the field goes back to what it was.
    if re.fullmatch("[0-9a-fA-F]{6}", digits):
        self.rgb = tuple(bytes.fromhex(digits))


class HexGridColor(bpy.types.PropertyGroup):
    # The other two properties only show this one in other ways.
    rgb: IntVectorProperty(
        name="RGB",
        description="Exact color, from 0 to 255",
        size=3,
        min=0,
        max=255,
        default=(255, 255, 255),
        options=NOT_ANIMATED,
        update=_color_changed,
    )
    swatch: FloatVectorProperty(
        name="Color",
        description="Color of all cells that use this palette color",
        subtype="COLOR_GAMMA",
        size=3,
        min=0,
        max=1,
        options=NOT_ANIMATED,
        get=_get_swatch,
        set=_set_swatch,
    )
    hex: StringProperty(
        name="Hex",
        description="Exact color, such as #C81E5A",
        options=NOT_ANIMATED,
        get=_get_hex,
        set=_set_hex,
    )
    material: PointerProperty(type=bpy.types.Material)


class HexGridData(bpy.types.PropertyGroup):
    """The grid of a scene."""

    exists: BoolProperty()
    size: IntProperty(
        name="Size",
        description="Number of cells from the center to a corner of the grid, including the center",
        default=DEFAULT_SIZE,
        min=1,
        max=MAX_SIZE,
        soft_max=100,
        options=NOT_ANIMATED,
        update=_shape_changed,
    )
    scale: FloatProperty(
        name="Scale",
        description="Distance from the center to a corner of every cell",
        subtype="DISTANCE",
        default=1,
        min=0.001,
        max=10000,
        soft_min=0.1,
        soft_max=100,
        options=NOT_ANIMATED,
        update=_shape_changed,
    )
    palette: CollectionProperty(type=HexGridColor)
    # One byte per cell: its place in the palette, plus 1. It has every cell that was ever visible.
    cells: StringProperty(subtype="BYTE_STRING")
    object: PointerProperty(type=bpy.types.Object)
    mesh: PointerProperty(type=bpy.types.Mesh)

    def read_cells(self):
        """The palette number of every visible cell, and of every hidden one that has a color."""
        stored = np.frombuffer(self.cells, np.uint8).astype(np.int32) - 1
        missing = cells.cell_count(self.size) - len(stored)
        return np.concatenate([stored, np.zeros(max(0, missing), np.int32)])

    def write_cells(self, colors):
        self.cells = (np.asarray(colors) + 1).astype(np.uint8).tobytes()

    def is_visible_in(self, space):
        """Whether a viewport shows the grid."""
        return self.exists and self.object is not None and self.object.visible_in_viewport_get(space)


class HexGridTool(bpy.types.PropertyGroup):
    """The settings of the paint tool.

    They belong to the window manager because that isn't part of undo. So undoing a stroke never brings back an
    old color or brush size.
    """

    mode: EnumProperty(
        name="Mode",
        items=[
            ("BRUSH", "Brush", "Paint cells", "BRUSH_DATA", 0),
            ("FILL", "Fill", "Paint a cell and all connected cells of the same color", "MATFLUID", 1),
            ("PICK", "Pick", "Pick up the color of a cell, and go back to the brush", "EYEDROPPER", 2),
        ],
        update=_tool_changed,
    )
    color: IntProperty(name="Color", description="Place in the palette", min=0, update=_tool_changed)
    brush_size: IntProperty(
        name="Brush Size",
        description="Size of the brush, which counts like the size of the grid: 1 is one cell, 2 is seven",
        default=1,
        min=1,
        max=20,
        update=_tool_changed,
    )

    def color_in(self, palette):
        """The chosen color. It can be out of date, for example after undo."""
        return max(0, min(self.color, len(palette) - 1))


class HexGridPreferences(bpy.types.AddonPreferences):
    """What the user chooses once for all files. Blender saves it with its own preferences."""

    bl_idname = __package__

    cell_highlight: BoolProperty(
        name="Cell Highlight",
        description="Show a line around the cells that a click changes",
        default=True,
        update=_preferences_changed,
    )
    # The shader takes a color like it's on the screen, so this has the same subtype as the swatches.
    cell_highlight_color: FloatVectorProperty(
        name="Cell Highlight Color",
        description="Color of the line around the cells that a click changes",
        subtype="COLOR_GAMMA",
        size=3,
        default=(1, 1, 1),
        min=0,
        max=1,
        update=_preferences_changed,
    )
    cell_highlight_thickness: IntProperty(
        name="Cell Highlight Thickness",
        description="Thickness of the line around the cells that a click changes",
        subtype="PIXEL",
        default=2,
        min=1,
        max=50,
        soft_max=20,
        update=_preferences_changed,
    )
    grid_highlight: BoolProperty(
        name="Grid Highlight",
        description="Show lines around all cells of the grid. They don't render or export",
        default=True,
        update=_preferences_changed,
    )
    grid_highlight_color: FloatVectorProperty(
        name="Grid Highlight Color",
        description="Color of the lines around all cells",
        subtype="COLOR_GAMMA",
        size=3,
        default=(0, 0, 0),
        min=0,
        max=1,
        update=_preferences_changed,
    )
    grid_highlight_thickness: IntProperty(
        name="Grid Highlight Thickness",
        description="Thickness of the lines around all cells",
        subtype="PIXEL",
        default=1,
        min=1,
        max=50,
        soft_max=20,
        update=_preferences_changed,
    )


def preferences():
    return bpy.context.preferences.addons[__package__].preferences


CLASSES = (HexGridColor, HexGridData, HexGridTool, HexGridPreferences)


def register():
    for cls in CLASSES:
        bpy.utils.register_class(cls)
    bpy.types.Scene.hex_grid = PointerProperty(type=HexGridData)
    bpy.types.WindowManager.hex_grid_tool = PointerProperty(type=HexGridTool)
    # Whether the add-on turned on the filter of the Outliners in there. Like the filter, it isn't part of undo.
    bpy.types.Screen.hex_grid_is_filtered = BoolProperty()


def unregister():
    del bpy.types.Screen.hex_grid_is_filtered
    del bpy.types.WindowManager.hex_grid_tool
    del bpy.types.Scene.hex_grid
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
