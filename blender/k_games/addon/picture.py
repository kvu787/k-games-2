"""Shows the layers: makes a Grease Pencil object and its materials from what's stored in the scene.

Grease Pencil can draw things on top of each other that are all at the same height. So every layer is at exactly
z = 0, and the order of the layers decides what covers what.

Whenever Blender reports a change, repair() compares everything with the scene, and puts back whatever is different.
So nothing but this add-on can change the picture for good.
"""

import contextlib

import bpy
import numpy as np
from bpy.app.handlers import persistent
from mathutils import Color, Matrix

from . import hexes

NAME = "k-games"
# Blender leaves names with a dot out of its menus. So nobody picks these for another object by accident.
MATERIAL_NAME = ".k-games"
# The first one that Blender allows, because a drawing is visible from its frame on.
FRAME = -1048574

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

GREASE_PENCIL_STATE = {"stroke_depth_order": "2D"}

DRAWN_LAYER_STATE = {
    "opacity": 1.0,
    "tint_factor": 0.0,
    "radius_offset": 0.0,
    "use_lights": False,
    "use_masks": False,
    "parent": None,
    "translation": (0, 0, 0),
    "rotation": (0, 0, 0),
    "scale": (1, 1, 1),
    "viewlayer_render": "",
    "blend_mode": "REGULAR",
}

MATERIAL_STATE = {
    "surface_render_method": "DITHERED",
    "use_backface_culling": False,
}

