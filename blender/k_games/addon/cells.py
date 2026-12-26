"""The math of the grid. Nothing in here knows about Blender.

A cell has a number and a coordinate (q, r). Numbers go ring by ring from the center, so a cell's number
never depends on the size of the grid: a grid of size n is always the first cell_count(n) cells. That's
why resizing never touches the colors.

The cells have a corner at the top. All lengths in here are in units of the distance from the center of a cell to
its corners, which is the scale of the grid:

    x = sqrt(3) * (q + r / 2)
    y = 3 / 2 * r
"""

import functools
import math

import numpy as np

from .fills import Outlines

SQRT3 = math.sqrt(3.0)

# Corner i is at 30 + 60 * i degrees, in units of (sqrt(3) / 2, 1 / 2).
CORNERS = np.array([(1, 1), (0, 2), (-1, 1), (-1, -1), (0, -2), (1, -1)])

# Neighbor i is across the edge from corner i to corner i + 1.
NEIGHBORS = np.array([(0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1), (1, 0)])


def cell_count(size):
    return 3 * size * (size - 1) + 1


def distance(q, r):
    """How many steps the cell is away from the center."""
    return np.maximum(np.maximum(np.abs(q), np.abs(r)), np.abs(q + r))


@functools.lru_cache(maxsize=4)
def coordinates(size):
    """The (q, r) of every cell, in the order of their numbers."""
    rings = [np.zeros((1, 2), np.int64)]
    for k in range(1, size):
        j = np.arange(k)
        full = np.full(k, k)
        rings += [
            np.stack([j, -full], 1),
            np.stack([full, j - k], 1),
            np.stack([k - j, j], 1),
            np.stack([-j, full], 1),
            np.stack([-full, k - j], 1),
            np.stack([j - k, -j], 1),
        ]
    return _frozen(np.concatenate(rings))


def cell_numbers(q, r):
    """The opposite of coordinates(), for any cells, even outside of the grid."""
    q, r = np.asarray(q, np.int64), np.asarray(r, np.int64)
    k = distance(q, r)
    # One case per side of the ring, each without its last cell, which belongs to the next side.
    offset = np.select(
        [
            (r == -k) & (q < k),
            (q == k) & (r < 0),
            (q + r == k) & (q > 0),
            (r == k) & (q > -k),
            (q == -k) & (r > 0),
        ],
        [q, k + r + k, 2 * k + r, 3 * k - q, 4 * k + k - r],
        5 * k - r,
    )
    return np.where(k == 0, 0, 3 * k * (k - 1) + 1 + offset)


def numbers_inside(cells, size):
    """The numbers of the given (q, r), without the ones outside of the grid."""
    cells = np.asarray(cells, np.int64).reshape(-1, 2)
    inside = cells[distance(cells[:, 0], cells[:, 1]) < size]
    return np.unique(cell_numbers(inside[:, 0], inside[:, 1]))


def cell_at(x, y):
    """The (q, r) of the cell that contains a point."""
    r = 2 / 3 * y
    q = x / SQRT3 - r / 2
    return _rounded(np.array([[q, r]]))[0]


def line(start, end):
    """All cells on the straight line between two cells, including both."""
    start, end = np.asarray(start, np.float64), np.asarray(end, np.float64)
    steps = int(distance(*(end - start)))
    t = np.linspace(0, 1, steps + 1)[:, None]
    # The tiny shift decides which cell to take when the line runs exactly between two.
    return _rounded(start + (end - start) * t + (1e-6, 2e-6))


def brush(centers, brush_size):
    """All cells that are less than brush_size steps away from one of the centers."""
    centers = np.asarray(centers, np.int64).reshape(-1, 2)
    return (centers[:, None] + coordinates(brush_size)[None]).reshape(-1, 2)


@functools.lru_cache(maxsize=4)
def neighbor_numbers(size):
    """The numbers of each cell's six neighbors, or -1 where the grid ends."""
    cells = coordinates(size)[:, None] + NEIGHBORS[None]
    q, r = cells[..., 0], cells[..., 1]
    return _frozen(np.where(distance(q, r) < size, cell_numbers(q, r), -1))


def connected(colors, start, size):
    """The numbers of all cells that connect to a cell through cells of the same color."""
    neighbors = neighbor_numbers(size)
    left = colors[: cell_count(size)] == colors[start]
    left[start] = False
    found = [np.array([start])]
    while len(found[-1]):
        near = neighbors[found[-1]].ravel()
        near = near[near >= 0]
        near = np.unique(near[left[near]])
        left[near] = False
        found.append(near)
    return np.sort(np.concatenate(found))


