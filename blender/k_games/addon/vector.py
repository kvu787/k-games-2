"""What vector layers look like, and the order of their shapes.

A shape is a mesh or curve object. Shapes are on top of each other like layers, so each one covers the ones below.
"""

from . import objects, splines
from .fills import Fills


def key(layer):
    return tuple(objects.key(shape) for shape in shapes(layer))


def fills(layer):
    return Fills.join([objects.read(shape) for shape in shapes(layer)])


def outlines(layer):
    return fills(layer).outlines()


def shapes(layer):
    """All shapes from the bottom to the top. New ones have no number yet, and belong to the top."""

    def place(shape):
        # A duplicate has the same number as the original, but a bigger session_uid, so it's right above it.
        return shape.k_games.order == 0, shape.k_games.order, shape.session_uid

    return sorted(objects.in_layer(layer), key=place)


def repair_order(layer):
    """Gives every shape its own number, starting with 1."""
    _number(shapes(layer))


def _number(ordered):
    for number, shape in enumerate(ordered, 1):
        if shape.k_games.order != number and shape.is_editable:
            shape.k_games.order = number


def arrange(layer, chosen, where):
    """Moves some shapes to the TOP or BOTTOM, or one step UP or DOWN. Returns whether that changed anything."""
    ordered = shapes(layer)
    before = list(ordered)
    if where in {"TOP", "BOTTOM"}:
        ordered.sort(key=lambda shape: (shape in chosen) == (where == "TOP"))
    else:
        # From the end that they move to, so that chosen shapes next to each other stay together.
        places = range(len(ordered) - 2, -1, -1) if where == "UP" else range(1, len(ordered))
        step = 1 if where == "UP" else -1
        for place in places:
            if ordered[place] in chosen and ordered[place + step] not in chosen:
                ordered[place], ordered[place + step] = ordered[place + step], ordered[place]
    _number(ordered)
    return ordered != before


def shape_at(layer, x, y):
    """The topmost shape that covers a place, or None."""
    for shape in reversed(shapes(layer)):
        if objects.read(shape).at(x, y) is not None:
            return shape
    return None


def warnings(layer):
    """What the user should know about the objects in the layer."""
    result = [f"{object.name} can't be a shape" for object in objects.unusable_in_layer(layer)]
    for shape in shapes(layer):
        if shape.modifiers:
            result.append(f"{shape.name}: modifiers have no effect")
        if shape.type == "CURVE" and splines.is_open(shape.data):
            result.append(f"{shape.name}: only closed curves are filled")
        elif shape.type == "MESH" and not len(objects.read(shape).sizes):
            result.append(f"{shape.name}: only faces are filled")
    return result
