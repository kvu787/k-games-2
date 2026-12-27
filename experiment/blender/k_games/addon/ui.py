"""The k-games tab in the sidebar of the 3D viewport, and its buttons."""

import bpy
import bpy.utils.previews
from bpy.props import EnumProperty, IntProperty

from . import data, layers, picture, track

# What the buttons add, by type of layer.
NEW_SHAPES = {
    "VECTOR": (
        (
            "PEN",
            "Curve",
            "Draw the outline of a new shape as a curve. Click the first point again to close it",
            "CURVE_BEZCURVE",
        ),
        ("CIRCLE", "Circle", "Add a round shape at the 3D cursor, and edit its curve", "CURVE_BEZCIRCLE"),
        ("MESH", "Mesh", "Make a new shape out of vertices, edges and faces", "EDITMODE_HLT"),
    ),
    "TRACK": (
        (
            "RING",
            "Island",
            "Add a round NURBS curve at the 3D cursor, and edit it. The largest curve of the layer is the edge of the "
            "road, and all others are islands",
            "CURVE_NCIRCLE",
        ),
    ),
}
ARRANGE = (
    ("TOP", "Bring to Top", "Put the selected shapes on top of all other shapes in the layer", "TRIA_UP_BAR"),
    ("UP", "Raise", "Move the selected shapes up by one", "TRIA_UP"),
    ("DOWN", "Lower", "Move the selected shapes down by one", "TRIA_DOWN"),
    ("BOTTOM", "Send to Bottom", "Put the selected shapes below all other shapes in the layer", "TRIA_DOWN_BAR"),
)
TRACK_PARTS = (
    ("road_color", "Road", "Give the road the selected palette color"),
    ("barrier_color_1", "Barrier 1", "Give every second barrier the selected palette color, starting with the first one"),
    ("barrier_color_2", "Barrier 2", "Give the other barriers the selected palette color"),
)
# What to do in Edit Mode, by type of layer and mode.
EDIT_HINTS = {
    ("VECTOR", "EDIT_CURVE"): (
        "Curve Pen tool:",
        "Click to add a point",
        "Drag to bend the curve",
        "Click the first point to close it",
    ),
    ("VECTOR", "EDIT_MESH"): ("Ctrl + right-click adds a vertex", "F connects or fills what's selected"),
    ("TRACK", "EDIT_CURVE"): (
        "Select points, and press G to move them",
        "To add a point, select two neighbors,",
        "right-click and choose Subdivide",
        "X deletes points",
    ),
}
MAX_WARNINGS = 5

_icons = None


def _icon(color):
    """A square of the given palette color."""
    name = color.hex
    if name not in _icons:
        icon = _icons.new(name)
        icon.icon_size = (16, 16)
        icon.icon_pixels_float = (*color.swatch, 1.0) * (16 * 16)
    return _icons[name].icon_id


def can_change(context):
    """Only in Object Mode, because in Sculpt Mode and others, undo doesn't bring back what changed in the scene."""
    return context.mode == "OBJECT"


def open_layer(context, *types):
    """The active layer, if it has one of these types and can be changed."""
    layer = context.scene.k_games.active_layer
    return layer if layer is not None and layer.type in types and layer.visible and not layer.locked else None


class _Button:
    """A button that only works when there's a layer."""

    bl_options = {"UNDO"}

    @classmethod
    def poll(cls, context):
        return can_change(context) and context.scene.k_games.active_layer is not None


# ---- Layers


class KGAMES_OT_add_layer(bpy.types.Operator):
    bl_idname = "k_games.add_layer"
    bl_label = "Add Layer"
    bl_options = {"UNDO"}

    type: EnumProperty(items=data.LAYER_TYPES)

    @classmethod
    def description(cls, _context, properties):
        text = next(text for name, _label, text, *_ in data.LAYER_TYPES if name == properties.type)
        return f"{text}. The first layer also sets the scene's color settings so that all colors are exact"

    @classmethod
    def poll(cls, context):
        return can_change(context)

    def execute(self, context):
        layers.add(context.scene, self.type)
        return {"FINISHED"}


