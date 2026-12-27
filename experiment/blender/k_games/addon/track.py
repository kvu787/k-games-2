"""What track layers look like.

A track is made of closed NURBS curves. The largest one is the edge of the road, and the others are islands in it. The
barriers lie along all of them, on the side away from the road. They're below the road, so they never cover it.
"""

import functools
import math

import bpy
import numpy as np

from . import barriers, objects, splines
from .fills import Fills, area, contains, crossings

# Bigger sudden turns than this, in degrees, are corners.
SHARP = 1.0
# The size of a new track.
ROAD_RADIUS = 40
ISLAND_RADIUS = 28


def key(layer):
    return (_outline_key(layer), layer.road_color, layer.barrier_color_1, layer.barrier_color_2)


def fills(layer):
    track = _read(layer)
    colors = layer.barrier_color_1, layer.barrier_color_2
    road = Fills.make([(layer.road_color, [barrier.edge[:-1] for barrier in track.barriers])])
    return Fills.join([*(barrier.fills(colors) for barrier in track.barriers), road])


def outlines(layer):
    return fills(layer).outlines()


def shape_at(layer, x, y):
    """The object with the innermost curve around a place, or None."""
    around = [loop for loop in _read(layer).found if contains([loop.points], (x, y))[0]]
    return around[-1].shape if around else None


def has_road(layer):
    return bool(_read(layer).loops)


def warnings(layer):
    """What the user should know about the objects in the layer."""
    result = [f"{object.name}: only curves can be part of a track" for object in objects.unusable_in_layer(layer)]
    result += [f"{shape.name}: modifiers have no effect" for shape in objects.in_layer(layer) if shape.modifiers]
    track = _read(layer)
    if not track.loops:
        result.append("The road needs a closed NURBS curve")
    # Several splines of an object can have the same problem.
    return list(dict.fromkeys(result + track.problems + track.flaws))


def new_ring(name, radius):
    """A new object with a round NURBS curve."""
    curve = bpy.data.curves.new(name, "CURVE")
    curve.dimensions = "2D"
    curve.resolution_u = 24
    spline = curve.splines.new("NURBS")
    count = 8
    spline.points.add(count - 1)
    for number, point in enumerate(spline.points):
        turn = 2 * math.pi * number / count
        # The curve cuts the corners between its control points, so these have to be further out.
        reach = radius * 3 / (2 + math.cos(2 * math.pi / count))
        point.co = (reach * math.cos(turn), reach * math.sin(turn), 0, 1)
        point.select = True
    spline.use_cyclic_u = True
    spline.order_u = 4
    spline.resolution_u = curve.resolution_u
    return bpy.data.objects.new(name, curve)


# ---- Reading


def _outline_key(layer):
    shapes = tuple(objects.key(shape) for shape in objects.in_layer(layer))
    return layer.barrier_width, layer.barrier_length, layer.precision, shapes


def _read(layer):
    if layer.collection is None:
        return _Track(layer)
    return objects.remember(layer.collection, _outline_key(layer), lambda: _Track(layer))


class _Loop:
    """One closed curve."""

    def __init__(self, shape, spline):
        self.shape = shape
        # Moving the control points instead of the finished barrier keeps its width the same if the object is scaled.
        self.nurbs = splines.make_nurbs(spline, lambda points: objects.to_world(shape, points))
        # Good enough to see where it is.
        self.points = self.nurbs.points(self.nurbs.samples(barriers.STEPS))
        self.area = area(self.points)


class _Track:
    def __init__(self, layer):
        # Every usable curve, from the largest to the smallest.
        self.found = []
        # The ones that the track has. The first is the road.
        self.loops = []
        # Why some curves are missing.
        self.problems = []
        for shape in objects.in_layer(layer):
            for spline in shape.data.splines:
                problem = _problem(spline)
                loop = None if problem else _Loop(shape, spline)
                if loop and not abs(loop.area) > 1e-9 * np.ptp(loop.points, 0).max() ** 2:
                    problem = "the curve has no inside"
                if problem:
                    self.problems.append(f"{shape.name}: {problem}")
                else:
                    self.found.append(loop)
        self.found.sort(key=lambda loop: -abs(loop.area))
        for loop in self.found:
            if self.loops and not contains([self.loops[0].points], loop.points).any():
                self.problems.append(f"{loop.shape.name}: it's outside of the road")
            elif any(contains([island.points], loop.points).all() for island in self.loops[1:]):
                self.problems.append(f"{loop.shape.name}: it's inside of another island")
            else:
                self.loops.append(loop)

        self.barriers = []
        for number, loop in enumerate(self.loops):
            # The outside of a counterclockwise curve is on its right. An island has its barrier inside.
            is_right = (loop.area > 0) == (number == 0)
            width = layer.barrier_width if is_right else -layer.barrier_width
            self.barriers.append(barriers.make(loop.nurbs, width, layer.barrier_length, layer.precision))

    @functools.cached_property
    def flaws(self):
        """What's wrong with the curves that the track has. Drawing the track doesn't need this."""
        result = [f"{loop.shape.name}: it has a sharp corner" for loop in self.loops if loop.nurbs.turns().max() > SHARP]
        for a, b in sorted(crossings([barrier.edge[:-1] for barrier in self.barriers])):
            names = [self.loops[number].shape.name for number in (a, b)]
            result.append(f"{names[0]}: it crosses itself" if names[0] == names[1] else f"{' and '.join(names)} cross")
        if any(len(barrier.cuts) - 1 > barriers.MAX_PIECES for barrier in self.barriers):
            result.append("There are too many barriers to make them that short")
        return result


def _problem(spline):
    """Why a spline can't be part of a track, or None."""
    if spline.type != "NURBS":
        return "it has to be a NURBS curve"
    if not spline.use_cyclic_u:
        return "the curve isn't closed"
    fewest = max(3, spline.order_u)
    if len(spline.points) < fewest:
        return f"it needs at least {fewest} points"
    if spline.order_u < 3:
        return "the order has to be 3 or higher"
    if any(point.co[3] <= 0 for point in spline.points):
        return "all weights have to be above 0"
    return None
