"""Makes the object, mesh and materials from what's stored in the scene, and keeps them that way.

Whenever Blender reports a change, repair() compares them with the scene, and puts back whatever is different.
So nothing but this add-on can change the grid for good.
"""

import contextlib

import bpy
import numpy as np
from bpy.app.handlers import persistent
from mathutils import Color, Matrix

from . import cells

NAME = "HexGrid"
# Blender leaves names with a dot out of its menus. So nobody picks these for another object by accident.
MATERIAL_NAME = ".HexGrid"

START_PALETTE = ((140, 140, 140), (76, 175, 80), (33, 150, 243), (230, 195, 92))
MORE_COLORS = (
    (200, 30, 90),
    (255, 128, 0),
    (126, 87, 194),
    (121, 85, 72),
    (0, 150, 136),
    (255, 235, 59),
    (255, 255, 255),
    (33, 33, 33),
)

OBJECT_STATE = {
    "hide_select": True,
    "hide_viewport": False,
    "hide_render": False,
    "parent": None,
    "location": (0, 0, 0),
    "rotation_mode": "XYZ",
    "rotation_euler": (0, 0, 0),
    "scale": (1, 1, 1),
    "delta_location": (0, 0, 0),
    "delta_rotation_euler": (0, 0, 0),
    "delta_scale": (1, 1, 1),
    "lock_location": (True, True, True),
    "lock_rotation": (True, True, True),
    "lock_scale": (True, True, True),
    "display_type": "TEXTURED",
    "show_in_front": False,
    "show_wire": False,
    "instance_type": "NONE",
    "visible_camera": True,
    "is_holdout": False,
}

MATERIAL_STATE = {
    "surface_render_method": "DITHERED",
    "use_backface_culling": False,
}

# With anything else, Blender doesn't show or render the exact colors.
COLOR_SETTINGS = (
    ("Display Device", lambda scene: scene.display_settings, "display_device", "sRGB"),
    ("View Transform", lambda scene: scene.view_settings, "view_transform", "Standard"),
    ("Look", lambda scene: scene.view_settings, "look", "None"),
    ("Exposure", lambda scene: scene.view_settings, "exposure", 0.0),
    ("Gamma", lambda scene: scene.view_settings, "gamma", 1.0),
    ("Use Curves", lambda scene: scene.view_settings, "use_curve_mapping", False),
    ("White Balance", lambda scene: scene.view_settings, "use_white_balance", False),
    ("Dither", lambda scene: scene.render, "dither_intensity", 0.0),
)

_is_writing = False
# The session_uid of the mesh that was just painted, until the next update, which is when Blender reports that.
_painted_mesh = None


@contextlib.contextmanager
def _writing():
    """Keeps the handlers from reacting to changes that this add-on makes."""
    global _is_writing
    before = _is_writing
    _is_writing = True
    try:
        yield
    finally:
        _is_writing = before


# ---- What the operators and properties use


def create(scene):
    data = scene.hex_grid
    with _writing():
        data.cells = b""
        data.palette.clear()
        for rgb in START_PALETTE:
            data.palette.add().rgb = rgb
        data.property_unset("size")
        data.property_unset("scale")
        data.exists = True
        fix_color_settings(scene)
        repair(scene)
    filter_outliners(True)


def delete(scene):
    data = scene.hex_grid
    with _writing():
        _separate(scene)
        materials = [color.material for color in data.palette if color.material]
        data.exists = False
        if data.object:
            bpy.data.objects.remove(data.object)
        if data.mesh:
            bpy.data.meshes.remove(data.mesh)
        data.palette.clear()
        data.cells = b""
        _remove_unused(materials)
    filter_outliners(_any_exists())


def shape_changed(scene):
    if scene.hex_grid.exists and not _is_writing:
        repair(scene)


def color_changed(scene):
    if scene.hex_grid.exists and not _is_writing:
        repair(scene, check_mesh=False)


def add_color(scene):
    """Adds a color that isn't in the palette yet, and returns its place."""
    data = scene.hex_grid
    used = {tuple(color.rgb) for color in data.palette}
    with _writing():
        color = data.palette.add()
        color.rgb = next((rgb for rgb in START_PALETTE + MORE_COLORS if rgb not in used), (255, 255, 255))
        repair(scene)
    return len(data.palette) - 1


def remove_color(scene, index):
    """Removes a color. Its cells get the first color, also the hidden ones."""
    data = scene.hex_grid
    with _writing():
        colors = data.read_cells()
        data.write_cells(np.where(colors == index, 0, colors - (colors > index)))
        material = data.palette[index].material
        data.palette.remove(index)
        # This has to be gone before the repair, which gives its name to the next color.
        data.mesh.materials.clear()
        _remove_unused([material])
        repair(scene)