class KGAMES_OT_duplicate_layer(_Button, bpy.types.Operator):
    bl_idname = "k_games.duplicate_layer"
    bl_label = "Duplicate Layer"
    bl_description = "Put a copy of the active layer above it"

    def execute(self, context):
        layers.duplicate(context.scene)
        return {"FINISHED"}


class KGAMES_OT_remove_layer(_Button, bpy.types.Operator):
    bl_idname = "k_games.remove_layer"
    bl_label = "Remove Layer"
    bl_description = "Remove the active layer and everything on it"

    def execute(self, context):
        layers.remove(context.scene)
        return {"FINISHED"}


class KGAMES_OT_move_layer(_Button, bpy.types.Operator):
    bl_idname = "k_games.move_layer"
    bl_label = "Move Layer"

    step: IntProperty(default=-1)

    @classmethod
    def description(cls, _context, properties):
        return f"Move the active layer {'up' if properties.step < 0 else 'down'}. Layers cover the ones below them"

    def execute(self, context):
        layers.move(context.scene, self.step)
        return {"FINISHED"}


class KGAMES_OT_fix_color_settings(_Button, bpy.types.Operator):
    bl_idname = "k_games.fix_color_settings"
    bl_label = "Fix Color Settings"
    bl_description = "Set the scene's color settings so that all colors are exact again"

    def execute(self, context):
        picture.fix_color_settings(context.scene)
        return {"FINISHED"}


# ---- Tracks


class KGAMES_OT_set_track_color(bpy.types.Operator):
    bl_idname = "k_games.set_track_color"
    bl_label = "Set Track Color"
    bl_options = {"UNDO"}

    part: EnumProperty(items=TRACK_PARTS)

    @classmethod
    def description(cls, _context, properties):
        return next(text for name, _label, text in TRACK_PARTS if name == properties.part)

    @classmethod
    def poll(cls, context):
        return can_change(context) and open_layer(context, "TRACK") is not None

    def execute(self, context):
        color = context.window_manager.k_games_tool.color_in(context.scene.k_games.palette)
        return {"FINISHED"} if layers.set_track_color(context.scene, self.part, color) else {"CANCELLED"}


# ---- Palette


class KGAMES_OT_select_color(bpy.types.Operator):
    bl_idname = "k_games.select_color"
    bl_label = "Select Color"
    bl_description = "Use this color for painting and new shapes, and give it to the selected shapes or faces"
    bl_options = {"INTERNAL", "UNDO"}

    index: IntProperty()

    @classmethod
    def poll(cls, context):
        return context.scene.k_games.active_layer is not None and context.mode in {"OBJECT", "EDIT_MESH", "EDIT_CURVE"}

    def execute(self, context):
        context.window_manager.k_games_tool.color = self.index
        # Only a finished operator makes an undo step, and the choice of color isn't part of undo.
        return {"FINISHED"} if layers.recolor(context, self.index) else {"CANCELLED"}


class KGAMES_OT_add_color(_Button, bpy.types.Operator):
    bl_idname = "k_games.add_color"
    bl_label = "Add Color"
    bl_description = "Add a color to the palette"

    @classmethod
    def poll(cls, context):
        return super().poll(context) and len(context.scene.k_games.palette) < data.MAX_COLORS

    def execute(self, context):
        context.window_manager.k_games_tool.color = layers.add_color(context.scene)
        return {"FINISHED"}


class KGAMES_OT_remove_color(_Button, bpy.types.Operator):
    bl_idname = "k_games.remove_color"
    bl_label = "Remove Color"
    bl_description = "Remove the selected color from the palette. Everything that has it gets the first color"

    @classmethod
    def poll(cls, context):
        return super().poll(context) and len(context.scene.k_games.palette) > 1

    def execute(self, context):
        tool = context.window_manager.k_games_tool
        palette = context.scene.k_games.palette
        index = tool.color_in(palette)
        layers.remove_color(context.scene, index)
        tool.color = min(index, len(palette) - 1)
        return {"FINISHED"}


# ---- What's on the screen


def draw_tool_settings(context, layout):
    """The settings in the bar at the top of the viewport while the Hex Paint tool is active."""
    scene_data = context.scene.k_games
    tool = context.window_manager.k_games_tool
    layout.prop(tool, "mode", expand=True)
    if scene_data.exists:
        layout.prop(scene_data.palette[tool.color_in(scene_data.palette)], "swatch", text="")
    if tool.has_brush:
        layout.prop(tool, "brush_size")


