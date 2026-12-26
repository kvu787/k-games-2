"""The math of filled shapes. Nothing in here knows about scenes, layers or objects.

Every layer turns into Fills, which are areas with a color, from the bottom to the top. The screen shows them as they
are, on top of each other. For a glTF file, flatten() cuts them into triangles that don't overlap.
"""

import dataclasses

import numpy as np
from mathutils.geometry import delaunay_2d_cdt

# In units of half the size of the picture. The triangulation gets its points as 32-bit floats, which are off by up to
# 0.00000006, so it has to treat points that are this close as the same.
SAME_POINT = 3e-7
# A gap that's thinner than this is only there because of rounding.
THIN = 3e-6
# How many edges crossings() puts into a group.
GROUP = 16


@dataclasses.dataclass
class Fills:
    """Areas with one color each. An area is what's inside an odd number of its loops."""

    # The points of all loops, one loop after the other: (points, 2).
    points: np.ndarray
    # For each loop, how many points it has.
    sizes: np.ndarray
    # For each loop, the number of its fill. These start at 0 and never go down.
    fills: np.ndarray
    # For each fill, its place in the palette.
    colors: np.ndarray

    @classmethod
    def make(cls, shapes):
        """From pairs of a color and a list of loops."""
        shapes = [(color, loops) for color, loops in shapes if loops]
        loops = [loop for _color, loops in shapes for loop in loops]
        return cls(
            np.concatenate([np.zeros((0, 2)), *loops]),
            np.array([len(loop) for loop in loops], np.int32),
            np.repeat(np.arange(len(shapes), dtype=np.int32), [len(loops) for _color, loops in shapes]),
            np.array([color for color, _loops in shapes], np.int32),
        )

    @classmethod
    def join(cls, parts):
        """Puts several Fills on top of each other. The last one is the topmost."""
        parts = [cls.make([]), *parts]
        first = np.cumsum([0] + [len(part.colors) for part in parts[:-1]])
        return cls(
            np.concatenate([part.points for part in parts]),
            np.concatenate([part.sizes for part in parts]).astype(np.int32),
            np.concatenate([part.fills + start for part, start in zip(parts, first)]).astype(np.int32),
            np.concatenate([part.colors for part in parts]).astype(np.int32),
        )

    def at(self, x, y):
        """The number of the topmost area that covers a place, or None."""
        outlines = self.outlines()
        (x0, y0), (x1, y1) = outlines.edges[:, 0].T, outlines.edges[:, 1].T
        crosses = (y0 > y) != (y1 > y)
        x0, y0, x1, y1 = x0[crosses], y0[crosses], x1[crosses], y1[crosses]
        is_right = x < x0 + (y - y0) / (y1 - y0) * (x1 - x0)
        counts = np.bincount(outlines.fills[crosses][is_right], minlength=len(self.colors))
        covering = np.nonzero(counts % 2)[0]
        return int(covering[-1]) if len(covering) else None

    def outlines(self):
        ends = np.cumsum(self.sizes)
        following = np.arange(1, len(self.points) + 1)
        following[ends - 1] = ends - self.sizes
        return Outlines(
            np.stack([self.points, self.points[following]], 1),
            np.repeat(self.fills, self.sizes),
            self.colors,
        )


@dataclasses.dataclass
class Outlines:
    """The same areas as Fills, but only as edges in any order, which is all that flatten() needs."""

    # Pairs of points: (edges, 2, 2).
    edges: np.ndarray
    # For each edge, the number of its fill.
    fills: np.ndarray
    # For each fill, its place in the palette.
    colors: np.ndarray

    @classmethod
    def join(cls, parts):
        parts = [cls(np.zeros((0, 2, 2)), np.zeros(0, np.int32), np.zeros(0, np.int32)), *parts]
        first = np.cumsum([0] + [len(part.colors) for part in parts[:-1]])
        return cls(
            np.concatenate([part.edges for part in parts]),
            np.concatenate([part.fills + start for part, start in zip(parts, first)]).astype(np.int64),
            np.concatenate([part.colors for part in parts]).astype(np.int64),
        )


def contains(loops, points):
    """Whether each point is inside an odd number of the loops."""
    points = np.asarray(points, np.float64).reshape(-1, 2)
    inside = np.zeros(len(points), bool)
    for loop in loops:
        start, end = np.asarray(loop, np.float64), np.roll(loop, -1, 0)
        # Rows are points, columns are edges. An edge counts if it's to the right of the point.
        crosses = (start[:, 1] > points[:, 1:]) != (end[:, 1] > points[:, 1:])
        height = np.where(end[:, 1] == start[:, 1], 1, end[:, 1] - start[:, 1])
        x = start[:, 0] + (points[:, 1:] - start[:, 1]) / height * (end[:, 0] - start[:, 0])
        inside ^= (crosses & (points[:, :1] < x)).sum(1) % 2 == 1
    return inside


