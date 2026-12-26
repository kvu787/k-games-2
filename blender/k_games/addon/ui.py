"""The Hex Grid tab in the sidebar of the 3D viewport, and its buttons."""

import bpy
import bpy.utils.previews
from bpy.props import IntProperty

from . import data, grid

_icons = None


def _icon(color):
    """A square of the given palette color."""
    name = color.hex
    if name not in _icons:
        icon = _icons.new(name)
        icon.icon_size = (16, 16)
        icon.icon_pixels_float = (*color.swatch, 1.0) * (16 * 16)
    return _icons[name].icon_id


def can_change_grid(context):
    """Only in Object Mode, because in Sculpt Mode and others, undo doesn't bring back what changed in the scene."""
    return context.mode == "OBJECT"


class _GridButton:
    """A button that only works when there's a grid."""

    bl_options = {"UNDO"}

    @classmethod
    def poll(cls, context):
        return can_change_grid(context) and context.scene.hex_grid.exists


class HEXGRID_OT_create(bpy.types.Operator):
    bl_idname = "hex_grid.create"
    bl_label = "Create Hex Grid"
    bl_description = "Create the hex grid, and set the scene's color settings so that its colors are exact"
    bl_options = {"UNDO"}

    @classmethod
    def poll(cls, context):
        return can_change_grid(context) and not context.scene.hex_grid.exists

    def execute(self, context):
        grid.create(context.scene)
        tool = context.window_manager.hex_grid_tool
        tool.mode = "BRUSH"
        # The first color is what all cells have, so painting with that would look like nothing happens.
        tool.color = 1
        return {"FINISHED"}