FILL_STATE = {
    "hide": False,
    "show_stroke": False,
    "show_fill": True,
    "fill_style": "SOLID",
    "mix_factor": 0.0,
    "use_fill_holdout": False,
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

# What the layers of each type look like. Each module has these functions:
#     key(layer)         Something that's different whenever the layer looks different
#     fills(layer)       What to show, as Fills
#     outlines(layer)    The same for flatten(), as Outlines
CONTENTS = {"HEX": hexes}

_is_writing = False
# The session_uid of the Grease Pencil data that was just written, until Blender reports that with its next update.
_just_written = None
# What each drawing shows, as the key of its layer, by the session_uid of the Grease Pencil data. If that hasn't
# changed, there's no need to compare the whole drawing.
_shown = {}


@contextlib.contextmanager
def writing():
    """Keeps the handlers from reacting to changes that this add-on makes."""
    global _is_writing
    before = _is_writing
    _is_writing = True
    try:
        yield
    finally:
        _is_writing = before


# ---- What the other modules use


def changed(scene):
    """Runs whenever a property changes that has to do with the picture."""
    if scene.k_games.exists and not _is_writing:
        repair(scene)


def delete(scene):
    """Removes everything that repair() makes."""
    scene_data = scene.k_games
    with writing():
        _separate(scene)
        materials = [color.material for color in scene_data.palette]
        if scene_data.object:
            bpy.data.objects.remove(scene_data.object)
        if scene_data.grease_pencil:
            bpy.data.grease_pencils.remove(scene_data.grease_pencil)
        for color in scene_data.palette:
            color.material = None
        remove_unused(materials)


def remove_unused(materials):
    for material in materials:
        if material and material.users == 0:
            bpy.data.materials.remove(material)


def any_exists():
    return any(scene.k_games.exists for scene in bpy.data.scenes)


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
        if screen.k_games_is_filtered == on:
            continue
        is_changed = False
        for area in screen.areas:
            for space in area.spaces:
                if space.type == "OUTLINER" and space.filter_state == old:
                    space.filter_state = new
                    is_changed = True
        screen.k_games_is_filtered = on and is_changed


# ---- Comparing and repairing


def repair(scene, compare=True):
    """Puts back everything that isn't like the scene says.

    Without compare, it trusts the drawings of layers that didn't change, because comparing them is the slowest part.
    """
    with writing():
        _separate(scene)
        _repair_object(scene)
        _repair_materials(scene.k_games)
        repair_drawings(scene, compare)


def repair_drawings(scene, compare=False):
    global _just_written
    scene_data = scene.k_games
    grease_pencil = scene_data.grease_pencil
    # The list starts with the topmost layer, but Grease Pencil starts at the bottom.
    layers = scene_data.layers[:][::-1]
    if _repair_drawn_layers(grease_pencil, layers):
        compare = True
    shown = _shown.get(grease_pencil.session_uid, ())
    keys = []
    for place, (layer, drawn) in enumerate(zip(layers, grease_pencil.layers)):
        contents = CONTENTS[layer.type]
        keys.append((layer.type, contents.key(layer)))
        is_known = place < len(shown) and shown[place] == keys[-1]
        if (compare or not is_known) and _write_drawing(drawn.frames[0].drawing, contents.fills(layer)):
            grease_pencil.update_tag()
            _just_written = grease_pencil.session_uid
    _shown[grease_pencil.session_uid] = keys


def _separate(scene):
    """Lets go of everything that another scene uses too, so that the repair makes new ones."""
    scene_data = scene.k_games
    shared = shared_with_others(scene)
    if scene_data.object in shared:
        if scene_data.object in scene.collection.objects[:]:
            scene.collection.objects.unlink(scene_data.object)
        scene_data.object = None
    if scene_data.grease_pencil in shared:
        scene_data.grease_pencil = None
    for color in scene_data.palette:
        if color.material in shared:
            color.material = None


def shared_with_others(scene):
    """What another scene uses too, because a copy of a scene starts with the picture of the original."""
    others = [other.k_games for other in bpy.data.scenes if other != scene and other.k_games.exists]
    if not others:
        return set()
    return _datablocks(scene.k_games) & set().union(*map(_datablocks, others))


def _datablocks(scene_data):
    materials = (color.material for color in scene_data.palette)
    return {scene_data.object, scene_data.grease_pencil, *materials} - {None}


def _repair_object(scene):
    scene_data = scene.k_games
    if scene_data.grease_pencil is None:
        scene_data.grease_pencil = bpy.data.grease_pencils.new(NAME)
    if scene_data.object is None:
        scene_data.object = bpy.data.objects.new(NAME, scene_data.grease_pencil)
    picture = scene_data.object
    if picture.data != scene_data.grease_pencil:
        picture.data = scene_data.grease_pencil
    # Only here, because other collections can be hidden or excluded. Looking for the name is quick, but it finds the
    # wrong object if a linked one has the same name.
    objects = scene.collection.objects
    if objects.get(picture.name) != picture and picture not in objects[:]:
        objects.link(picture)
        for collection in scene.collection.children_recursive:
            if picture in collection.objects[:]:
                collection.objects.unlink(picture)
    repair_name(picture, NAME, bpy.data.objects)
    repair_name(scene_data.grease_pencil, NAME, bpy.data.grease_pencils)

    for datablock in (picture, scene_data.grease_pencil):
        if datablock.animation_data:
            datablock.animation_data_clear()
    for extras in (picture.modifiers, picture.constraints, picture.shader_effects):
        if extras:
            extras.clear()
    repair_state(picture, OBJECT_STATE)
    if picture.matrix_world != Matrix():
        picture.matrix_world = Matrix()

    for view_layer in scene.view_layers:
        if view_layer.objects.active == picture:
            view_layer.objects.active = None
        if picture.hide_get(view_layer=view_layer):
            picture.hide_set(False, view_layer=view_layer)
    if picture.mode != "OBJECT" and not bpy.app.timers.is_registered(_leave_mode):
        # Handlers aren't allowed to switch modes.
        bpy.app.timers.register(_leave_mode, first_interval=0)


def _leave_mode():
    for window in bpy.context.window_manager.windows:
        picture = window.scene.k_games.object
        if picture and picture.mode != "OBJECT":
            with bpy.context.temp_override(window=window), writing():
                window.view_layer.objects.active = picture
                bpy.ops.object.mode_set(mode="OBJECT")
                window.view_layer.objects.active = None
            repair(window.scene)


def _repair_materials(scene_data):
    for number, color in enumerate(scene_data.palette, 1):
        if color.material is None:
            color.material = bpy.data.materials.new(MATERIAL_NAME)
        repair_name(color.material, f"{MATERIAL_NAME} {number}", bpy.data.materials)
        _repair_fill(color.material, color.rgb)
        if not is_unlit(color.material, color.rgb):
            _make_unlit(color.material, color.rgb)

    for slot in scene_data.object.material_slots:
        if slot.link != "DATA":
            slot.material = None
            slot.link = "DATA"
    repair_slots(scene_data.grease_pencil, scene_data)


def repair_slots(datablock, scene_data):
    """Gives something the whole palette as its materials."""
    wanted = [color.material for color in scene_data.palette]
    if datablock.materials[:] != wanted:
        datablock.materials.clear()
        for material in wanted:
            datablock.materials.append(material)


def repair_name(datablock, wanted, collection):
    # Something else can already have the name, for example the picture of another scene. Then it gets a number.
    if datablock.name != wanted and not (datablock.name.startswith(wanted + ".") and wanted in collection):
        datablock.name = wanted


def repair_state(datablock, state):
    for prop, wanted in state.items():
        value = getattr(datablock, prop)
        if (tuple(value) if isinstance(wanted, tuple) else value) != wanted:
            setattr(datablock, prop, wanted)


# ---- Drawings


def _repair_drawn_layers(grease_pencil, layers):
    """Makes one Grease Pencil layer with one frame for each layer. Returns whether drawings could be wrong now."""
    repair_state(grease_pencil, GREASE_PENCIL_STATE)
    is_changed = False
    for group in grease_pencil.layer_groups[:]:
        grease_pencil.layer_groups.remove(group)
        is_changed = True
    while len(grease_pencil.layers) > len(layers):
        grease_pencil.layers.remove(grease_pencil.layers[-1])
        is_changed = True
    while len(grease_pencil.layers) < len(layers):
        grease_pencil.layers.new(NAME)
        is_changed = True
    for layer, drawn in zip(layers, grease_pencil.layers):
        repair_state(drawn, DRAWN_LAYER_STATE | {"hide": not layer.visible})
        if [frame.frame_number for frame in drawn.frames] != [FRAME]:
            for number in [frame.frame_number for frame in drawn.frames]:
                drawn.frames.remove(number)
            drawn.frames.new(FRAME)
            is_changed = True
    return is_changed


def _attributes(fills):
    """The attributes of a drawing: type, domain, property and values. Every loop is a stroke."""
    positions = np.zeros((len(fills.points), 3), np.float32)
    positions[:, :2] = fills.points
    return {
        "position": ("FLOAT_VECTOR", "POINT", "vector", positions.ravel()),
        # Blender draws a line around every fill, even if the material says not to. Without a radius, it's invisible.
        "radius": ("FLOAT", "POINT", "value", np.zeros(len(fills.points), np.float32)),
        "curve_type": ("INT8", "CURVE", "value", np.ones(len(fills.sizes), np.int8)),
        "cyclic": ("BOOLEAN", "CURVE", "value", np.ones(len(fills.sizes), bool)),
        "material_index": ("INT", "CURVE", "value", fills.colors[fills.fills]),
        # Strokes with the same number are one fill, and 0 isn't filled.
        "fill_id": ("INT", "CURVE", "value", fills.fills + 1),
    }


def _write_drawing(drawing, fills):
    """Makes a drawing show the fills, and returns whether it showed something else before."""
    wanted = _attributes(fills)
    count = drawing.attributes.domain_size("CURVE")
    # Without strokes, Blender claims that there's one offset, but fails to read it.
    offsets = np.zeros(count + 1, np.int32)
    if count:
        drawing.curve_offsets.foreach_get("value", offsets)
    is_new = not np.array_equal(np.diff(offsets), fills.sizes if len(fills.sizes) else [0])
    if is_new:
        if count:
            drawing.remove_strokes()
        if len(fills.sizes):
            drawing.add_strokes(fills.sizes.tolist())
    is_changed = is_new
    for name in [attribute.name for attribute in drawing.attributes if attribute.name not in wanted]:
        drawing.attributes.remove(drawing.attributes[name])
        is_changed = True
    if not len(fills.sizes):
        return is_changed
    is_moved = is_new
    for name, (kind, domain, prop, values) in wanted.items():
        attribute = drawing.attributes.get(name)
        if attribute and (attribute.data_type, attribute.domain) != (kind, domain):
            drawing.attributes.remove(attribute)
            attribute = None
        if attribute and not is_new:
            before = np.empty_like(values)
            attribute.data.foreach_get(prop, before)
            if np.array_equal(before, values):
                continue
        if not attribute:
            attribute = drawing.attributes.new(name, kind, domain)
        attribute.data.foreach_set(prop, values)
        is_changed = True
        is_moved |= name != "material_index"
    if is_moved:
        drawing.tag_positions_changed()
    return is_changed


# ---- Materials
#
# Each material has two sides. Grease Pencil uses the color of its fill. The nodes are for the mesh in glTF files.
# This is the only setup that the glTF exporter recognizes as unlit:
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


def _repair_fill(material, rgb):
    if not material.is_grease_pencil:
        bpy.data.materials.create_gpencil_data(material)
    repair_state(material.grease_pencil, FILL_STATE)
    if not _is_close(material.grease_pencil.fill_color, linear_rgba(rgb)):
        material.grease_pencil.fill_color = linear_rgba(rgb)

def _make_unlit(material, rgb):
    repair_state(material, MATERIAL_STATE)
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


def is_unlit(material, rgb):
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
        and scene.k_games.exists
        and scene.is_editable
        and not bpy.app.is_job_running("RENDER")
    )


