"""The normal Blender objects that some layers are made of.

Every such layer has a collection. Only the objects of the active layer are in the viewport, so nobody can select or
change the others. What the picture shows is only a copy of them, and picture.py redraws it when they change.
"""

import itertools

import bmesh
import bpy
import numpy as np

from . import splines
from .fills import Fills
from .repairs import repair_materials, repair_name, repair_state

COLLECTION_STATE = {
    "hide_render": True,
    "hide_viewport": False,
    "hide_select": False,
}

# Flat, and only visible as lines, because the picture shows the areas.
OBJECT_STATE = {
    "display_type": "WIRE",
    "lock_location": (False, False, True),
    "lock_rotation": (True, True, False),
    "rotation_mode": "XYZ",
}

CURVE_STATE = {
    "dimensions": "2D",
    "fill_mode": "NONE",
    "extrude": 0.0,
    "offset": 0.0,
    "bevel_depth": 0.0,
    "bevel_object": None,
    "taper_object": None,
}

# What each type of layer can be made of.
KINDS = {"VECTOR": {"MESH", "CURVE"}, "TRACK": {"CURVE"}}
# Moving points in one of these can take a while, and changing them at the same time would disturb it.
MODAL = ("TRANSFORM_OT_", "MESH_OT_", "CURVE_OT_", "OBJECT_OT_")

_numbers = itertools.count(1)
# When an object or its data last changed, by session_uid.
_changes = {}
_everything_changed = 0
# What remember() returned last, by session_uid, with the key that it had then.
_remembered = {}


# ---- What changed


def note_changes(updates):
    """Has to see everything that Blender reports as changed."""
    for update in updates:
        if update.is_updated_geometry or update.is_updated_transform:
            _changes[update.id.original.session_uid] = next(_numbers)


def note_everything():
    """For changes that Blender doesn't report one by one, for example by undo."""
    global _everything_changed
    _everything_changed = next(_numbers)
    _changes.clear()
    _remembered.clear()


def key(object):
    """Something that's different whenever the object looks different."""
    return (
        object.session_uid,
        object.k_games.color,
        _changes.get(object.session_uid),
        _changes.get(object.data.session_uid),
        _everything_changed,
    )


def remember(datablock, key, make):
    """What make() returned before, or its new result if the key isn't the same anymore."""
    known, result = _remembered.get(datablock.session_uid, (None, None))
    if known != key:
        result = make()
        _remembered[datablock.session_uid] = key, result
    return result


# ---- Reading


def in_layer(layer):
    """All usable objects of a layer."""
    if layer.collection is None:
        return []
    return [object for object in layer.collection.all_objects if object.type in KINDS[layer.type]]


def unusable_in_layer(layer):
    if layer.collection is None:
        return []
    return [object for object in layer.collection.all_objects if object.type not in KINDS[layer.type]]


def read(object):
    """The filled areas of an object, as Fills. A curve has one area, and a mesh has one for each face."""
    return remember(object, key(object), lambda: _read_curve(object) if object.type == "CURVE" else _read_mesh(object))


def to_world(object, points):
    """Turns flat points of an object into places in the picture."""
    # Without a parent, these are the same, but the first one is right even before Blender's next update.
    is_free = object.parent is None and not object.constraints
    matrix = np.array(object.matrix_basis if is_free else object.matrix_world)
    return np.asarray(points, np.float64) @ matrix[:2, :2].T + matrix[:2, 3]


def _read_curve(object):
    loops = [to_world(object, splines.points(spline)) for spline in splines.closed(object.data)]
    return Fills.make([(object.k_games.color, loops)])


def _read_mesh(object):
    mesh = object.data
    if mesh.is_editmode:
        faces = bmesh.from_edit_mesh(mesh).faces
        points = np.array([vertex.co for face in faces for vertex in face.verts], np.float64).reshape(-1, 3)
        sizes = np.array([len(face.verts) for face in faces], np.int32)
        colors = np.array([face.material_index for face in faces], np.int32)
    else:
        points, corners = np.empty(len(mesh.vertices) * 3, np.float32), np.empty(len(mesh.loops), np.int32)
        sizes, colors = np.empty(len(mesh.polygons), np.int32), np.empty(len(mesh.polygons), np.int32)
        mesh.vertices.foreach_get("co", points)
        mesh.loops.foreach_get("vertex_index", corners)
        mesh.polygons.foreach_get("loop_total", sizes)
        mesh.polygons.foreach_get("material_index", colors)
        points = points.reshape(-1, 3)[corners]
    if points[:, 2].any():
        _flatten_soon()
    return Fills(to_world(object, points[:, :2]), sizes, np.arange(len(sizes), dtype=np.int32), colors)


# ---- Repairing


def repair(scene):
    """Puts the collections and objects of all layers back in order."""
    scene_data = scene.k_games
    for number, layer in enumerate(scene_data.layers):
        if not layer.has_objects:
            continue
        if layer.collection is None:
            layer.collection = bpy.data.collections.new(layer.name)
        if layer.collection not in scene.collection.children[:]:
            scene.collection.children.link(layer.collection)
        repair_name(layer.collection, layer.name, bpy.data.collections)
        repair_state(layer.collection, COLLECTION_STATE)
        is_open = number == scene_data.active and layer.visible and not layer.locked
        for view_layer in scene.view_layers:
            repair_state(_in_view_layer(view_layer, layer), {"exclude": False, "hide_viewport": not is_open})
        for object in in_layer(layer):
            if object.is_editable and object.data.is_editable:
                _repair_object(scene_data, object)


