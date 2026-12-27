"""What gets stored.

The scene has everything that matters: the palette and the layers. What Blender shows, which is a Grease Pencil object
and its materials, is only a copy of that. picture.py makes and repairs it.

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

from . import cells, layers, picture

DEFAULT_SIZE = 10
# 119,401 cells. This keeps a typo from freezing Blender.
MAX_SIZE = 200
# A cell is stored as one byte. 0 can't be used because it would end the string, and 1 is an empty cell.
FIRST_COLOR = 2
MAX_COLORS = 256 - FIRST_COLOR
# The color of an empty cell.
EMPTY = -1
# Without "ANIMATABLE", because an animation changes a property without calling its update function.
NOT_ANIMATED = set()

LAYER_TYPES = (
    ("HEX", "Hex", "A hex grid with cells to paint", "MESH_GRID", 0),
    ("VECTOR", "Vector", "Shapes with any outline, made of curves or meshes", "OUTLINER_OB_CURVE", 1),
    ("TRACK", "Track", "A road made of NURBS curves, with barriers along its edges", "CURVE_NCIRCLE", 2),
)


def _picture_changed(self, _context):
    picture.changed(self.id_data)


def _active_changed(self, _context):
    layers.activated(self.id_data)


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


class KGamesColor(bpy.types.PropertyGroup):
    # The other two properties only show this one in other ways.
    rgb: IntVectorProperty(
        name="RGB",
        description="Exact color, from 0 to 255",
        size=3,
        min=0,
        max=255,
        default=(255, 255, 255),
        options=NOT_ANIMATED,
        update=_picture_changed,
    )
    swatch: FloatVectorProperty(
        name="Color",
        description="Color of everything that uses this palette color",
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


class KGamesShape(bpy.types.PropertyGroup):
    """What the add-on knows about an object in one of its layers."""

    # Whether it was in a layer before. A new object still needs a color.
    is_known: BoolProperty()
    # The place of a curve in the palette. A mesh has one for each face instead, which is the material.
    color: IntProperty(options=NOT_ANIMATED)
    # 1 is the lowest shape of the layer. 0 is a new one.
    order: IntProperty(options=NOT_ANIMATED)


class KGamesLayer(bpy.types.PropertyGroup):
    """One layer."""

    name: StringProperty(name="Name", options=NOT_ANIMATED, update=_picture_changed)
    type: EnumProperty(items=LAYER_TYPES)
    visible: BoolProperty(
        name="Visible",
        description="Show this layer in the viewport, in renders and in exported files",
        default=True,
        options=NOT_ANIMATED,
        update=_picture_changed,
    )
    locked: BoolProperty(
        name="Locked",
        description="Keep this layer from being edited by accident",
        options=NOT_ANIMATED,
        update=_picture_changed,
    )

    # ---- Only for hex layers

    size: IntProperty(
        name="Size",
        description="Number of cells from the center to a corner of the grid, including the center",
        default=DEFAULT_SIZE,
        min=1,
        max=MAX_SIZE,
        soft_max=100,
        options=NOT_ANIMATED,
        update=_picture_changed,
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
        update=_picture_changed,
    )
    # One byte per cell: its place in the palette, plus FIRST_COLOR. It has every cell that was ever painted.
    cells: StringProperty(subtype="BYTE_STRING")

    # ---- Only for the other layers

    # Has the objects that the layer is made of.
    collection: PointerProperty(type=bpy.types.Collection)

    # ---- Only for track layers

    barrier_width: FloatProperty(
        name="Barrier Width",
        description="How far the barriers reach away from the road",
        subtype="DISTANCE",
        default=1.5,
        min=0.001,
        max=10000,
        soft_min=0.1,
        soft_max=10,
        options=NOT_ANIMATED,
        update=_picture_changed,
    )
    barrier_length: FloatProperty(
        name="Barrier Length",
        description="About how long each barrier is. Around every curve, there's an even number of them, and all are "
        "equally long, so this picks the closest length that works out",
        subtype="DISTANCE",
        default=15,
        min=0.001,
        max=10000,
        soft_min=1,
        soft_max=100,
        options=NOT_ANIMATED,
        update=_picture_changed,
    )
    precision: FloatProperty(
        name="Precision",
        description="How far the straight lines of the road and the barriers may be away from the exact curves",
        subtype="DISTANCE",
        default=0.001,
        min=0.0001,
        max=1000,
        soft_max=0.1,
        precision=4,
        options=NOT_ANIMATED,
        update=_picture_changed,
    )
    # Places in the palette. The barriers alternate between two colors.
    road_color: IntProperty(options=NOT_ANIMATED, update=_picture_changed)
    barrier_color_1: IntProperty(options=NOT_ANIMATED, update=_picture_changed)
    barrier_color_2: IntProperty(options=NOT_ANIMATED, update=_picture_changed)

    @property
    def has_objects(self):
        return self.type != "HEX"

    def read_cells(self):
        """The palette number of every cell in the grid, and of every hidden one that has a color."""
        stored = np.frombuffer(self.cells, np.uint8).astype(np.int32) - FIRST_COLOR
        missing = cells.cell_count(self.size) - len(stored)
        return np.concatenate([stored, np.full(max(0, missing), EMPTY, np.int32)])

    def write_cells(self, colors):
        self.cells = (np.asarray(colors) + FIRST_COLOR).astype(np.uint8).tobytes()


class KGamesPicture(bpy.types.PropertyGroup):
    """The flat picture of a scene."""

    palette: CollectionProperty(type=KGamesColor)
    # From the top to the bottom, like in the list.
    layers: CollectionProperty(type=KGamesLayer)
    active: IntProperty(name="Active Layer", options=NOT_ANIMATED, update=_active_changed)
    object: PointerProperty(type=bpy.types.Object)
    grease_pencil: PointerProperty(type=bpy.types.GreasePencil)

    @property
    def exists(self):
        return len(self.layers) > 0

    @property
    def active_layer(self):
        return self.layers[self.active] if 0 <= self.active < len(self.layers) else None

    def layer_in(self, space, layer_type):
        """The active layer, if it has that type and the viewport shows it."""
        layer = self.active_layer
        if layer is None or layer.type != layer_type or not layer.visible or self.object is None:
            return None
        return layer if self.object.visible_in_viewport_get(space) else None


class KGamesTool(bpy.types.PropertyGroup):
    """The settings of the paint tool.

    They belong to the window manager because that isn't part of undo. So undoing a stroke never brings back an
    old color or brush size.
    """

    mode: EnumProperty(
        name="Mode",
        items=[
            ("BRUSH", "Brush", "Paint cells", "BRUSH_DATA", 0),
            ("ERASE", "Erase", "Make cells empty, so that they show the layers below", "X", 3),
            ("FILL", "Fill", "Paint a cell and all connected cells of the same color", "MATFLUID", 1),
            ("PICK", "Pick", "Pick up the color of a cell, and go back to the brush", "EYEDROPPER", 2),
        ],
        update=_tool_changed,
    )
    color: IntProperty(name="Color", description="Place in the palette", min=0, update=_tool_changed)
    brush_size: IntProperty(
        name="Brush Size",
        description="Size of the brush, which counts like the size of a grid: 1 is one cell, 2 is seven",
        default=1,
        min=1,
        max=20,
        update=_tool_changed,
    )

    @property
    def has_brush(self):
        return self.mode in {"BRUSH", "ERASE"}

    def color_in(self, palette):
        """The chosen color. It can be out of date, for example after undo."""
        return max(0, min(self.color, len(palette) - 1))


class KGamesPreferences(bpy.types.AddonPreferences):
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
        description="Show lines around all cells of the active hex layer. They don't render or export",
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


CLASSES = (KGamesColor, KGamesShape, KGamesLayer, KGamesPicture, KGamesTool, KGamesPreferences)


def register():
    for cls in CLASSES:
        bpy.utils.register_class(cls)
    bpy.types.Scene.k_games = PointerProperty(type=KGamesPicture)
    bpy.types.Object.k_games = PointerProperty(type=KGamesShape)
    bpy.types.WindowManager.k_games_tool = PointerProperty(type=KGamesTool)
    # Whether the add-on turned on the filter of the Outliners in there. Like the filter, it isn't part of undo.
    bpy.types.Screen.k_games_is_filtered = BoolProperty()


def unregister():
    del bpy.types.Screen.k_games_is_filtered
    del bpy.types.WindowManager.k_games_tool
    del bpy.types.Object.k_games
    del bpy.types.Scene.k_games
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