class KGAMES_UL_layers(bpy.types.UIList):
    bl_idname = "KGAMES_UL_layers"

    def draw_item(self, _context, layout, _data, layer, _icon, _active_data, _active_prop):
        icon = next(icon for name, _label, _text, icon, _number in data.LAYER_TYPES if name == layer.type)
        row = layout.row(align=True)
        name = row.row()
        name.active = layer.visible
        name.prop(layer, "name", text="", emboss=False, icon=icon)
        row.prop(layer, "visible", text="", emboss=False, icon="HIDE_OFF" if layer.visible else "HIDE_ON")
        row.prop(layer, "locked", text="", emboss=False, icon="LOCKED" if layer.locked else "UNLOCKED")


class KGAMES_MT_add_layer(bpy.types.Menu):
    bl_idname = "KGAMES_MT_add_layer"
    bl_label = "Add Layer"

    def draw(self, _context):
        draw_add_buttons(self.layout, "{} Layer")


def draw_add_buttons(layout, text):
    for name, label, _text, icon, _number in data.LAYER_TYPES:
        layout.operator("k_games.add_layer", text=text.format(label), icon=icon).type = name


class _Panel:
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "k-games"


class _LayerPanel(_Panel):
    @classmethod
    def poll(cls, context):
        return context.scene.k_games.active_layer is not None


class KGAMES_PT_layers(_Panel, bpy.types.Panel):
    bl_idname = "KGAMES_PT_layers"
    bl_label = "Layers"

    def draw(self, context):
        layout = self.layout
        scene_data = context.scene.k_games
        if not can_change(context):
            layout.label(text="Switch to Object Mode", icon="INFO")
        if not scene_data.exists:
            draw_add_buttons(layout.column(align=True), "Add {} Layer")
            return

        self.draw_warning(context, layout)
        row = layout.row()
        row.enabled = can_change(context)
        row.template_list("KGAMES_UL_layers", "", scene_data, "layers", scene_data, "active", rows=5)
        buttons = row.column(align=True)
        buttons.menu("KGAMES_MT_add_layer", text="", icon="ADD")
        buttons.operator("k_games.remove_layer", text="", icon="REMOVE")
        buttons.operator("k_games.duplicate_layer", text="", icon="DUPLICATE")
        buttons.separator()
        for step, icon in ((-1, "TRIA_UP"), (1, "TRIA_DOWN")):
            button = buttons.row(align=True)
            button.enabled = 0 <= scene_data.active + step < len(scene_data.layers)
            button.operator("k_games.move_layer", text="", icon=icon).step = step

    def draw_warning(self, context, layout):
        wrong = picture.wrong_color_settings(context.scene)
        if wrong:
            box = layout.box().column(align=True)
            box.label(text="Colors aren't exact", icon="ERROR")
            for name in wrong:
                box.label(text=name, icon="BLANK1")
            box.operator("k_games.fix_color_settings")


