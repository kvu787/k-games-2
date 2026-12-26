"""Tests the math of barriers."""

import math
import os
import sys
import time
import unittest

import numpy as np
from bl_ext.user_default.k_games import barriers, fills, nurbs

sys.path.append(os.path.dirname(__file__))
from curves import distances, wavy  # noqa: E402

RED, WHITE = 0, 1


def make_curve(points, order=4, mode="UNIFORM", weights=None):
    return nurbs.Nurbs(points, np.ones(len(points)) if weights is None else weights, order, mode)


def dense(curve, count=20000):
    """A lot of points on the curve, and the direction there. It doesn't use the derivatives of the add-on."""
    u = curve.starts[0] + (curve.end - curve.starts[0]) * (np.arange(count) + 0.5) / count
    step = (curve.end - curve.starts[0]) * 1e-6
    ways = curve.points(u + step) - curve.points(u - step)
    return u, curve.points(u), ways / np.linalg.norm(ways, axis=1)[:, None]


def covered(areas, points):
    """For each point, the numbers of all areas that cover it."""
    loops = np.split(areas.points, np.cumsum(areas.sizes)[:-1])
    result = [set() for _ in points]
    for number, loop in zip(areas.fills, loops):
        for place in np.nonzero(fills.contains([loop], points))[0]:
            result[place] ^= {int(number)}
    return result


