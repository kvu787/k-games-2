"""The math of track barriers. Nothing in here knows about scenes, layers or objects.

A barrier lies along one side of a closed NURBS curve C(t) = (x(t), y(t)). Its other edge is the exact offset of C:

    O(t) = C(t) + width * (y'(t), -x'(t)) / |C'(t)|

Because of the square root in |C'(t)|, that isn't a NURBS curve itself. So this picks points that are exactly on both
edges, and only as many as it takes for the straight lines in between to stay within the precision.
"""

import dataclasses

import numpy as np

from .fills import Fills

# How many steps the search for good points starts with in each span of the curve.
STEPS = 12
# Keeps a typo from freezing Blender. Both are for one curve.
MAX_PIECES = 10000
MAX_POINTS_PER_STEP = 100
# With more points, the lines get closer to the edges. This is what remains to do after the first guess.
MAX_ROUNDS = 8
# A piece that turns by more than this could overlap itself. It's a bit less than half a turn.
MAX_TURN = 3.0

_GAUSS_PLACES, _GAUSS_WEIGHTS = np.polynomial.legendre.leggauss(5)


@dataclasses.dataclass
class Barrier:
    """A band along a closed curve, cut into pieces. The last point of both edges is the first one again."""

    # Points on the curve, and the ones across from them: (points, 2).
    edge: np.ndarray
    outside: np.ndarray
    # The numbers of the points where the pieces start, and the last point.
    cuts: np.ndarray

    def fills(self, colors):
        """The pieces as Fills, which take turns with the colors.

        In bends that are tighter than the width, the outside folds over itself. There, a piece is everything that a
        line across the barrier sweeps over on its way through the bend, and later pieces cover earlier ones.
        """
        count = len(self.edge) - 1
        is_split = np.repeat(~self._are_simple(), np.diff(self.cuts))
        # One area for each piece, or for each step in the ones that could overlap themselves.
        is_split[self.cuts[:-1]] = True
        starts = np.nonzero(is_split)[0]
        ends = np.append(starts[1:], count)
        numbers = np.searchsorted(self.cuts, starts, "right") - 1

        # Every area goes along the edge, and comes back on the outside.
        sizes = np.repeat(ends - starts + 1, 2)
        firsts = np.stack([starts, count + 1 + ends], 1).ravel()
        steps = np.tile([1, -1], len(starts))
        progress = np.arange(sizes.sum()) - np.repeat(np.cumsum(sizes) - sizes, sizes)
        points = np.concatenate([self.edge, self.outside])[np.repeat(firsts, sizes) + np.repeat(steps, sizes) * progress]
        sizes = sizes[::2] * 2

        # Where both ends of a step cross, it's two triangles that touch each other there.
        is_crossed, middles = self._crossed_steps(starts)
        is_crossed &= ends - starts == 1
        places = (np.cumsum(sizes) - sizes)[is_crossed] + 2
        points = np.insert(points, np.repeat(places, 2), np.repeat(middles[is_crossed], 2, 0), axis=0)
        loops = 1 + is_crossed
        return Fills(
            points,
            np.repeat(np.where(is_crossed, 3, sizes), loops).astype(np.int32),
            np.repeat(np.arange(len(starts), dtype=np.int32), loops),
            np.asarray(colors, np.int32)[numbers % 2],
        )

    def _are_simple(self):
        """For each piece, whether its outline surely doesn't cross itself."""
        along, across = np.diff(self.edge, axis=0), np.diff(self.outside, axis=0)
        starts = self.cuts[:-1]
        goes_back = np.logical_or.reduceat((along * across).sum(1) <= 0, starts)
        angles = np.unwrap(np.arctan2(along[:, 1], along[:, 0]))
        turns = np.maximum.reduceat(angles, starts) - np.minimum.reduceat(angles, starts)
        return ~goes_back & (turns < MAX_TURN)

    def _crossed_steps(self, starts):
        """Whether the lines across the barrier at both ends of these steps cross, and where."""
        a, c = self.edge[starts], self.edge[starts + 1]
        first, second, between = self.outside[starts] - a, self.outside[starts + 1] - c, c - a
        size = _cross(first, second)
        with np.errstate(divide="ignore", invalid="ignore"):
            on_first, on_second = _cross(between, second) / size, _cross(between, first) / size
        is_crossed = (size != 0) & (on_first > 0) & (on_first < 1) & (on_second > 0) & (on_second < 1)
        return is_crossed, a + np.where(is_crossed, on_first, 0)[:, None] * first


