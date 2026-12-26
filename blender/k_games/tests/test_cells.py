"""Tests the math of the grid."""

import sys
import unittest

import numpy as np
from bl_ext.user_default.k_games import cells

SIZES = (1, 2, 3, 7, 40)


def middles(size):
    q, r = cells.coordinates(size).T
    return np.stack([cells.SQRT3 * (q + r / 2), 1.5 * r], 1)


class CellsTest(unittest.TestCase):
    def test_sizes(self):
        self.assertEqual([cells.cell_count(size) for size in (1, 2, 3, 10)], [1, 7, 19, 271])

    def test_numbers_and_coordinates_are_opposites(self):
        for size in SIZES:
            coordinates = cells.coordinates(size)
            self.assertEqual(len(coordinates), cells.cell_count(size))
            self.assertEqual(cells.distance(*coordinates.T).max(), size - 1)
            np.testing.assert_array_equal(cells.cell_numbers(*coordinates.T), np.arange(len(coordinates)))

    def test_a_number_does_not_depend_on_the_size(self):
        np.testing.assert_array_equal(cells.coordinates(40)[: cells.cell_count(7)], cells.coordinates(7))

    def test_cell_at_finds_the_nearest_middle(self):
        size = 15
        points = np.random.default_rng(1).uniform(-14, 14, (1000, 2))
        found = [cells.cell_numbers(*cells.cell_at(x, y)) for x, y in points]
        nearest = np.argmin(((points[:, None] - middles(size)[None]) ** 2).sum(2), 1)
        np.testing.assert_array_equal(found, nearest)

    def test_line_has_no_gaps(self):
        for start, end in (((0, 0), (0, 0)), ((-5, 2), (7, -3)), ((0, 0), (4, 4)), ((9, -9), (-9, 9))):
            line = cells.line(start, end)
            np.testing.assert_array_equal(line[[0, -1]], [start, end])
            np.testing.assert_array_equal(cells.distance(*np.diff(line, axis=0).T), 1)

    def test_brush_counts_like_the_grid(self):
        for brush_size, count in ((1, 1), (2, 7), (3, 19)):
            self.assertEqual(len(cells.numbers_inside(cells.brush((2, -1), brush_size), 10)), count)
        # At a corner of the grid, most of the brush is outside.
        self.assertEqual(len(cells.numbers_inside(cells.brush((9, 0), 2), 10)), 4)
        self.assertEqual(len(cells.numbers_inside(cells.brush((50, 0), 2), 10)), 0)

    def test_connected_stops_at_other_colors_and_at_the_end_of_the_grid(self):
        size = 9
        count = cells.cell_count(size)
        colors = np.random.default_rng(2).integers(0, 2, count + 100)
        points = middles(size)
        for start in (0, 5, count - 1):
            expected, todo = {start}, [start]
            while todo:
                near = np.nonzero(np.linalg.norm(points - points[todo.pop()], axis=1) < 1.8)[0]
                new = {int(i) for i in near if colors[i] == colors[start]} - expected
                expected |= new
                todo += new
            self.assertEqual(cells.connected(colors, start, size).tolist(), sorted(expected))

    def test_outline_goes_around_the_whole_group(self):
        for numbers, edges in (([0], 6), (range(7), 18), (range(1, 7), 24), ([18], 6)):
            outline = cells.outline(np.array(numbers), 3)
            self.assertEqual(outline.shape, (edges, 2, 2))
            np.testing.assert_allclose(np.linalg.norm(outline[:, 0] - outline[:, 1], axis=1), 1)
            _points, times = np.unique(outline.reshape(-1, 2).round(6), axis=0, return_counts=True)
            self.assertEqual(set(times), {2})
            following = cells.next_edges(outline)
            np.testing.assert_array_equal(outline[following, 0], outline[:, 1])
            self.assertEqual(sorted(following), list(range(edges)))

    def test_all_edges_has_every_edge_once(self):
        for size in SIZES:
            edges = cells.all_edges(size)
            np.testing.assert_allclose(np.linalg.norm(edges[:, 0] - edges[:, 1], axis=1), 1)
            found = np.unique(edges.mean(1).round(3), axis=0)
            self.assertEqual(len(found), len(edges))
            outlines = [cells.outline(np.array([number]), size) for number in range(cells.cell_count(size))]
            np.testing.assert_array_equal(found, np.unique(np.concatenate(outlines).mean(1).round(3), axis=0))

    def test_middles_and_corners(self):
        for size in SIZES:
            corners = cells.corner_points(size)
            np.testing.assert_allclose(cells.middle_points(size), middles(size), atol=1e-9)
            np.testing.assert_allclose(corners.mean(1), middles(size), atol=1e-9)
            # From the center to a corner is as far as from corner to corner. They go counterclockwise.
            along = np.roll(corners, -1, 1) - corners
            np.testing.assert_allclose(np.linalg.norm(along, axis=2), 1)
            following = np.roll(along, -1, 1)
            self.assertTrue((along[..., 0] * following[..., 1] > along[..., 1] * following[..., 0]).all())
            # Neighbors share their corners exactly.
            self.assertEqual(len(np.unique(corners.reshape(-1, 2), axis=0)), 6 * size**2)

    def test_color_outlines(self):
        size = 7
        colors = np.random.default_rng(3).integers(-1, 3, cells.cell_count(size) + 20)
        for scale in (1, 0.25):
            outlines = cells.color_outlines(colors, size, scale)
            self.assertEqual(outlines.colors.tolist(), [0, 1, 2])
            for fill, color in enumerate(outlines.colors):
                loops = outlines.edges[outlines.fills == fill]
                np.testing.assert_allclose(np.linalg.norm(loops[:, 1] - loops[:, 0], axis=1), scale)
                area = (loops[:, 0, 0] * loops[:, 1, 1] - loops[:, 1, 0] * loops[:, 0, 1]).sum() / 2
                count = (colors[: cells.cell_count(size)] == color).sum()
                self.assertAlmostEqual(area, count * 1.5 * cells.SQRT3 * scale**2)
        self.assertEqual(len(cells.color_outlines(np.full(7, -1), 2, 1).edges), 0)

    def test_mesh(self):
        for size in SIZES:
            count = cells.cell_count(size)
            vertices, triangles = cells.mesh_arrays(size)
            self.assertEqual(len(vertices), count + 6 * size**2)
            self.assertEqual(len(triangles), 6 * count)
            np.testing.assert_allclose(vertices[:count, :2], middles(size), atol=1e-4)
            np.testing.assert_array_equal(vertices[:, 2], 0)
            np.testing.assert_array_equal(triangles[:, 0], np.repeat(np.arange(count), 6))
            a, b, c = (vertices[triangles[:, i]] for i in range(3))
            # All triangles face up and have the same size.
            np.testing.assert_allclose(np.cross(b - a, c - a), np.tile((0, 0, cells.SQRT3 / 2), (6 * count, 1)), atol=1e-3)

result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(CellsTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
