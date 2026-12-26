"""The k-games tab in the sidebar of the 3D viewport, and its buttons."""

import bpy
import bpy.utils.previews
from bpy.props import EnumProperty, IntProperty

from . import data, layers, picture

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


# ---- Palette


class KGAMES_OT_select_color(_Button, bpy.types.Operator):
    bl_idname = "k_games.select_color"
    bl_label = "Select Color"
    bl_description = "Paint with this color"
    bl_options = {"INTERNAL"}

    index: IntProperty()

    def execute(self, context):
        context.window_manager.k_games_tool.color = self.index
        return {"FINISHED"}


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

        layout.enabled = can_change(context) and not layer.locked
        getattr(self, f"draw_{layer.type.lower()}")(context, layout, layer)

    def draw_hex(self, context, layout, layer):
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