class KGAMES_PT_active_layer(_LayerPanel, bpy.types.Panel):
    bl_idname = "KGAMES_PT_active_layer"
    bl_label = "Active Layer"

    def draw(self, context):
        layer = context.scene.k_games.active_layer
        layout = self.layout.column()
        layout.enabled = not layer.locked
        getattr(self, f"draw_{layer.type.lower()}")(context, layout, layer)

    def draw_hex(self, context, layout, layer):
        layout.enabled = can_change(context) and not layer.locked
        column = layout.column(align=True)
        column.prop(layer, "size")
        column.prop(layer, "scale")
        tool = context.window_manager.k_games_tool
        column = layout.column(align=True)
        modes = column.grid_flow(row_major=True, columns=2, even_columns=True, align=True)
        modes.prop(tool, "mode", expand=True)
        row = column.row(align=True)
        row.active = tool.has_brush
        row.prop(tool, "brush_size")

    def draw_vector(self, context, layout, layer):
        if self.draw_edit_mode(context, layout, layer):
            return
        self.draw_new_shapes(layout, layer)
        row = layout.row(align=True)
        for name, _label, _text, icon in ARRANGE:
            row.operator("k_games.arrange_shapes", text="", icon=icon).where = name
        self.draw_warnings(layout, layer)

    def draw_track(self, context, layout, layer):
        if not self.draw_edit_mode(context, layout, layer):
            self.draw_new_shapes(layout, layer)
            column = layout.column(align=True)
            for name in ("barrier_width", "barrier_length", "precision"):
                column.prop(layer, name)
            palette = context.scene.k_games.palette
            column = layout.column(align=True)
            for name, label, _text in TRACK_PARTS:
                icon = _icon(palette[getattr(layer, name)])
                column.operator("k_games.set_track_color", text=label, icon_value=icon).part = name
        # Also in Edit Mode, because that's when these go wrong.
        self.draw_warnings(layout, layer)

    def draw_edit_mode(self, context, layout, layer):
        """Shows what to do in Edit Mode. Returns False in other modes."""
        hints = EDIT_HINTS.get((layer.type, context.mode))
        if hints is None:
            return False
        column = layout.column(align=True)
        for hint in hints:
            column.label(text=hint)
        layout.operator("object.editmode_toggle", text="Done", icon="CHECKMARK")
        return True

    def draw_new_shapes(self, layout, layer):
        column = layout.column(align=True)
        for name, label, _text, icon in NEW_SHAPES[layer.type]:
            if name == "RING" and not track.has_road(layer):
                label = "Road"
            column.operator("k_games.add_shape", text=f"Add {label}", icon=icon).kind = name

    def draw_warnings(self, layout, layer):
        warnings = picture.CONTENTS[layer.type].warnings(layer)
        if not warnings:
            return
        box = layout.box().column(align=True)
        for text in warnings[:MAX_WARNINGS]:
            box.label(text=text, icon="ERROR")
        if len(warnings) > MAX_WARNINGS:
            box.label(text=f"{len(warnings) - MAX_WARNINGS} more", icon="BLANK1")


class KGAMES_PT_palette(_LayerPanel, bpy.types.Panel):
    bl_idname = "KGAMES_PT_palette"
    bl_label = "Palette"

    def draw(self, context):
        palette = context.scene.k_games.palette
        selected = context.window_manager.k_games_tool.color_in(palette)
        row = self.layout.row(align=True)
        colors = row.grid_flow(row_major=True, columns=4, even_columns=True, even_rows=True, align=True)
        for index, color in enumerate(palette):
            button = colors.operator(
                "k_games.select_color",
                text="",
                icon_value=_icon(color),
                depress=index == selected,
            )
            button.index = index
        row.separator()
        buttons = row.column(align=True)
        buttons.operator("k_games.add_color", text="", icon="ADD")
        buttons.operator("k_games.remove_color", text="", icon="REMOVE")

        column = self.layout.column(align=True)
        column.enabled = can_change(context)
        color = palette[selected]
        column.prop(color, "swatch", text="")
        column.prop(color, "hex", text="")
        column.row(align=True).prop(color, "rgb", text="")


class KGAMES_PT_highlights(_LayerPanel, bpy.types.Panel):
    bl_idname = "KGAMES_PT_highlights"
    bl_label = "Highlights"

    def draw(self, _context):
        preferences = data.preferences()
        for name in ("cell_highlight", "grid_highlight"):
            column = self.layout.column(align=True)
            column.prop(preferences, name)
            column = column.column(align=True)
            column.active = getattr(preferences, name)
            column.prop(preferences, name + "_color", text="")
            column.prop(preferences, name + "_thickness", text="Thickness")


CLASSES = (
    KGAMES_OT_add_layer,
    KGAMES_OT_duplicate_layer,
    KGAMES_OT_remove_layer,
    KGAMES_OT_move_layer,
    KGAMES_OT_fix_color_settings,
    KGAMES_OT_set_track_color,
    KGAMES_OT_select_color,
    KGAMES_OT_add_color,
    KGAMES_OT_remove_color,
    KGAMES_UL_layers,
    KGAMES_MT_add_layer,
    KGAMES_PT_layers,
    KGAMES_PT_active_layer,
    KGAMES_PT_palette,
    KGAMES_PT_highlights,
)


def register():
    global _icons
    _icons = bpy.utils.previews.new()
    for cls in CLASSES:
        bpy.utils.register_class(cls)


def unregister():
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
    bpy.utils.previews.remove(_icons)
