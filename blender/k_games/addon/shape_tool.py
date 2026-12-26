"""Making, selecting and arranging the shapes of vector layers. Everything else about them is up to Blender's own tools."""

import math

import bpy
from bpy.props import BoolProperty, EnumProperty
from mathutils import Matrix, Vector

from . import layers, paint, picture, ui, vector

# The handle length that makes four Bezier points look like a circle.
CIRCLE_HANDLE = 4 / 3 * math.tan(math.pi / 8)


class KGAMES_OT_add_shape(bpy.types.Operator):
    bl_idname = "k_games.add_shape"
    bl_label = "Add Shape"
    bl_options = {"UNDO"}

    kind: EnumProperty(items=[(name, label, text) for name, label, text, _icon in ui.NEW_SHAPES])

    @classmethod
    def description(cls, _context, properties):
        return next(text for name, _label, text, _icon in ui.NEW_SHAPES if name == properties.kind)

    @classmethod
    def poll(cls, context):
        return ui.can_change(context) and ui.open_vector_layer(context) is not None

    def execute(self, context):
        layer = ui.open_vector_layer(context)
        if self.kind == "MESH":
            data = bpy.data.meshes.new("Mesh Shape")
        else:
            data = bpy.data.curves.new("Curve Shape", "CURVE")
            data.resolution_u = 24
        shape = bpy.data.objects.new(data.name, data)
        if self.kind == "CIRCLE":
            shape.location.xy = context.scene.cursor.location.xy
            # So that it isn't tiny or huge next to a picture of any size.
            distance = context.region_data.view_distance if context.region_data else 10
            _add_circle(data, distance / 10)
        layer.collection.objects.link(shape)
        for other in context.selected_objects:
            other.select_set(False)
        shape.select_set(True)
        context.view_layer.objects.active = shape
        # Now it gets its color and everything else.
        picture.repair(context.scene, compare=False)
        bpy.ops.object.mode_set(mode="EDIT")
        self.prepare_view(context)
        return {"FINISHED"}

    def prepare_view(self, context):
        """Looks from above, and chooses a tool that fits."""
        if context.area is None or context.area.type != "VIEW_3D":
            return
        window = next(region for region in context.area.regions if region.type == "WINDOW")
        with context.temp_override(region=window):
            if not is_from_above(context.space_data.region_3d):
                bpy.ops.view3d.view_axis(type="TOP")
            if self.kind == "PEN":
                bpy.ops.wm.tool_set_by_id(name="builtin.pen")


def is_from_above(region_3d):
    return (region_3d.view_rotation @ Vector((0, 0, 1))).z > 0.9999 and region_3d.view_perspective != "CAMERA"


def _add_circle(curve, radius):
    spline = curve.splines.new("BEZIER")
    spline.bezier_points.add(3)
    spline.use_cyclic_u = True
    spline.resolution_u = curve.resolution_u
    for number, point in enumerate(spline.bezier_points):
        turn = Matrix.Rotation(number * math.pi / 2, 3, "Z")
        point.handle_left_type = point.handle_right_type = "ALIGNED"
        point.co = turn @ Vector((radius, 0, 0))
        point.handle_left = turn @ Vector((radius, -radius * CIRCLE_HANDLE, 0))
        point.handle_right = turn @ Vector((radius, radius * CIRCLE_HANDLE, 0))
        point.select_control_point = point.select_left_handle = point.select_right_handle = True


class KGAMES_OT_arrange_shapes(bpy.types.Operator):
    bl_idname = "k_games.arrange_shapes"
    bl_label = "Arrange Shapes"
    bl_options = {"UNDO"}

    where: EnumProperty(items=[(name, label, text) for name, label, text, _icon in ui.ARRANGE])

    @classmethod
    def description(cls, _context, properties):
        return next(text for name, _label, text, _icon in ui.ARRANGE if name == properties.where)

    @classmethod
    def poll(cls, context):
        return ui.can_change(context) and ui.open_vector_layer(context) is not None and bool(context.selected_objects)

    def execute(self, context):
        return {"FINISHED"} if layers.arrange(context, self.where) else {"CANCELLED"}


class KGAMES_OT_select_shape(bpy.types.Operator):
    bl_idname = "k_games.select_shape"
    bl_label = "Select Shape"
    bl_description = "Select the topmost shape under the pointer"
    bl_options = {"UNDO"}

    extend: BoolProperty(name="Extend", description="Keep the other selected shapes", options={"SKIP_SAVE"})

    @classmethod
    def poll(cls, context):
        return ui.can_change(context) and context.region_data is not None

    def invoke(self, context, event):
        # So that the same press can start a drag.
        passed_on = {"FINISHED", "PASS_THROUGH"}
        layer = ui.open_vector_layer(context)
        x, y = event.mouse_region_x, event.mouse_region_y
        place = paint.ground_under(context.region, context.region_data, x, y) if layer else None
        shape = vector.shape_at(layer, *place) if place else None
        if shape is None or shape.hide_get() or shape.hide_select:
            # Lines without an area, and everything that isn't a shape.
            bpy.ops.view3d.select(location=(x, y), toggle=self.extend, deselect_all=not self.extend)
            return passed_on
        view_layer = context.view_layer
        if self.extend and shape.select_get() and view_layer.objects.active == shape:
            shape.select_set(False)
            return passed_on
        # If it's already selected, the others stay, because this could be the start of dragging all of them.
        if not self.extend and not shape.select_get():
            for other in context.selected_objects:
                other.select_set(False)
        shape.select_set(True)
        view_layer.objects.active = shape
        return passed_on


class ShapeTool(bpy.types.WorkSpaceTool):
    bl_space_type = "VIEW_3D"
    bl_context_mode = "OBJECT"
    bl_idname = "k_games.shape_select"
    bl_label = "Select Shape"
    bl_description = "Click anywhere inside a shape of the active vector layer to select it, or drag to move it"
    bl_icon = "ops.generic.select"
    bl_keymap = (
        ("k_games.select_shape", {"type": "LEFTMOUSE", "value": "PRESS"}, None),
        (
            "k_games.select_shape",
            {"type": "LEFTMOUSE", "value": "PRESS", "shift": True},
            {"properties": [("extend", True)]},
        ),
        ("transform.translate", {"type": "LEFTMOUSE", "value": "CLICK_DRAG"}, {"properties": [("release_confirm", True)]}),
    )


CLASSES = (KGAMES_OT_add_shape, KGAMES_OT_arrange_shapes, KGAMES_OT_select_shape)


def register():
    for cls in CLASSES:
        bpy.utils.register_class(cls)
    bpy.utils.register_tool(ShapeTool, after={paint.HexPaintTool.bl_idname})


def unregister():
    paint.put_away(ShapeTool)
    bpy.utils.unregister_tool(ShapeTool)
    for cls in reversed(CLASSES):
        bpy.utils.unregister_class(cls)