def area(loop):
    """The area inside a loop. It's negative if the loop goes clockwise."""
    x, y = (loop - loop[0]).T
    return float((x * np.roll(y, -1) - np.roll(x, -1) * y).sum() / 2)


def crossings(loops):
    """Which loops cross or touch each other, as pairs of their numbers. One that crosses itself is a pair too."""
    # Without points that are on top of the previous one.
    loops = [loop[(loop != np.roll(loop, 1, 0)).any(1)] for loop in loops]
    sizes = [len(loop) for loop in loops]
    if not sum(sizes):
        return set()
    starts = np.concatenate(loops)
    ends = np.concatenate([np.roll(loop, -1, 0) for loop in loops])
    numbers = np.repeat(np.arange(len(loops)), sizes)
    following = np.concatenate([np.roll(np.arange(size), -1) + first for size, first in zip(sizes, np.cumsum([0] + sizes))])
    low, high = np.minimum(starts, ends), np.maximum(starts, ends)

    def overlaps(low, high, a, b):
        return ((low[a] <= high[b]) & (low[b] <= high[a])).all(-1)

    # Compares the boxes around groups of edges first, because that rules out almost everything.
    groups = np.arange(0, len(starts), GROUP)
    group_low, group_high = np.minimum.reduceat(low, groups), np.maximum.reduceat(high, groups)
    a, b = np.triu_indices(len(groups))
    is_near = overlaps(group_low, group_high, a, b)
    a = groups[a[is_near]][:, None, None] + np.arange(GROUP)[None, :, None]
    b = groups[b[is_near]][:, None, None] + np.arange(GROUP)[None, None, :]
    a, b = (part.ravel() for part in np.broadcast_arrays(a, b))
    is_pair = (a < b) & (b < len(starts))
    a, b = a[is_pair], b[is_pair]
    is_pair = overlaps(low, high, a, b) & (following[a] != b) & (following[b] != a)
    a, b = a[is_pair], b[is_pair]

    def side(line, points):
        way, offset = ends[line] - starts[line], points - starts[line]
        return np.sign(way[:, 0] * offset[:, 1] - way[:, 1] * offset[:, 0])

    crosses = (side(a, starts[b]) * side(a, ends[b]) <= 0) & (side(b, starts[a]) * side(b, ends[a]) <= 0)
    return set(zip(numbers[a[crosses]].tolist(), numbers[b[crosses]].tolist()))


def flatten(outlines):
    """Cuts the visible areas into triangles that don't overlap.

    Returns the vertices (n, 2), the triangles (m, 3), which go counterclockwise, and the palette color of each.
    Neighboring triangles always share their corners, also between two shapes, so there are no cracks. That's also why
    triangles stay that are so thin that rounding makes them flat.
    """
    nothing = np.zeros((0, 2)), np.zeros((0, 3), np.int32), np.zeros(0, np.int32)
    if not len(outlines.edges):
        return nothing
    corners = outlines.edges.reshape(-1, 2)
    middle = (corners.min(0) + corners.max(0)) / 2
    half = np.abs(corners - middle).max()
    if not half:
        return nothing
    scaled, first, places = np.unique(
        ((corners - middle) / half).astype(np.float32), axis=0, return_index=True, return_inverse=True
    )
    edges = places.reshape(-1, 2)
    is_edge = edges[:, 0] != edges[:, 1]
    edges, owners = edges[is_edge], outlines.fills[is_edge]
    found = delaunay_2d_cdt(scaled.tolist(), edges.tolist(), [], 0, SAME_POINT, True)
    vertices, found_edges, triangles, from_vertices, from_edges, _ = found
    if not triangles:
        return nothing
    scaled = np.array([vertex[:] for vertex in vertices], np.float64)
    triangles = np.array(triangles)
    neighbors, toggles, toggle_sets = _neighbors(triangles, len(scaled), found_edges, from_edges, owners)
    tops = _topmost(neighbors, toggles, toggle_sets)
    _close_thin_gaps(tops, scaled, triangles, neighbors)

    # The points of the shapes stay exactly where they were.
    exact = scaled * half + middle
    kept = np.array([(new, old[0]) for new, old in enumerate(from_vertices) if old]).reshape(-1, 2)
    exact[kept[:, 0]] = corners[first[kept[:, 1]]]
    is_filled = tops >= 0
    used, triangles = np.unique(triangles[is_filled], return_inverse=True)
    return exact[used], triangles.reshape(-1, 3).astype(np.int32), outlines.colors[tops[is_filled]].astype(np.int32)


