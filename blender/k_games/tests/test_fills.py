"""Tests cutting overlapping shapes into triangles."""

import sys
import time
import unittest

import numpy as np
from bl_ext.user_default.k_games import cells
from bl_ext.user_default.k_games.fills import Fills, Outlines, contains, flatten


def circle(x, y, radius, count=48, height=None):
    angles = 2 * np.pi * np.arange(count) / count
    return np.stack([x + radius * np.cos(angles), y + (height or radius) * np.sin(angles)], 1)


def square(x, y, size):
    return np.array([(x, y), (x + size, y), (x + size, y + size), (x, y + size)], np.float64)


def random_colors(size, count=4, seed=1):
    """Colors for the cells of a grid. -1 is an empty cell."""
    return np.random.default_rng(seed).integers(-1, count, cells.cell_count(size))


def colors_at(shapes, points):
    """What should be visible at some points."""
    colors = np.full(len(points), -1)
    for color, loops in shapes:
        colors[contains(loops, points)] = color
    return colors


class FillsTest(unittest.TestCase):
    def check(self, shapes, outlines=None, count=4000, extra=()):
        """Compares the triangles with the shapes at random points, and looks for cracks."""
        outlines = Fills.make(shapes).outlines() if outlines is None else outlines
        vertices, triangles, colors = flatten(outlines)
        self.assertEqual(len(triangles), len(colors))
        corners = vertices[triangles]
        a, b, c = corners.transpose(1, 0, 2)
        areas = ((b - a)[:, 0] * (c - a)[:, 1] - (b - a)[:, 1] * (c - a)[:, 0]) / 2
        low, high = outlines.edges.min((0, 1)), outlines.edges.max((0, 1))
        # Rounding the corners can turn over a triangle that's extremely thin.
        self.assertGreater(areas.min(), -1e-6 * (high - low).max() ** 2, "All triangles have to go counterclockwise")

        margin = (high - low).max() * 0.05
        points = np.random.default_rng(1).uniform(low - margin, high + margin, (count, 2))
        hits, found = np.zeros(count, int), np.full(count, -1)
        for corner, color in zip(corners, colors):
            inside = np.ones(count, bool)
            for start, end in zip(corner, np.roll(corner, -1, 0)):
                across = (end - start)[0] * (points - start)[:, 1] - (end - start)[1] * (points - start)[:, 0]
                inside &= across > 0
            hits += inside
            found[inside] = color
        self.assertLessEqual(hits.max(), 1, "Triangles mustn't overlap")
        np.testing.assert_array_equal(found, colors_at([*shapes, *extra], points))

        # An edge that only one triangle has must be at the end of all shapes.
        sides = np.concatenate([triangles[:, [0, 1]], triangles[:, [1, 2]], triangles[:, [2, 0]]])
        _, first, times = np.unique(np.sort(sides, 1), axis=0, return_index=True, return_counts=True)
        self.assertLessEqual(times.max(), 2)
        rim = vertices[sides[first[times == 1]]]
        along = rim[:, 1] - rim[:, 0]
        lengths = np.linalg.norm(along, axis=1)
        # Behind a tiny edge at a sharp corner, there's often another part of the same shape.
        rim, along, lengths = (values[lengths > (high - low).max() * 1e-4] for values in (rim, along, lengths))
        outward = np.stack([along[:, 1], -along[:, 0]], 1) / lengths[:, None]
        behind = rim.mean(1) + outward * (high - low).max() * 2e-5
        self.assertEqual((colors_at([*shapes, *extra], behind) >= 0).sum(), 0, "There are cracks")
        return vertices, triangles, colors

    def test_nothing(self):
        for shapes in ([], [(0, [])], [(0, [np.zeros((3, 2))])], [(0, [np.array([(0, 0), (1, 1)])])]):
            vertices, triangles, colors = flatten(Fills.make(shapes).outlines())
            self.assertEqual((vertices.shape, triangles.shape, colors.shape), ((0, 2), (0, 3), (0,)))

    def test_make_and_join(self):
        first = Fills.make([(3, [square(0, 0, 4), square(1, 1, 2)]), (1, [])])
        second = Fills.make([(2, [circle(0, 0, 1, 5)])])
        joined = Fills.join([first, Fills.make([]), second])
        self.assertEqual(joined.sizes.tolist(), [4, 4, 5])
        self.assertEqual(joined.fills.tolist(), [0, 0, 1])
        self.assertEqual(joined.colors.tolist(), [3, 2])
        self.assertEqual(len(joined.points), 13)
        edges = joined.outlines()
        self.assertEqual(edges.fills.tolist(), [0] * 8 + [1] * 5)
        np.testing.assert_array_equal(edges.edges[3], [(0, 4), (0, 0)])

    def test_contains(self):
        loops = [square(0, 0, 10), square(2, 2, 5)]
        points = [(1, 1), (3, 3), (9, 9), (11, 5), (-1, 5), (5, -1)]
        self.assertEqual(contains(loops, points).tolist(), [True, False, True, False, False, False])

    def test_a_square(self):
        vertices, triangles, colors = self.check([(7, [square(1, 2, 3)])])
        self.assertEqual(len(triangles), 2)
        self.assertEqual(set(colors), {7})
        np.testing.assert_array_equal(np.unique(vertices, axis=0), [(1, 2), (1, 5), (4, 2), (4, 5)])

    def test_the_topmost_shape_wins(self):
        self.check([(0, [square(0, 0, 10)]), (1, [circle(3, 3, 5)]), (2, [square(2, 2, 3)]), (0, [circle(4, 4, 1)])])
        # Something that's completely covered is gone.
        _, _, colors = self.check([(1, [square(2, 2, 3)]), (0, [square(0, 0, 10)])])
        self.assertEqual(set(colors), {0})

    def test_holes_show_what_is_below(self):
        ring = [circle(0, 0, 9), circle(0, 0, 5)]
        self.check([(0, ring)])
        self.check([(1, [square(-3, -3, 4)]), (0, ring)])

    def test_direction_and_crossings_do_not_matter(self):
        eight = np.array([(0, 0), (4, 4), (4, 0), (0, 4)], np.float64)
        self.check([(0, [eight])])
        self.check([(0, [eight[::-1]]), (1, [circle(2, 2, 1.2)[::-1]])])
        angles = 4 * np.pi * np.arange(5) / 5
        self.check([(0, [np.stack([np.cos(angles), np.sin(angles)], 1)])])

    def test_shapes_that_share_edges(self):
        self.check([(i % 3, [square(i % 5, i // 5, 1)]) for i in range(25)])
        # Here, corners are in the middle of the edges of others.
        self.check([(0, [square(0, 0, 3)]), (1, [square(3, 0, 1)]), (2, [square(3, 1, 2)]), (1, [square(1, 3, 1.5)])])
        # The same shape twice.
        self.check([(0, [circle(0, 0, 3)]), (1, [circle(0, 0, 3)])])

    def test_shapes_that_almost_touch(self):
        """Slanted edges, whose corners are never exactly on each other because of rounding."""
        turn = np.array([(np.cos(0.4), np.sin(0.4)), (-np.sin(0.4), np.cos(0.4))])
        shapes = [(0, [square(0, 0, 9) @ turn])]
        shapes += [(1 + i % 2, [(square(9, i * 0.9, 0.9)) @ turn]) for i in range(10)]
        shapes += [(1 + i % 3, [(square(i * 0.7, 9, 0.7)) @ turn]) for i in range(12)]
        self.check(shapes)

    def test_any_place_and_size(self):
        for scale, middle in ((1e-3, 0), (1, 1e4), (1e4, 0)):
            shapes = [(0, [square(0, 0, 10)]), (1, [circle(5, 5, 4), circle(5, 5, 2)]), (2, [circle(9, 9, 3)])]
            self.check([(color, [loop * scale + middle for loop in loops]) for color, loops in shapes])

    def test_random_shapes(self):
        random = np.random.default_rng(4)
        for _ in range(20):
            shapes = [
                (int(random.integers(5)), [random.uniform(-10, 10, (random.integers(3, 9), 2)) for _ in range(random.integers(1, 3))])
                for _ in range(12)
            ]
            self.check(shapes)

    def test_cells_below_other_shapes(self):
        size = 6
        colors = random_colors(size)
        corners = cells.corner_points(size)
        hexes = [(color, [corners[i]]) for i, color in enumerate(colors) if color >= 0]
        shapes = [(4, [circle(1, 1, 6), circle(1, 1, 3.3)]), (5, [square(-4, -5, 4)])]
        outlines = Outlines.join([cells.color_outlines(colors, size, 1), Fills.make(shapes).outlines()])
        self.check(hexes, outlines, extra=shapes)

    def test_speed(self):
        """Only prints the times, because they depend on the computer."""
        for size in (40, 100, 200):
            track = [(4, [circle(0, 0, size, 2000), circle(0, 0, size / 2, 1000)])]
            for name, colors in (("random", random_colors(size)), ("one color", np.zeros(cells.cell_count(size), int))):
                start = time.perf_counter()
                outlines = Outlines.join([cells.color_outlines(colors, size, 1), Fills.make(track).outlines()])
                triangles = flatten(outlines)[1]
                seconds = time.perf_counter() - start
                print(f"\n  {len(colors)} cells, {name}: {seconds:.2f} s, {len(triangles)} triangles", end="")
        print()


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(FillsTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
