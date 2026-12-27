"""Puts the picture into glTF files, as one mesh for all visible layers.

Blender's own exporter does the work. It looks for the three names with glTF2 in every add-on. Before an export, this
makes a temporary mesh, and afterwards, it removes that again.
"""

import bpy
import numpy as np

from . import fills, picture

# The temporary meshes by session_uid, each with the name of the picture that it stands for.
_temporary = {}


def flat_mesh(scene_data):
    """The vertices, triangles and palette colors of what's visible."""
    # The list starts with the topmost layer.
    visible = [layer for layer in scene_data.layers[:][::-1] if layer.visible]
    outlines = [picture.CONTENTS[layer.type].outlines(layer) for layer in visible]
    return fills.flatten(fills.Outlines.join(outlines))


def glTF2_pre_export_callback(settings):
    _clean_up()
    # The exporter doesn't call the other function if it fails, but this runs in any case.
    bpy.app.timers.register(_clean_up, first_interval=0)
    scenes = [bpy.context.scene] if settings["gltf_active_scene"] else bpy.data.scenes[:]
    with picture.writing():
        for scene in scenes:
            if scene.k_games.exists and scene.is_editable:
                _add_mesh(scene)


def glTF2_post_export_callback(_settings):
    _clean_up()


class glTF2ExportUserExtension:
    def gather_tree_filter_tag_hook(self, tree, _settings):
        """Leaves out what only shows the picture in Blender."""
        ours = set()
        for scene in bpy.data.scenes:
            ours.add(scene.k_games.object)
            for layer in scene.k_games.layers:
                if layer.collection:
                    # The exporter can also make nodes for collections.
                    ours |= {layer.collection, *layer.collection.children_recursive, *layer.collection.all_objects}
        for node in tree.nodes.values():
            if node.blender_object is not None and node.blender_object in ours:
                node.keep_tag = False

    def gather_node_hook(self, node, blender_object, _settings):
        # The exporter can also make nodes for collections, and those have no data.
        mesh = getattr(blender_object, "data", None)
        if mesh and mesh.session_uid in _temporary:
            node.name = node.mesh.name = _temporary[mesh.session_uid]


def _add_mesh(scene):
    scene_data = scene.k_games
    vertices, triangles, colors = flat_mesh(scene_data)
    if not len(triangles):
        return
    mesh = bpy.data.meshes.new(picture.NAME)
    _temporary[mesh.session_uid] = scene_data.object.name
    mesh.from_pydata(np.pad(vertices, ((0, 0), (0, 1))), (), triangles, shade_flat=False)
    for color in scene_data.palette:
        mesh.materials.append(color.material)
    mesh.polygons.foreach_set("material_index", colors.astype(np.int32))
    mesh.update()
    scene.collection.objects.link(bpy.data.objects.new(picture.NAME, mesh))


def _clean_up():
    with picture.writing():
        for mesh in bpy.data.meshes[:]:
            if mesh.session_uid in _temporary:
                # This also removes its object.
                bpy.data.meshes.remove(mesh)
    _temporary.clear()


def register():
    pass


def unregister():
    if bpy.app.timers.is_registered(_clean_up):
        bpy.app.timers.unregister(_clean_up)
    _clean_up()