def paint(scene, numbers, color):
    """Gives cells a color. Returns whether that changed anything."""
    data = scene.hex_grid
    colors = data.read_cells()
    if np.all(colors[numbers] == color):
        return False
    colors[numbers] = color
    set_cells(scene, colors)
    return True


def set_cells(scene, colors):
    global _painted_mesh
    data = scene.hex_grid
    with _writing():
        data.write_cells(colors)
        _write_face_colors(data)
    _painted_mesh = data.mesh.session_uid


def wrong_color_settings(scene):
    """The names of the scene's settings that keep the colors from being exact."""
    return [name for name, owner, prop, wanted in COLOR_SETTINGS if getattr(owner(scene), prop) != wanted]


def fix_color_settings(scene):
    for _name, owner, prop, wanted in COLOR_SETTINGS:
        if getattr(owner(scene), prop) != wanted:
            setattr(owner(scene), prop, wanted)


def filter_outliners(on):
    """Leaves everything that can't be selected out of the Outliners, or puts it back.

    Every screen remembers whether this changed it, so what the user chose stays.
    """
    old, new = ("ALL", "SELECTABLE") if on else ("SELECTABLE", "ALL")
    for screen in bpy.data.screens:
        if screen.hex_grid_is_filtered == on:
            continue
        is_changed = False
        for area in screen.areas:
            for space in area.spaces:
                if space.type == "OUTLINER" and space.filter_state == old:
                    space.filter_state = new
                    is_changed = True
        screen.hex_grid_is_filtered = on and is_changed


# ---- Comparing and repairing


def repair(scene, check_mesh=True):
    """Puts back everything that isn't like the scene says. Without check_mesh, it skips the slowest part."""
    data = scene.hex_grid
    with _writing():
        _separate(scene)
        _repair_object(scene)
        materials_changed = _repair_materials(data)
        if check_mesh or materials_changed or len(data.mesh.polygons) != 6 * cells.cell_count(data.size):
            _repair_mesh(data)


def _separate(scene):
    """Lets go of everything that another scene uses too, so that the repair makes new ones."""
    data = scene.hex_grid
    shared = _shared_with_others(scene)
    if data.object in shared:
        if data.object in scene.collection.objects[:]:
            scene.collection.objects.unlink(data.object)
        data.object = None
    if data.mesh in shared:
        data.mesh = None
    for color in data.palette:
        if color.material in shared:
            color.material = None


def _shared_with_others(scene):
    """What another scene uses too, because a copy of a scene starts with the grid of the original."""
    others = [other.hex_grid for other in bpy.data.scenes if other != scene and other.hex_grid.exists]
    if not others:
        return set()
    return _datablocks(scene.hex_grid) & set().union(*map(_datablocks, others))


def _datablocks(data):
    return {data.object, data.mesh, *(color.material for color in data.palette)} - {None}


def _repair_object(scene):
    data = scene.hex_grid
    if data.mesh is None:
        data.mesh = bpy.data.meshes.new(NAME)
    if data.object is None:
        data.object = bpy.data.objects.new(NAME, data.mesh)
    grid = data.object
    if grid.data != data.mesh:
        grid.data = data.mesh
    # Only here, because other collections can be hidden or excluded. Looking for the name is quick, but it finds the
    # wrong object if a linked one has the same name.
    objects = scene.collection.objects
    if objects.get(grid.name) != grid and grid not in objects[:]:
        objects.link(grid)
        for collection in scene.collection.children_recursive:
            if grid in collection.objects[:]:
                collection.objects.unlink(grid)
    _repair_name(grid, NAME, bpy.data.objects)
    _repair_name(data.mesh, NAME, bpy.data.meshes)

    if grid.animation_data:
        grid.animation_data_clear()
    if grid.modifiers:
        grid.modifiers.clear()
    if grid.constraints:
        grid.constraints.clear()
    if data.mesh.shape_keys:
        grid.shape_key_clear()
    _repair_state(grid, OBJECT_STATE)
    if grid.matrix_world != Matrix():
        grid.matrix_world = Matrix()

    for view_layer in scene.view_layers:
        if view_layer.objects.active == grid:
            view_layer.objects.active = None
    if grid.mode != "OBJECT" and not bpy.app.timers.is_registered(_leave_mode):
        # Handlers aren't allowed to switch modes.
        bpy.app.timers.register(_leave_mode, first_interval=0)


def _leave_mode():
    for window in bpy.context.window_manager.windows:
        grid = window.scene.hex_grid.object
        if grid and grid.mode != "OBJECT":
            with bpy.context.temp_override(window=window), _writing():
                window.view_layer.objects.active = grid
                bpy.ops.object.mode_set(mode="OBJECT")
                window.view_layer.objects.active = None
            repair(window.scene)


