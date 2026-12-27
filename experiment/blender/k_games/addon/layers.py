"""What the buttons, tools and properties do with the layers and the palette."""

import bpy
import numpy as np

from . import data, objects, picture, track, vector
from .repairs import repair_materials

START_PALETTE = ((76, 175, 80), (140, 140, 140), (33, 150, 243), (230, 195, 92))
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
TRACK_COLORS = {
    "road_color": START_PALETTE[1],
    "barrier_color_1": (246, 30, 34),
    "barrier_color_2": (246, 252, 255),
}
# What a copy of a layer has in common with the original, besides its type.
COPIED = ("visible", "locked", "size", "scale", "cells", "barrier_width", "barrier_length", "precision", *TRACK_COLORS)


# ---- Layers


def add(scene, layer_type):
    """Adds a layer above the active one, and makes it active."""
    scene_data = scene.k_games
    is_first = not scene_data.exists
    with picture.writing():
        if not scene_data.palette:
            for rgb in START_PALETTE:
                scene_data.palette.add().rgb = rgb
        if is_first:
            picture.fix_color_settings(scene)
        label = next(label for name, label, *_ in data.LAYER_TYPES if name == layer_type)
        layer = _insert(scene_data, _free_name(scene_data, f"{label} Layer"), max(0, scene_data.active))
        layer.type = layer_type
        if layer_type == "TRACK":
            for part, rgb in TRACK_COLORS.items():
                setattr(layer, part, _find_color(scene_data, rgb))
            layer.collection = bpy.data.collections.new(layer.name)
            for name, radius in (("Road", track.ROAD_RADIUS), ("Island", track.ISLAND_RADIUS)):
                layer.collection.objects.link(track.new_ring(name, radius))
        picture.repair(scene)
        objects.make_active(scene)
    if is_first:
        picture.filter_outliners(True)
    return layer


def duplicate(scene):
    """Puts a copy of the active layer above it, and makes the copy active."""
    scene_data = scene.k_games
    with picture.writing():
        place = scene_data.active
        name = _free_name(scene_data, scene_data.active_layer.name)
        # Adding a layer can move the others in memory, so the original has to be looked up again.
        layer = _insert(scene_data, name, place)
        original = scene_data.layers[place + 1]
        layer.type = original.type
        for prop in COPIED:
            setattr(layer, prop, getattr(original, prop))
        if original.collection:
            layer.collection = objects.copy(original.collection)
        picture.repair(scene)
        objects.make_active(scene)
    return layer


def remove(scene):
    """Removes the active layer. Without layers, only the palette stays."""
    scene_data = scene.k_games
    with picture.writing():
        objects.remove(scene_data.active_layer)
        scene_data.layers.remove(scene_data.active)
        scene_data.active = max(0, min(scene_data.active, len(scene_data.layers) - 1))
        if scene_data.exists:
            picture.repair(scene)
            objects.make_active(scene)
        else:
            picture.delete(scene)
    if not scene_data.exists:
        picture.filter_outliners(picture.any_exists())


def move(scene, step):
    """Moves the active layer: -1 is up, 1 is down."""
    scene_data = scene.k_games
    place = scene_data.active + step
    if 0 <= place < len(scene_data.layers):
        with picture.writing():
            scene_data.layers.move(scene_data.active, place)
            scene_data.active = place
            picture.repair(scene)


def activated(scene):
    """Runs whenever another layer becomes the active one."""
    if scene.k_games.exists and not picture.is_writing():
        with picture.writing():
            picture.repair(scene, compare=False)
            objects.make_active(scene)


def _insert(scene_data, name, place):
    layer = scene_data.layers.add()
    layer.name = name
    scene_data.layers.move(len(scene_data.layers) - 1, place)
    scene_data.active = place
    return scene_data.layers[place]


def _free_name(scene_data, wanted):
    """The name, with a number at the end if another layer already has it."""
    used = {layer.name for layer in scene_data.layers}
    base = wanted.rstrip("0123456789").rstrip() or wanted
    return next(name for name in (wanted, *(f"{base} {number}" for number in range(2, 9999))) if name not in used)


