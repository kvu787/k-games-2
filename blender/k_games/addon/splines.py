"""Turns the splines of Blender curves into points. It gives the same points as Blender, but also for hidden curves."""

import numpy as np

from .nurbs import Nurbs


def closed(curve):
    """The splines that have an inside."""
    return [spline for spline in curve.splines if spline.use_cyclic_u and _count(spline) >= _smallest(spline)]


def is_open(curve):
    """Whether any spline is missing something to have an inside."""
    return len(closed(curve)) < len(curve.splines)


def points(spline):
    """The (x, y) of all points around a closed spline."""
    if spline.type == "BEZIER":
        return _bezier(spline)
    if spline.type == "POLY":
        return _controls(spline)[:, :2]
    nurbs = make_nurbs(spline)
    return nurbs.points(nurbs.samples(spline.resolution_u))


def make_nurbs(spline, place=lambda points: points):
    """The exact curve of a closed NURBS spline. If place() moves its control points, the whole curve moves with them."""
    controls = _controls(spline)
    mode = "BEZIER" if spline.use_bezier_u else "ENDPOINT" if spline.use_endpoint_u else "UNIFORM"
    return Nurbs(place(controls[:, :2]), controls[:, 3], spline.order_u, mode)


def _count(spline):
    return len(spline.bezier_points if spline.type == "BEZIER" else spline.points)


def _smallest(spline):
    if spline.type == "BEZIER":
        return 2
    return max(3, spline.order_u) if spline.type == "NURBS" else 3


def _controls(spline):
    """The x, y, z and weight of all points."""
    controls = np.empty(len(spline.points) * 4, np.float32)
    spline.points.foreach_get("co", controls)
    return controls.reshape(-1, 4).astype(np.float64)


def _bezier(spline):
    count = len(spline.bezier_points)
    corners, left, right = (np.empty(count * 3, np.float32) for _ in range(3))
    for name, values in (("co", corners), ("handle_left", left), ("handle_right", right)):
        spline.bezier_points.foreach_get(name, values)
    corners, left, right = (values.reshape(-1, 3)[:, None, :2].astype(np.float64) for values in (corners, left, right))
    t = (np.arange(spline.resolution_u) / spline.resolution_u)[None, :, None]
    result = (1 - t) ** 3 * corners
    result = result + 3 * (1 - t) ** 2 * t * right
    result = result + 3 * (1 - t) * t**2 * np.roll(left, -1, 0)
    result = result + t**3 * np.roll(corners, -1, 0)
    return result.reshape(-1, 2)