def _repair_materials(data):
    """Returns whether the mesh had other materials, which can also mix up its faces."""
    for number, color in enumerate(data.palette, 1):
        if color.material is None:
            color.material = bpy.data.materials.new(MATERIAL_NAME)
        _repair_name(color.material, f"{MATERIAL_NAME} {number}", bpy.data.materials)
        if not _is_unlit(color.material, color.rgb):
            _make_unlit(color.material, color.rgb)

    for slot in data.object.material_slots:
        if slot.link != "DATA":
            slot.material = None
            slot.link = "DATA"

    wanted = [color.material for color in data.palette]
    if data.mesh.materials[:] == wanted:
        return False
    data.mesh.materials.clear()
    for material in wanted:
        data.mesh.materials.append(material)
    return True


def _repair_mesh(data):
    mesh = data.mesh
    vertices, triangles = cells.mesh_arrays(data.size)
    vertices = vertices * data.scale
    is_same = (
        len(mesh.vertices) == len(vertices)
        and len(mesh.loops) == triangles.size
        and len(mesh.polygons) == len(triangles)
        and np.array_equal(_read(mesh, "position", "vector", vertices), vertices)
        and np.array_equal(_read(mesh, ".corner_vert", "value", triangles), triangles)
    )
    if not is_same:
        mesh.clear_geometry()
        mesh.vertices.add(len(vertices))
        mesh.loops.add(triangles.size)
        mesh.polygons.add(len(triangles))
        mesh.attributes["position"].data.foreach_set("vector", vertices.ravel())
        mesh.attributes[".corner_vert"].data.foreach_set("value", triangles.ravel())
        mesh.polygons.foreach_set("loop_start", np.arange(0, triangles.size, 3, dtype=np.int32))
        mesh.update(calc_edges=True)
    if not is_same or not np.array_equal(_read_face_colors(mesh), _face_colors(data)):
        _write_face_colors(data)


def _face_colors(data):
    return np.repeat(data.read_cells()[: cells.cell_count(data.size)], 6)


def _read_face_colors(mesh):
    colors = np.zeros(len(mesh.polygons), np.int32)
    attribute = mesh.attributes.get("material_index")
    if attribute:
        attribute.data.foreach_get("value", colors)
    return colors


def _write_face_colors(data):
    mesh = data.mesh
    attribute = mesh.attributes.get("material_index") or mesh.attributes.new("material_index", "INT", "FACE")
    attribute.data.foreach_set("value", _face_colors(data))
    mesh.update()


def _read(mesh, attribute, prop, like):
    values = np.empty(like.size, like.dtype)
    mesh.attributes[attribute].data.foreach_get(prop, values)
    return values.reshape(like.shape)


def _repair_name(datablock, wanted, collection):
    # Something else can already have the name, for example the grid of another scene. Then it gets a number.
    if datablock.name != wanted and not (datablock.name.startswith(wanted + ".") and wanted in collection):
        datablock.name = wanted


def _repair_state(datablock, state):
    for prop, wanted in state.items():
        value = getattr(datablock, prop)
        if (tuple(value) if isinstance(wanted, tuple) else value) != wanted:
            setattr(datablock, prop, wanted)


def _remove_unused(materials):
    for material in materials:
        if material and material.users == 0:
            bpy.data.materials.remove(material)


# ---- Materials
#
# This is the only setup that the glTF exporter recognizes as unlit, and it also keeps the cells from lighting up
# other objects:
#
#     Light Path (Is Camera Ray) -> Mix Shader (Factor)
#               Emission (Color) -> Mix Shader (second Shader) -> Material Output (Surface)

UNLIT_NODES = ["EMISSION", "LIGHT_PATH", "MIX_SHADER", "OUTPUT_MATERIAL"]
UNLIT_LINKS = {
    ("LIGHT_PATH", "Is Camera Ray", "MIX_SHADER", 0),
    ("EMISSION", "Emission", "MIX_SHADER", 2),
    ("MIX_SHADER", "Shader", "OUTPUT_MATERIAL", 0),
}


def linear_rgba(rgb):
    return (*Color(channel / 255 for channel in rgb).from_srgb_to_scene_linear(), 1.0)