class HEXGRID_OT_delete(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.delete"
    bl_label = "Delete Hex Grid"
    bl_description = "Delete the hex grid with its palette and all of its colors"

    def execute(self, context):
        grid.delete(context.scene)
        return {"FINISHED"}


class HEXGRID_OT_show_or_hide(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.show_or_hide"
    bl_label = "Show or Hide Hex Grid"
    bl_description = "Show or hide the hex grid in the viewport. It still renders and exports"

    def execute(self, context):
        hex_grid = context.scene.hex_grid.object
        hex_grid.hide_set(not hex_grid.hide_get())
        return {"FINISHED"}


class HEXGRID_OT_fix_color_settings(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.fix_color_settings"
    bl_label = "Fix Color Settings"
    bl_description = "Set the scene's color settings so that the colors of the grid are exact again"

    def execute(self, context):
        grid.fix_color_settings(context.scene)
        return {"FINISHED"}


class HEXGRID_OT_select_color(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.select_color"
    bl_label = "Select Color"
    bl_description = "Paint with this color"
    bl_options = {"INTERNAL"}

    index: IntProperty()

    def execute(self, context):
        context.window_manager.hex_grid_tool.color = self.index
        return {"FINISHED"}


class HEXGRID_OT_add_color(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.add_color"
    bl_label = "Add Color"
    bl_description = "Add a color to the palette"

    @classmethod
    def poll(cls, context):
        return super().poll(context) and len(context.scene.hex_grid.palette) < data.MAX_COLORS

    def execute(self, context):
        context.window_manager.hex_grid_tool.color = grid.add_color(context.scene)
        return {"FINISHED"}


class HEXGRID_OT_remove_color(_GridButton, bpy.types.Operator):
    bl_idname = "hex_grid.remove_color"
    bl_label = "Remove Color"
    bl_description = "Remove the selected color from the palette. Its cells get the first color"

    @classmethod
    def poll(cls, context):
        return super().poll(context) and len(context.scene.hex_grid.palette) > 1

    def execute(self, context):
        tool = context.window_manager.hex_grid_tool
        palette = context.scene.hex_grid.palette
        index = tool.color_in(palette)
        grid.remove_color(context.scene, index)
        tool.color = min(index, len(palette) - 1)
        return {"FINISHED"}


def draw_tool_settings(context, layout):
    """The settings in the bar at the top of the viewport while the Hex Paint tool is active."""
    hex_grid = context.scene.hex_grid
    tool = context.window_manager.hex_grid_tool
    layout.prop(tool, "mode", expand=True)
    if hex_grid.exists:
        layout.prop(hex_grid.palette[tool.color_in(hex_grid.palette)], "swatch", text="")
    if tool.mode == "BRUSH":
        layout.prop(tool, "brush_size")


class HEXGRID_PT_sidebar(bpy.types.Panel):
    bl_idname = "HEXGRID_PT_sidebar"
    bl_label = "Hex Grid"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "Hex Grid"

    def draw(self, context):
        layout = self.layout
        hex_grid = context.scene.hex_grid
        if not can_change_grid(context):
            layout.label(text="Switch to Object Mode", icon="INFO")
        if not hex_grid.exists:
            layout.operator("hex_grid.create", icon="ADD")
            return

        self.draw_warning(context, layout)
        column = layout.column(align=True)
        column.enabled = can_change_grid(context)
        column.prop(hex_grid, "size")
        column.prop(hex_grid, "scale")
        self.draw_palette(context, layout)
        self.draw_color(context, layout)

        tool = context.window_manager.hex_grid_tool
        column = layout.column(align=True)
        column.row(align=True).prop(tool, "mode", expand=True)
        row = column.row(align=True)
        row.active = tool.mode == "BRUSH"
        row.prop(tool, "brush_size")

        preferences = data.preferences()
        for name in ("cell_highlight", "grid_highlight"):
            column = layout.column(align=True)
            column.prop(preferences, name)
            column = column.column(align=True)
            column.active = getattr(preferences, name)
            column.prop(preferences, name + "_color", text="")
            column.prop(preferences, name + "_thickness", text="Thickness")

        column = layout.column(align=True)
        if hex_grid.object and hex_grid.object.hide_get():
            column.operator("hex_grid.show_or_hide", text="Show Hex Grid", icon="HIDE_ON")
        else:
            column.operator("hex_grid.show_or_hide", text="Hide Hex Grid", icon="HIDE_OFF")
        column.operator("hex_grid.delete", icon="TRASH")

    def draw_warning(self, context, layout):
        wrong = grid.wrong_color_settings(context.scene)
        if wrong:
            box = layout.box().column(align=True)
            box.label(text="Colors aren't exact", icon="ERROR")
            for name in wrong:
                box.label(text=name, icon="BLANK1")
            box.operator("hex_grid.fix_color_settings")

    def draw_palette(self, context, layout):
        palette = context.scene.hex_grid.palette
        selected = context.window_manager.hex_grid_tool.color_in(palette)
        row = layout.row(align=True)
        colors = row.grid_flow(row_major=True, columns=4, even_columns=True, even_rows=True, align=True)
        for index, color in enumerate(palette):
            button = colors.operator(
                "hex_grid.select_color",
                text="",
                icon_value=_icon(color),
                depress=index == selected,
            )
            button.index = index
        row.separator()
        buttons = row.column(align=True)
        buttons.operator("hex_grid.add_color", text="", icon="ADD")
        buttons.operator("hex_grid.remove_color", text="", icon="REMOVE")

    def draw_color(self, context, layout):
        palette = context.scene.hex_grid.palette
        color = palette[context.window_manager.hex_grid_tool.color_in(palette)]
        column = layout.column(align=True)
        column.enabled = can_change_grid(context)
        column.prop(color, "swatch", text="")
        column.prop(color, "hex", text="")
        column.row(align=True).prop(color, "rgb", text="")


CLASSES = (
    HEXGRID_OT_create,
    HEXGRID_OT_delete,
    HEXGRID_OT_show_or_hide,
    HEXGRID_OT_fix_color_settings,
    HEXGRID_OT_select_color,
    HEXGRID_OT_add_color,
    HEXGRID_OT_remove_color,
    HEXGRID_PT_sidebar,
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