def make(curve, width, length, precision):
    """The barrier along a Nurbs. It's on the right side when going along the curve, or on the left if width is negative.

    It has an even number of pieces that are all equally long, measured on the curve. That's the closest possible to
    the wanted length. No line is further away from the exact edges than the precision.
    """
    cuts = _find_cuts(curve, length)
    u = _first_guess(curve, width, precision, cuts)
    found = [u]
    starts, ends = u[:-1], u[1:]
    for _ in range(MAX_ROUNDS):
        middles = (starts + ends) / 2
        is_bad = _errors(curve, width, starts, ends) > precision
        if not is_bad.any():
            break
        # Only the new, shorter lines can still be bad.
        found.append(middles[is_bad])
        starts = np.concatenate([starts[is_bad], middles[is_bad]])
        ends = np.concatenate([middles[is_bad], ends[is_bad]])
    u = np.sort(np.concatenate(found))
    edge, outside, _speed, _bend = _edges(curve, width, u)
    edge[-1], outside[-1] = edge[0], outside[0]
    return Barrier(edge, outside, np.searchsorted(u, cuts))


def _edges(curve, width, u):
    """The points on both edges, the speed of the curve and its curvature, which is positive in left turns."""
    points, velocity, acceleration = curve.motion(u)
    speed = np.hypot(*velocity.T)
    is_still = speed <= 1e-9 * speed.max()
    if is_still.any():
        # There's no direction where control points are on top of each other, so this takes the one right after it.
        start = np.where(u[is_still] >= curve.end, curve.starts[0], u[is_still])
        velocity[is_still] = curve.motion(start + 1e-4 * curve.lengths.min())[1]
        speed[is_still] = np.maximum(np.hypot(*velocity[is_still].T), 1e-300)
    right = np.stack([velocity[:, 1], -velocity[:, 0]], 1) / speed[:, None]
    return points, points + width * right, speed, _cross(velocity, acceleration) / speed**3


def _find_cuts(curve, length):
    """The u where the pieces start, and the end."""
    grid = np.append(curve.samples(STEPS), curve.end)
    so_far = np.append(0, np.cumsum(_lengths(curve, grid[:-1], grid[1:])))
    total = so_far[-1]
    fewer = max(1, int(min(total / length, MAX_PIECES) / 2))
    count = 2 * min((fewer, fewer + 1), key=lambda pairs: abs(total / (2 * pairs) - length))
    wanted = total * np.arange(1, count) / count
    step = np.clip(np.searchsorted(so_far, wanted, "right") - 1, 0, len(grid) - 2)
    cuts = np.interp(wanted, so_far, grid)
    # Newton's method. The speed is how quickly the length changes.
    for _ in range(4):
        missing = wanted - so_far[step] - _lengths(curve, grid[step], cuts)
        speed = np.hypot(*curve.motion(cuts)[1].T)
        cuts = np.clip(cuts + missing / np.maximum(speed, 1e-9 * total), grid[step], grid[step + 1])
    return np.concatenate([grid[:1], cuts, grid[-1:]])


def _lengths(curve, starts, ends):
    """How long the curve is from each start to its end, which must be in the same span."""
    halves = (ends - starts) / 2
    u = starts[:, None] + halves[:, None] * (_GAUSS_PLACES + 1)
    speed = np.hypot(*curve.motion(u.ravel())[1].T).reshape(u.shape)
    return speed @ _GAUSS_WEIGHTS * halves


def _first_guess(curve, width, precision, cuts):
    """All cuts, and more u in between, which are closer together where the edges bend."""
    grid = np.append(curve.samples(STEPS), curve.end)
    _edge, _outside, speed, bend = _edges(curve, width, grid)
    # In a bend, a line is off by curvature * length² / 8. This solves that for the length, for the edge that needs
    # more points. The 0.8 leaves some room, because the curvature changes along the way.
    density = speed * np.sqrt(np.abs(bend) * np.maximum(1, np.abs(1 + width * bend)) / (8 * 0.8 * precision))
    needed = (density[1:] + density[:-1]) / 2 * np.diff(grid)
    # Never 0, so that the progress always has only one u.
    progress = np.append(0, np.cumsum(np.clip(needed, 1e-6, MAX_POINTS_PER_STEP)))
    at_cuts = np.interp(cuts, grid, progress)
    counts = np.maximum(1, np.ceil(np.diff(at_cuts))).astype(int)
    firsts = np.cumsum(counts) - counts
    steps = np.arange(counts.sum()) - np.repeat(firsts, counts)
    u = np.interp(np.repeat(at_cuts[:-1], counts) + steps * np.repeat(np.diff(at_cuts) / counts, counts), progress, grid)
    u[firsts] = cuts[:-1]
    return np.append(u, cuts[-1])


def _errors(curve, width, starts, ends):
    """How far the lines between these places are away from the exact edges."""
    u = starts[:, None] + (ends - starts)[:, None] * (0, 0.25, 0.5, 0.75, 1)
    result = np.zeros(len(starts))
    for points in _edges(curve, width, u.ravel())[:2]:
        points = points.reshape(-1, 5, 2)
        offsets, ways = points[:, 1:4] - points[:, :1], points[:, 4:] - points[:, :1]
        along = (offsets * ways).sum(-1) / np.maximum((ways * ways).sum(-1), 1e-300)
        away = np.linalg.norm(offsets - np.clip(along, 0, 1)[..., None] * ways, axis=-1)
        result = np.maximum(result, away.max(1))
    return result


def _cross(a, b):
    return a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]