# ---- Cells


def paint(scene, layer, numbers, color):
    """Gives cells a color, which can also be data.EMPTY. Returns whether that changed anything."""
    colors = layer.read_cells()
    if np.all(colors[numbers] == color):
        return False
    colors[numbers] = color
    set_cells(scene, layer, colors)
    return True


def set_cells(scene, layer, colors):
    with picture.writing():
        layer.write_cells(colors)
        picture.repair_drawings(scene)


# ---- Shapes


def recolor(context, color):
    """Gives a color to what's selected in the active layer: whole objects, or faces of a mesh in Edit Mode.

    Returns whether that changed anything.
    """
    layer = context.scene.k_games.active_layer
    if layer is None or layer.type != "VECTOR":
        return False
    is_editing = context.mode != "OBJECT"
    chosen = context.objects_in_mode if is_editing else context.selected_objects
    shapes = [shape for shape in vector.shapes(layer) if shape in chosen[:]]
    with picture.writing():
        # A list, because it has to be done for all of them, also after the first one that changes.
        is_changed = any([objects.set_color(shape, color, only_selected=is_editing) for shape in shapes])
        if is_changed:
            picture.repair(context.scene, compare=False)
    return is_changed


def arrange(context, where):
    """Moves the selected shapes in the active layer: UP, DOWN, TOP or BOTTOM. Returns whether that changed anything."""
    with picture.writing():
        is_changed = vector.arrange(context.scene.k_games.active_layer, context.selected_objects[:], where)
        picture.repair(context.scene, compare=False)
    return is_changed


# ---- Tracks


def set_track_color(scene, part, color):
    """Gives the road or a barrier another color. Returns whether that changed anything."""
    layer = scene.k_games.active_layer
    if getattr(layer, part) == color:
        return False
    # This also updates the picture.
    setattr(layer, part, color)
    return True


# ---- Palette


def _find_color(scene_data, rgb):
    """The place of a color in the palette. If it isn't there yet, it gets added."""
    colors = [tuple(color.rgb) for color in scene_data.palette]
    if rgb not in colors:
        if len(colors) == data.MAX_COLORS:
            return 0
        scene_data.palette.add().rgb = rgb
        return len(colors)
    return colors.index(rgb)


def add_color(scene):
    """Adds a color that isn't in the palette yet, and returns its place."""
    scene_data = scene.k_games
    used = {tuple(color.rgb) for color in scene_data.palette}
    with picture.writing():
        color = scene_data.palette.add()
        color.rgb = next((rgb for rgb in START_PALETTE + MORE_COLORS if rgb not in used), (255, 255, 255))
        picture.repair(scene)
    return len(scene_data.palette) - 1


def remove_color(scene, index):
    """Removes a color. Everything that has it gets the first color, also hidden cells."""
    scene_data = scene.k_games
    with picture.writing():
        drawn = [scene_data.object]
        for layer in scene_data.layers:
            if layer.type == "HEX":
                layer.write_cells(_without(layer.read_cells(), index))
            if layer.type == "TRACK":
                for part in TRACK_COLORS:
                    setattr(layer, part, int(_without(getattr(layer, part), index)))
            for object in objects.in_layer(layer):
                if object.type == "CURVE":
                    object.k_games.color = int(_without(object.k_games.color, index))
                else:
                    drawn.append(object)
        # Several objects can have the same mesh.
        for mesh in {object.data for object in drawn[1:]}:
            objects.change_colors(mesh, lambda colors: _without(colors, index).astype(np.int32))
        material = scene_data.palette[index].material
        scene_data.palette.remove(index)
        # The material has to be gone before the repair, which gives its name to the next color.
        for object in drawn:
            repair_materials(object, scene_data)
        picture.remove_unused([material])
        picture.repair(scene)


def _without(colors, index):
    return np.where(colors == index, 0, colors - (colors > index))