def _make_unlit(material, rgb):
    _repair_state(material, MATERIAL_STATE)
    material.diffuse_color = linear_rgba(rgb)
    if material.animation_data:
        material.animation_data_clear()
    tree = material.node_tree
    if tree.animation_data:
        tree.animation_data_clear()
    tree.nodes.clear()
    light_path = tree.nodes.new("ShaderNodeLightPath")
    emission = tree.nodes.new("ShaderNodeEmission")
    mix = tree.nodes.new("ShaderNodeMixShader")
    output = tree.nodes.new("ShaderNodeOutputMaterial")
    light_path.location = (-400, 300)
    emission.location = (-400, -100)
    mix.location = (-150, 0)
    output.location = (50, 0)
    emission.inputs["Color"].default_value = linear_rgba(rgb)
    tree.links.new(light_path.outputs["Is Camera Ray"], mix.inputs[0])
    tree.links.new(emission.outputs[0], mix.inputs[2])
    tree.links.new(mix.outputs[0], output.inputs["Surface"])


def _is_unlit(material, rgb):
    tree = material.node_tree
    if sorted(node.type for node in tree.nodes) != UNLIT_NODES or any(node.mute for node in tree.nodes):
        return False
    links = {
        (
            link.from_node.type,
            link.from_socket.name,
            link.to_node.type,
            link.to_node.inputs[:].index(link.to_socket),
        )
        for link in tree.links
    }
    emission = next(node for node in tree.nodes if node.type == "EMISSION")
    return (
        links == UNLIT_LINKS
        and not any(link.is_muted for link in tree.links)
        and emission.inputs["Strength"].default_value == 1
        and _is_close(emission.inputs["Color"].default_value, linear_rgba(rgb))
        and _is_close(material.diffuse_color, linear_rgba(rgb))
        and all(getattr(material, prop) == wanted for prop, wanted in MATERIAL_STATE.items())
        and not material.animation_data
        and not tree.animation_data
    )


def _is_close(a, b):
    return all(abs(x - y) < 1e-6 for x, y in zip(a, b))


# ---- Handlers


def _can_repair(scene):
    # A render reads the scene in the background, so it must not change then.
    return (
        not _is_writing
        and scene.hex_grid.exists
        and scene.is_editable
        and not bpy.app.is_job_running("RENDER")
    )


@persistent
def _on_update(scene, depsgraph):
    global _painted_mesh
    painted_mesh, _painted_mesh = _painted_mesh, None
    if not _can_repair(scene):
        return
    data = scene.hex_grid
    mesh_changed = any(
        update.is_updated_geometry and update.id.original in (data.object, data.mesh) for update in depsgraph.updates
    )
    # Right after painting, the mesh is right, and comparing a big one takes much longer than painting it.
    is_only_painted = data.mesh is not None and data.mesh.session_uid == painted_mesh
    repair(scene, check_mesh=mesh_changed and not is_only_painted)


@persistent
def _on_undo(scene, _depsgraph=None):
    if _can_repair(scene):
        repair(scene)
    # Undo can bring the grid back or take it away, but it doesn't change the Outliner.
    filter_outliners(_any_exists())


@persistent
def _on_save(_path):
    _repair_all()


@persistent
def _on_load(_path):
    _repair_all()
    filter_outliners(_any_exists())


def _on_draw():
    """Finds copied scenes, because Blender doesn't report them. They always get drawn before anybody can use them."""
    scene = bpy.context.scene
    if _can_repair(scene) and _shared_with_others(scene) and not bpy.app.timers.is_registered(_repair_all):
        # Nothing may change while Blender draws.
        bpy.app.timers.register(_repair_all, first_interval=0)


def _check_open_file():
    _on_load(None)


def _any_exists():
    return any(scene.hex_grid.exists for scene in bpy.data.scenes)


def _repair_all():
    # Backwards, because a copied scene comes after its original, and the copy is what should get the new object.
    for scene in reversed(bpy.data.scenes[:]):
        if _can_repair(scene):
            repair(scene)


_draw_handler = None

HANDLERS = (
    ("depsgraph_update_post", _on_update),
    ("undo_post", _on_undo),
    ("redo_post", _on_undo),
    ("save_pre", _on_save),
    ("load_post", _on_load),
)


def register():
    global _draw_handler
    for name, handler in HANDLERS:
        getattr(bpy.app.handlers, name).append(handler)
    _draw_handler = bpy.types.SpaceView3D.draw_handler_add(_on_draw, (), "WINDOW", "PRE_VIEW")
    # While add-ons register, the open file isn't accessible yet.
    bpy.app.timers.register(_check_open_file, first_interval=0)


def unregister():
    bpy.types.SpaceView3D.draw_handler_remove(_draw_handler, "WINDOW")
    for timer in (_check_open_file, _leave_mode, _repair_all):
        if bpy.app.timers.is_registered(timer):
            bpy.app.timers.unregister(timer)
    for name, handler in HANDLERS:
        getattr(bpy.app.handlers, name).remove(handler)
    # Without the add-on, the Outliner is the only place to find the grid. Turning the add-on on filters them again.
    filter_outliners(False)
