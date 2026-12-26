"""What the buttons, tools and properties do with the layers and the palette."""

import numpy as np

from . import data, picture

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
# What a copy of a layer has in common with the original, besides its type.
COPIED = ("visible", "locked", "size", "scale", "cells")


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
        picture.repair(scene)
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
        picture.repair(scene)
    return layer


def remove(scene):
    """Removes the active layer. Without layers, only the palette stays."""
    scene_data = scene.k_games
    with picture.writing():
        scene_data.layers.remove(scene_data.active)
        scene_data.active = max(0, min(scene_data.active, len(scene_data.layers) - 1))
        if scene_data.exists:
            picture.repair(scene)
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
    picture.changed(scene)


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


# ---- Palette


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
        for layer in scene_data.layers:
            if layer.type == "HEX":
                layer.write_cells(_without(layer.read_cells(), index))
        material = scene_data.palette[index].material
        scene_data.palette.remove(index)
        # This has to be gone before the repair, which gives its name to the next color.
        scene_data.grease_pencil.materials.clear()
        picture.remove_unused([material])
        picture.repair(scene)


def _without(colors, index):
    return np.where(colors == index, 0, colors - (colors > index))