class BarrierTest(unittest.TestCase):
    def curves(self):
        yield "smooth", make_curve(wavy(12, 50, 0.2, 1))
        for order in (3, 4, 5, 6):
            yield f"order {order}", make_curve(wavy(14, 30, 0.3, order), order)
        yield "weights", make_curve(wavy(12, 40, 0.2, 7), 4, weights=np.random.default_rng(3).uniform(0.4, 3, 12))
        yield "clockwise", make_curve(wavy(12, 50, 0.2, 1)[::-1])

    def test_derivatives(self):
        for name, curve in self.curves():
            with self.subTest(name):
                u, points, ways = dense(curve, 500)
                actual, velocity, acceleration = curve.motion(u)
                np.testing.assert_allclose(actual, points, atol=1e-12)
                np.testing.assert_allclose(velocity / np.linalg.norm(velocity, axis=1)[:, None], ways, atol=1e-6)
                step = 1e-5
                faster = (curve.motion(u + step)[1] - curve.motion(u - step)[1]) / (2 * step)
                np.testing.assert_allclose(acceleration, faster, atol=1e-3 * np.abs(faster).max())

    def test_edges_are_as_precise_as_wanted(self):
        for name, curve in self.curves():
            for width in (1.5, -1.5, 6):
                for precision in (0.1, 0.001):
                    with self.subTest(name, width=width, precision=precision):
                        barrier = barriers.make(curve, width, 10, precision)
                        _u, points, ways = dense(curve, 3000)
                        exact = points + width * np.stack([ways[:, 1], -ways[:, 0]], 1)
                        self.assertLess(distances(points, barrier.edge).max(), precision * 1.02)
                        self.assertLess(distances(exact, barrier.outside).max(), precision * 1.02)
                        # Not many more points than it takes. A line across a bend is off by curvature * length² / 8.
                        steps = np.linalg.norm(points - np.roll(points, 1, 0), axis=1)
                        before = np.roll(ways, 1, 0)
                        bend = np.arcsin(before[:, 0] * ways[:, 1] - before[:, 1] * ways[:, 0]) / steps
                        needed = steps * np.sqrt(np.abs(bend) * np.maximum(1, np.abs(1 + width * bend)) / 8 / precision)
                        self.assertLess(len(barrier.edge), 1.3 * needed.sum() + 2 * len(barrier.cuts) + 10)

    def test_pieces_are_equally_long(self):
        for name, curve in self.curves():
            for wanted in (3, 15, 1000):
                with self.subTest(name, wanted=wanted):
                    barrier = barriers.make(curve, 1.5, wanted, 0.0001)
                    count = len(barrier.cuts) - 1
                    self.assertEqual(count % 2, 0)
                    steps = np.append(0, np.cumsum(np.linalg.norm(np.diff(barrier.edge, axis=0), axis=1)))
                    lengths = np.diff(steps[barrier.cuts])
                    np.testing.assert_allclose(lengths, steps[-1] / count, rtol=2e-4)
                    for other in (count - 2, count + 2):
                        if other:
                            self.assertLessEqual(abs(steps[-1] / count - wanted), abs(steps[-1] / other - wanted) + 1e-3)

    def test_area(self):
        """Without tight bends, the area of a band around a curve is length * width, and one circle for the full turn."""
        curve = make_curve(wavy(12, 50, 0.1, 1))
        _u, points, _ways = dense(curve)
        length = np.linalg.norm(points - np.roll(points, 1, 0), axis=1).sum()
        for width in (2, -2):
            areas = barriers.make(curve, width, 15, 0.0001).fills((RED, WHITE))
            loops = np.split(areas.points, np.cumsum(areas.sizes)[:-1])
            self.assertEqual(areas.colors.tolist(), [RED, WHITE] * (len(loops) // 2))
            total = sum(abs(fills.area(loop)) for loop in loops)
            self.assertAlmostEqual(total, length * abs(width) + math.copysign(math.pi * width**2, width), delta=0.05)

    def test_tight_bends(self):
        """There, the barrier is every place outside of the road that's closer to it than the width."""
        shape = [(0, 0), (20, -4), (40, 0), (42, 14), (24, 16), (21.5, 6), (20, 3), (18.5, 6), (16, 16), (-2, 14)]
        curve = make_curve(np.array(shape, float))
        width = 3
        _u, points, _ways = dense(curve)
        places = np.random.default_rng(5).uniform((-8, -10), (50, 24), (4000, 2))
        away = distances(places, np.concatenate([points, points[:1]])[::5])
        is_road = fills.contains([points[::5]], places)
        areas = barriers.make(curve, width, 5, 0.001).fills((RED, WHITE))
        is_covered = np.array([bool(numbers) for numbers in covered(areas, places)])
        is_clear = (np.abs(away - width) > 0.005) & (away > 0.005) & ~is_road
        self.assertGreater((is_clear & is_covered).sum(), 300)
        np.testing.assert_array_equal(is_covered[is_clear], away[is_clear] < width)
        # Some steps are two triangles.
        self.assertGreater(len(areas.sizes), len(areas.colors))

    def test_a_piece_around_a_loop(self):
        """A long piece can come back to where it started, and still covers everything."""
        shape = [(0, 0), (2, -2), (20, -20), (30, 0), (20, 20), (2, 2), (0, 0), (-40, 5), (-60, 0), (-40, -5)]
        curve = make_curve(np.array(shape, float))
        _u, points, _ways = dense(curve)
        for width in (1.5, -1.5, 4):
            areas = barriers.make(curve, width, 1000, 0.001).fills((RED, WHITE))
            self.assertEqual(set(areas.colors.tolist()), {RED, WHITE})
            u, points, ways = dense(curve, 400)
            middle = points + 0.5 * width * np.stack([ways[:, 1], -ways[:, 0]], 1)
            self.assertTrue(all(covered(areas, middle)))

    def test_extremes(self):
        """These have no good answer, but they must end quickly and give normal numbers."""
        same = np.concatenate([wavy(6, 10), np.repeat([[30.0, 0]], 4, 0)])
        cases = {
            "points on top of each other": (make_curve(same), 1.5, 15, 0.001),
            "corners": (make_curve(wavy(12, 10, 0.3, 2), mode="BEZIER"), 1.5, 15, 0.001),
            "endpoint": (make_curve(wavy(12, 10, 0.3, 2), mode="ENDPOINT"), 1.5, 15, 0.001),
            "tiny pieces": (make_curve(wavy(12, 1000)), 1.5, 0.001, 0.001),
            "huge pieces": (make_curve(wavy(12, 1000)), 1.5, 10000, 0.001),
            "wide": (make_curve(wavy(12, 10, 0.2)), -10000, 15, 0.001),
            "precise": (make_curve(wavy(12, 10000, 0.2)), 1.5, 15, 0.0001),
            "far away": (make_curve(wavy(12, 50, 0.2) + 100000), 1.5, 15, 0.001),
        }
        for name, (curve, width, length, precision) in cases.items():
            with self.subTest(name):
                start = time.perf_counter()
                areas = barriers.make(curve, width, length, precision).fills((RED, WHITE))
                self.assertLess(time.perf_counter() - start, 3)
                self.assertTrue(np.isfinite(areas.points).all())
                self.assertEqual(areas.sizes.sum(), len(areas.points))
                self.assertLessEqual(len(areas.colors), 200000)

    def test_corners(self):
        self.assertLess(make_curve(wavy(12, 10, 0.3)).turns().max(), 0.1)
        self.assertGreater(make_curve(wavy(12, 10, 0.3), mode="BEZIER").turns().max(), 5)
        same = np.concatenate([wavy(6, 10), np.repeat([[30.0, 0]], 3, 0)])
        self.assertGreater(make_curve(same).turns().max(), 5)

    def test_crossings(self):
        circle = make_curve(wavy(8, 10)).points(np.linspace(1, 8, 300))
        eight = np.stack([np.sin(np.linspace(0, 2 * np.pi, 200, False)) * 5, np.sin(np.linspace(0, 4 * np.pi, 200, False))], 1)
        cases = (
            ([circle], set()),
            ([circle, circle * 0.5, circle + 30], set()),
            ([circle, circle + (5, 0)], {(0, 1)}),
            # These touch exactly in the middle.
            ([eight + 100, circle], {(0, 0)}),
            ([circle, circle * 0.5, circle * 0.3 + (5, 0)], {(1, 2)}),
            ([np.array([(0, 0), (4, 0), (4, 4), (0, 4)], float)], set()),
            ([np.array([(0, 0), (4, 4), (4, 0), (0, 4)], float)], {(0, 0)}),
            ([], set()),
        )
        for number, (loops, expected) in enumerate(cases):
            self.assertEqual(fills.crossings(loops), expected, number)
        # Compared with trying all pairs of edges.
        rng = np.random.default_rng(2)
        for _ in range(20):
            loops = [wavy(40, 10, 0.1, rng.integers(1000)) + rng.uniform(-12, 12, 2) for _ in range(4)]
            expected = set()
            for i, one in enumerate(loops):
                for j, other in enumerate(loops[i + 1 :], i + 1):
                    a, b = one[:, None], np.roll(one, -1, 0)[:, None]
                    c, d = other[None], np.roll(other, -1, 0)[None]

                    def side(p, q, r):
                        return np.sign((q - p)[..., 0] * (r - p)[..., 1] - (q - p)[..., 1] * (r - p)[..., 0])

                    if ((side(a, b, c) != side(a, b, d)) & (side(c, d, a) != side(c, d, b))).any():
                        expected.add((i, j))
            self.assertEqual(fills.crossings(loops), expected)


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(BarrierTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