@persistent
def _on_update(scene, depsgraph):
    global _just_written
    just_written, _just_written = _just_written, None
    if not _can_repair(scene):
        return
    drawn = scene.k_games.object, scene.k_games.grease_pencil
    is_changed = any(update.is_updated_geometry and update.id.original in drawn for update in depsgraph.updates)
    # Right after this add-on wrote a drawing, it's right, and comparing a big one takes longer than painting it.
    is_own_change = drawn[1] is not None and drawn[1].session_uid == just_written
    repair(scene, compare=is_changed and not is_own_change)
    # Blender doesn't report what changes in here.
    _just_written = None


@persistent
def _on_undo(scene, _depsgraph=None):
    if _can_repair(scene):
        repair(scene)
    # Undo can bring the layers back or take them away, but it doesn't change the Outliner.
    filter_outliners(any_exists())


@persistent
def _on_save(_path):
    _repair_all()


@persistent
def _on_load(_path):
    _repair_all()
    filter_outliners(any_exists())


def _on_draw():
    """Finds copied scenes, because Blender doesn't report them. They always get drawn before anybody can use them."""
    scene = bpy.context.scene
    if _can_repair(scene) and shared_with_others(scene) and not bpy.app.timers.is_registered(_repair_all):
        # Nothing may change while Blender draws.
        bpy.app.timers.register(_repair_all, first_interval=0)


def _check_open_file():
    _on_load(None)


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
    # Without the add-on, the Outliner is the only place to find the picture. Turning the add-on on filters them again.
    filter_outliners(False)