def _in_view_layer(view_layer, layer):
    return next(child for child in view_layer.layer_collection.children if child.collection == layer.collection)


def _repair_object(scene_data, object):
    repair_state(object, OBJECT_STATE)
    if object.parent is None:
        if object.location.z:
            object.location.z = 0
        if object.rotation_euler.x or object.rotation_euler.y:
            object.rotation_euler.x = object.rotation_euler.y = 0
    if object.type == "CURVE":
        repair_state(object.data, CURVE_STATE)
    else:
        repair_materials(object, scene_data)

    chosen = bpy.context.window_manager.k_games_tool.color_in(scene_data.palette)
    if not object.k_games.is_known:
        object.k_games.is_known = True
        object.k_games.order = 0
        set_color(object, chosen)
    if object.data.is_editmode and object.type == "MESH" and object.active_material_index != chosen:
        # Blender gives this one to new faces.
        object.active_material_index = chosen


def set_color(object, color, only_selected=False):
    """Gives the whole object a color, or only the selected faces. Returns whether that changed anything."""
    if object.type == "CURVE":
        is_changed = object.k_games.color != color
        if is_changed:
            object.k_games.color = color
        return is_changed
    return change_colors(object.data, lambda colors: np.full_like(colors, color), only_selected)


def change_colors(mesh, change, only_selected=False):
    """Gives a function the colors of all faces, and uses the ones that it returns."""
    if mesh.is_editmode:
        faces = [face for face in bmesh.from_edit_mesh(mesh).faces if face.select or not only_selected]
        before = np.array([face.material_index for face in faces], np.int32)
        after = change(before)
        for face, color in zip(faces, after.tolist()):
            face.material_index = color
        if not np.array_equal(before, after):
            bmesh.update_edit_mesh(mesh, loop_triangles=False, destructive=False)
    else:
        before = np.empty(len(mesh.polygons), np.int32)
        mesh.polygons.foreach_get("material_index", before)
        after = change(before)
        if not np.array_equal(before, after):
            mesh.polygons.foreach_set("material_index", after)
            mesh.update_tag()
    is_changed = not np.array_equal(before, after)
    if is_changed:
        # Blender only reports this with its next update, but the picture can be up to date before that.
        _changes[mesh.session_uid] = next(_numbers)
    return is_changed


# ---- Keeping points at z = 0


def _flatten_soon():
    if not bpy.app.timers.is_registered(_flatten):
        bpy.app.timers.register(_flatten, first_interval=0)


def _flatten():
    windows = bpy.context.window_manager.windows
    if any(operator.bl_idname.startswith(MODAL) for window in windows for operator in window.modal_operators):
        return 0.1
    for scene in bpy.data.scenes:
        for layer in scene.k_games.layers:
            for object in in_layer(layer):
                if object.type == "MESH" and object.data.is_editable:
                    _flatten_mesh(object.data)


def _flatten_mesh(mesh):
    if mesh.is_editmode:
        raised = [vertex for vertex in bmesh.from_edit_mesh(mesh).verts if vertex.co.z]
        for vertex in raised:
            vertex.co.z = 0
        if raised:
            bmesh.update_edit_mesh(mesh, destructive=False)
    else:
        points = np.empty(len(mesh.vertices) * 3, np.float32)
        mesh.vertices.foreach_get("co", points)
        if points[2::3].any():
            points[2::3] = 0
            mesh.vertices.foreach_set("co", points)
            mesh.update()


# ---- What the other modules use


def make_active(scene):
    """New objects should end up in the active layer, and nothing invisible should be the active object."""
    layers = [layer for layer in scene.k_games.layers if layer.has_objects and layer.collection]
    active = scene.k_games.active_layer
    for view_layer in scene.view_layers:
        ours = {layer.collection for layer in layers}
        if active in layers:
            view_layer.active_layer_collection = _in_view_layer(view_layer, active)
        elif view_layer.active_layer_collection.collection in ours:
            view_layer.active_layer_collection = view_layer.layer_collection
        object = view_layer.objects.active
        if object and object.mode == "OBJECT":
            if any(layer != active and object in layer.collection.all_objects[:] for layer in layers):
                view_layer.objects.active = None


def copy(collection):
    """A new collection with copies of all objects and their data."""
    result = bpy.data.collections.new(collection.name)
    for original in collection.all_objects:
        object = original.copy()
        if original.data:
            object.data = original.data.copy()
        result.objects.link(object)
    return result


def remove(layer):
    """Deletes the collection of a layer, and all objects that aren't in another collection too."""
    if layer.collection is None:
        return
    collections = {layer.collection, *layer.collection.children_recursive}
    for object in layer.collection.all_objects[:]:
        if set(object.users_collection) <= collections:
            data = object.data
            bpy.data.objects.remove(object)
            if data and data.users == 0:
                bpy.data.batch_remove([data])
    for collection in collections:
        bpy.data.collections.remove(collection)


def unregister():
    if bpy.app.timers.is_registered(_flatten):
        bpy.app.timers.unregister(_flatten)
    note_everything()


def register():
    pass