def outline(numbers, size):
    """The edges around a group of cells, as pairs of points: (edges, 2, 2).

    They all go the same way around, so exactly one edge ends and exactly one starts at each of their points.
    """
    inside = np.zeros(cell_count(size) + 1, bool)
    inside[numbers] = True
    inside[-1] = False  # This is where the -1 of neighbor_numbers() ends up.
    cell, edge = np.nonzero(~inside[neighbor_numbers(size)[numbers]])
    return _edge_points(numbers[cell], edge, size)


def all_edges(size):
    """Every edge of the grid once, as pairs of points: (edges, 2, 2)."""
    # Of two neighbors, the one with the higher number has the edge. The end of the grid counts as -1.
    cell, edge = np.nonzero(neighbor_numbers(size) < np.arange(cell_count(size))[:, None])
    return _edge_points(cell, edge, size)


def color_outlines(colors, size, scale):
    """The outlines of all areas of the same color, without the edges between their cells. -1 is an empty cell."""
    colors = colors[: cell_count(size)]
    used = np.unique(colors[colors >= 0])
    edges = [outline(np.nonzero(colors == color)[0], size) * scale for color in used]
    fills = np.repeat(np.arange(len(used)), [len(part) for part in edges])
    return Outlines(np.concatenate([np.zeros((0, 2, 2)), *edges]), fills, used)


def next_edges(outline):
    """For each edge of an outline, the place of the edge that starts where it ends."""
    starts, ends = np.lexsort(outline[:, 0].T), np.lexsort(outline[:, 1].T)
    following = np.empty(len(outline), np.int64)
    following[ends] = starts
    return following


@functools.lru_cache(maxsize=4)
def middle_points(size):
    """The middle of every cell: (cells, 2)."""
    q, r = coordinates(size).T
    return _frozen(np.stack([2 * q + r, 3 * r], 1) * (SQRT3 / 2, 0.5))


@functools.lru_cache(maxsize=4)
def corner_points(size):
    """The six corners of every cell: (cells, 6, 2). The corners that neighbors share are exactly equal."""
    q, r = coordinates(size).T
    # Whole numbers, so that the order of the calculation doesn't matter.
    middles = np.stack([2 * q + r, 3 * r], 1)
    return _frozen((middles[:, None] + CORNERS[None]) * (SQRT3 / 2, 0.5))

@functools.lru_cache(maxsize=4)
def mesh_arrays(size):
    """The vertices (n, 3) and triangles (m, 3) of the grid.

    Vertex i is the middle of cell i, and triangles 6 * i to 6 * i + 5 belong to cell i. Each triangle starts
    with the middle. Neighboring cells share their corners.
    """
    q, r = coordinates(size).T
    count = len(q)
    middles = np.stack([2 * q + r, 3 * r], 1)
    corners = (middles[:, None] + CORNERS[None]).reshape(-1, 2)
    # Whole numbers, so that the shared corners are exactly equal.
    keys = (corners[:, 0] + 4 * size) * (16 * size) + corners[:, 1] + 4 * size
    _, first, corner_of = np.unique(keys, return_index=True, return_inverse=True)
    corner_of = corner_of.reshape(count, 6) + count

    points = np.concatenate([middles, corners[first]]) * (SQRT3 / 2, 0.5)
    vertices = np.zeros((len(points), 3), np.float32)
    vertices[:, :2] = points
    middle = np.repeat(np.arange(count)[:, None], 6, 1)
    triangles = np.stack([middle, corner_of, np.roll(corner_of, -1, 1)], 2).reshape(-1, 3).astype(np.int32)
    return _frozen(vertices), _frozen(triangles)


def _edge_points(numbers, edges, size):
    """The two ends of an edge of each given cell. Edge i is from corner i to corner i + 1."""
    q, r = coordinates(size)[numbers].T
    center = np.stack([2 * q + r, 3 * r], 1)
    points = np.stack([center + CORNERS[edges], center + CORNERS[(edges + 1) % 6]], 1)
    return points * (SQRT3 / 2, 0.5)


def _rounded(cells):
    """Round to the nearest cell, which isn't the same as rounding q and r on their own."""
    q, r = cells[:, 0], cells[:, 1]
    s = -q - r
    rq, rr, rs = np.rint(q), np.rint(r), np.rint(s)
    dq, dr, ds = np.abs(rq - q), np.abs(rr - r), np.abs(rs - s)
    fix_q = (dq > dr) & (dq > ds)
    fix_r = ~fix_q & (dr > ds)
    return np.stack([np.where(fix_q, -rr - rs, rq), np.where(fix_r, -rq - rs, rr)], 1).astype(np.int64)


def _frozen(array):
    """The cached arrays are shared, so nobody may write to them."""
    array.flags.writeable = False
    return array