def _neighbors(triangles, vertex_count, found_edges, from_edges, owners):
    """For each side of each triangle, the triangle behind it or -1, and which fills start or end there.

    Side i goes from corner i to corner i + 1. The fills are a place in the returned list of sets.
    """
    start, end = triangles.ravel(), np.roll(triangles, -1, 1).ravel()
    keys, opposite = start * vertex_count + end, end * vertex_count + start
    order = np.argsort(keys)
    place = np.minimum(np.searchsorted(keys, opposite, sorter=order), len(keys) - 1)
    is_shared = keys[order[place]] == opposite
    neighbors = np.where(is_shared, order[place] // 3, -1)

    numbers, sets = {frozenset(): 0}, [frozenset()]
    toggles = np.zeros(len(keys), np.int64)
    sides = np.minimum(start, end) * vertex_count + np.maximum(start, end)
    side_order = np.argsort(sides, kind="stable")
    marked, marks = [], []
    owners = owners.tolist()
    for (a, b), origins in zip(found_edges, from_edges):
        if not origins:
            continue
        # A fill that has the same edge twice doesn't start or end there.
        fills = frozenset()
        for origin in origins:
            fills ^= {owners[origin]}
        if fills not in numbers:
            numbers[fills] = len(sets)
            sets.append(fills)
        marked.append(min(a, b) * vertex_count + max(a, b))
        marks.append(numbers[fills])
    sorted_sides = sides[side_order]
    for edge in ("left", "right"):
        # An edge has one or two sides.
        place = np.searchsorted(sorted_sides, marked, edge) - (edge == "right")
        toggles[side_order[np.minimum(place, len(sides) - 1)]] = marks
    return neighbors.reshape(-1, 3), toggles.reshape(-1, 3), sets


def _topmost(neighbors, toggles, toggle_sets):
    """The topmost fill of each triangle, or -1. Goes from triangle to triangle, starting outside of everything."""
    numbers, states, steps = {frozenset(): 0}, [frozenset()], {}

    def step(state, toggle):
        after = states[state] ^ toggle_sets[toggle]
        if after not in numbers:
            numbers[after] = len(states)
            states.append(after)
        steps[state, toggle] = numbers[after]
        return numbers[after]

    neighbor_list, toggle_list = neighbors.tolist(), toggles.tolist()
    state_of = [-1] * len(neighbor_list)
    start, side = np.argwhere(neighbors < 0)[0]
    state_of[start] = step(0, toggle_list[start][side])
    todo = [int(start)]
    while todo:
        triangle = todo.pop()
        state = state_of[triangle]
        for other, toggle in zip(neighbor_list[triangle], toggle_list[triangle]):
            if other >= 0 and state_of[other] < 0:
                after = steps.get((state, toggle))
                state_of[other] = step(state, toggle) if after is None else after
                todo.append(other)
    tops = np.array([max(state, default=-1) for state in states])
    return tops[state_of]


def _close_thin_gaps(tops, points, triangles, neighbors):
    """Gives gaps that only exist because of rounding to the shape next to them."""
    a, b, c = (points[triangles[:, i]] for i in range(3))
    lengths = np.linalg.norm(np.stack([b - a, c - b, a - c], 1), axis=2)
    ab, ac = b - a, c - a
    area = np.abs(ab[:, 0] * ac[:, 1] - ab[:, 1] * ac[:, 0])
    is_thin = area < THIN * lengths.max(1)
    is_empty = tops < 0
    seen = np.zeros(len(tops), bool)
    for start in np.nonzero(is_empty & is_thin)[0]:
        if seen[start]:
            continue
        # The whole gap has to be thin, and it mustn't lead to the outside.
        gap, todo, is_closed = [], [int(start)], True
        seen[start] = True
        while todo:
            triangle = todo.pop()
            gap.append(triangle)
            for other in neighbors[triangle]:
                if other < 0 or (is_empty[other] and not is_thin[other]):
                    is_closed = False
                elif is_empty[other] and not seen[other]:
                    seen[other] = True
                    todo.append(int(other))
        while is_closed and gap:
            for triangle in gap:
                for side in np.argsort(-lengths[triangle]):
                    if tops[neighbors[triangle, side]] >= 0:
                        tops[triangle] = tops[neighbors[triangle, side]]
                        break
            gap = [triangle for triangle in gap if tops[triangle] < 0]
