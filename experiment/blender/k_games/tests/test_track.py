"""Tests track layers without a window."""

import math
import os
import sys
import tempfile
import time
import unittest

import bpy
import numpy as np
from bl_ext.user_default.k_games import barriers, export, fills, layers, picture, track

sys.path.append(os.path.dirname(__file__))
from curves import distances, wavy  # noqa: E402

# Places in the palette after the first track adds its colors.
ROAD, RED, WHITE = 1, 4, 5


def data():
    return bpy.context.scene.k_games


def layer():
    return data().active_layer


def tool():
    return bpy.context.window_manager.k_games_tool


def update():
    """Blender does this by itself after every step of the user."""
    bpy.context.view_layer.update()


def add_curve(points, name="Curve", *, kind="NURBS", is_closed=True, order=4, mode="UNIFORM"):
    curve = bpy.data.curves.new(name, "CURVE")
    curve.dimensions = "2D"
    spline = curve.splines.new(kind)
    if kind == "BEZIER":
        spline.bezier_points.add(len(points) - 1)
        for point, place in zip(spline.bezier_points, points):
            point.co = (*place, 0)
    else:
        spline.points.add(len(points) - 1)
        for point, place in zip(spline.points, points):
            point.co = (*place, 0, 1)
    spline.use_cyclic_u = is_closed
    spline.order_u = order
    spline.use_bezier_u = mode == "BEZIER"
    object = bpy.data.objects.new(name, curve)
    layer().collection.objects.link(object)
    update()
    return object


def shapes():
    return {shape.name: shape for shape in layer().collection.objects}


def drawn(place=None):
    """What Grease Pencil draws for a layer."""
    place = data().active if place is None else place
    drawing = data().grease_pencil.layers[len(data().layers) - 1 - place].frames[0].drawing
    if not drawing.attributes.domain_size("CURVE"):
        return fills.Fills.make([])
    points = np.array([point.position for stroke in drawing.strokes for point in stroke.points])
    assert not points[:, 2].any(), "the picture isn't flat"
    numbers = np.array([stroke.fill_id for stroke in drawing.strokes]) - 1
    colors = [0] * (numbers.max() + 1)
    for stroke, number in zip(drawing.strokes, numbers):
        colors[number] = stroke.material_index
    return fills.Fills(points[:, :2], np.array([len(stroke.points) for stroke in drawing.strokes]), numbers, np.array(colors))


def color_at(x, y):
    """The palette number of what the active layer shows at a place, or None."""
    picture_now = drawn()
    number = picture_now.at(x, y) if len(picture_now.colors) else None
    return None if number is None else int(picture_now.colors[number])


class TrackTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        tool().color = 0
        bpy.ops.k_games.add_layer(type="TRACK")
        update()
        bpy.ops.ed.undo_push(message="Track")

    def assert_picture_is_right(self):
        for place, checked in enumerate(data().layers):
            if checked.type == "TRACK":
                expected, actual = track.fills(checked), drawn(place)
                np.testing.assert_array_equal(actual.points, expected.points.astype(np.float32))
                for name in ("sizes", "fills", "colors"):
                    np.testing.assert_array_equal(getattr(actual, name), getattr(expected, name), name)

    def test_new_track(self):
        self.assertEqual([tuple(color.rgb) for color in data().palette][4:], [(246, 30, 34), (246, 252, 255)])
        self.assertEqual(sorted(shapes()), ["Island", "Road"])
        self.assertEqual(track.warnings(layer()), [])
        self.assert_picture_is_right()
        for direction in np.linspace(0, 2 * math.pi, 50, False):
            x, y = math.cos(direction), math.sin(direction)
            found = [color_at(x * reach, y * reach) for reach in (0, 25.8, 28.7, 34, 39.5, 42.2)]
            self.assertEqual(found, [None, None, ROAD, ROAD, ROAD, None])
            for reach in (27, 41):
                self.assertIn(color_at(x * reach, y * reach), {RED, WHITE})
        self.assertEqual({shape.display_type for shape in shapes().values()}, {"WIRE"})
        # A second track finds its colors in the palette.
        bpy.ops.k_games.add_layer(type="TRACK")
        self.assertEqual(len(data().palette), 6)

    def test_the_road_is_the_largest_curve(self):
        shapes()["Island"].scale = (3, 3, 1)
        update()
        self.assertEqual([color_at(x, 0) for x in (0, 60, 90)], [None, ROAD, None])
        self.assertEqual(track.warnings(layer()), [])
        self.assert_picture_is_right()

    def test_barriers_keep_their_width(self):
        """Also if an object is scaled, mirrored or turned."""
        for scale in ((2, 1, 1), (-1, 1, 1), (1, -0.8, 1), (-2, -1, 1)):
            with self.subTest(scale):
                shapes()["Island"].location.x = 200
                road = shapes()["Road"]
                road.scale, road.rotation_euler.z, road.location.xy = scale, 0.6, (5, 7)
                update()
                shown = drawn()
                loops = np.split(shown.points, np.cumsum(shown.sizes)[:-1])
                edge = next(loop for loop, number in zip(loops, shown.fills) if shown.colors[number] == ROAD)
                border = np.concatenate([edge, edge[:1]])
                away = np.concatenate([distances(loop, border) for loop, n in zip(loops, shown.fills) if shown.colors[n] != ROAD])
                self.assertAlmostEqual(away.max(), 1.5, delta=0.002)
                self.assertFalse(fills.contains([edge * 0.9999 + edge.mean(0) * 0.0001], loops[0]).all())
                self.assert_picture_is_right()

    def test_settings(self):
        layer().barrier_width = 4
        self.assertIn(color_at(43.5, 0), {RED, WHITE})
        before = len(drawn().colors)
        layer().barrier_length = 5
        self.assertGreater(len(drawn().colors), 2 * before)
        points = len(drawn().points)
        layer().precision = 0.1
        self.assertLess(len(drawn().points), points / 2)
        self.assert_picture_is_right()
        self.assertEqual(track.warnings(layer()), [])
        layer().barrier_length = 0.001
        self.assertEqual(track.warnings(layer()), ["There are too many barriers to make them that short"])
        self.assertLess(len(drawn().colors), 2 * barriers.MAX_PIECES + 10)

    def test_colors(self):
        tool().color = 2
        for part, expected in (("road_color", [2, RED, WHITE]), ("barrier_color_1", [2, 2, WHITE]), ("barrier_color_2", [2] * 3)):
            self.assertEqual(bpy.ops.k_games.set_track_color(part=part), {"FINISHED"})
            self.assertEqual(bpy.ops.k_games.set_track_color(part=part), {"CANCELLED"})
            self.assertEqual([layer().road_color, layer().barrier_color_1, layer().barrier_color_2], expected)
            self.assertEqual(set(drawn().colors.tolist()), set(expected))
            self.assert_picture_is_right()
        layer().barrier_color_1 = RED
        layers.remove_color(bpy.context.scene, 2)
        self.assertEqual([layer().road_color, layer().barrier_color_1, layer().barrier_color_2], [0, 3, 0])
        self.assert_picture_is_right()
        layer().locked = True
        self.assertFalse(bpy.ops.k_games.set_track_color.poll())

    def test_curves_that_do_not_work(self):
        square = wavy(8, 5)
        cases = (
            (dict(kind="BEZIER"), "it has to be a NURBS curve"),
            (dict(kind="POLY"), "it has to be a NURBS curve"),
            (dict(is_closed=False), "the curve isn't closed"),
            (dict(order=2), "the order has to be 3 or higher"),
        )
        for options, problem in cases:
            with self.subTest(problem, **options):
                curve = add_curve(square, "Broken", **options)
                self.assertEqual(track.warnings(layer()), [f"Broken: {problem}"])
                self.assertIsNone(color_at(0, 0))
                self.assert_picture_is_right()
                bpy.data.objects.remove(curve)
                update()
        curve = add_curve(square[:2], "Broken")
        self.assertEqual(track.warnings(layer()), ["Broken: it needs at least 3 points"])
        bpy.data.objects.remove(curve)
        curve = add_curve(square * 0 + 1, "Broken")
        self.assertEqual(track.warnings(layer()), ["Broken: the curve has no inside"])
        bpy.data.objects.remove(curve)
        curve = add_curve(square, "Broken")
        curve.data.splines[0].points[2].co[3] = 0
        update()
        self.assertEqual(track.warnings(layer()), ["Broken: all weights have to be above 0"])
        bpy.data.objects.remove(curve)
        bpy.ops.mesh.primitive_cube_add()
        update()
        self.assertEqual(track.warnings(layer()), ["Cube.001: only curves can be part of a track"])
        self.assertEqual(bpy.context.object.display_type, "TEXTURED")
        self.assert_picture_is_right()

    def test_curves_in_the_wrong_place(self):
        island = add_curve(wavy(8, 3) + (34, 0), "Small")
        self.assertEqual(track.warnings(layer()), [])
        self.assertEqual([color_at(34, 0), color_at(34, 5)], [None, ROAD])
        for x, problem in ((0, "Small: it's inside of another island"), (60, "Small: it's outside of the road")):
            island.location.x = x - 34
            update()
            self.assertEqual(track.warnings(layer()), [problem])
            self.assertIsNone(color_at(x + 2.2, 0))
            self.assert_picture_is_right()
        island.location.x = 40 - 34
        update()
        self.assertEqual(track.warnings(layer()), ["Road and Small cross"])
        island.location.x = 29 - 34
        update()
        self.assertEqual(track.warnings(layer()), ["Island and Small cross"])
        bpy.data.objects.remove(island)
        crossed = wavy(8, 3) + (34, 0)
        crossed[[1, 4]] = crossed[[4, 1]]
        add_curve(crossed, "Small")
        self.assertEqual(track.warnings(layer()), ["Small: it crosses itself"])

    def test_sharp_corners(self):
        add_curve(wavy(9, 3, 0.2) + (34, 0), "Small", mode="BEZIER")
        self.assertEqual(track.warnings(layer()), ["Small: it has a sharp corner"])
        self.assert_picture_is_right()

    def test_several_curves_in_one_object(self):
        select = bpy.context.view_layer.objects
        for shape in shapes().values():
            shape.select_set(True)
            select.active = shape
        bpy.ops.object.join()
        update()
        self.assertEqual(len(shapes()), 1)
        self.assertEqual([color_at(x, 0) for x in (0, 34, 50)], [None, ROAD, None])
        self.assertEqual(track.warnings(layer()), [])
        self.assert_picture_is_right()

    def test_buttons(self):
        bpy.context.scene.cursor.location = (34, 0, 0)
        self.assertEqual(bpy.ops.k_games.add_shape(kind="PEN"), {"CANCELLED"})
        self.assertEqual(bpy.ops.k_games.add_shape(kind="RING"), {"FINISHED"})
        self.assertEqual((bpy.context.mode, bpy.context.object.name), ("EDIT_CURVE", "Island.001"))
        self.assertEqual(track.warnings(layer()), [])
        bpy.ops.curve.select_all(action="SELECT")
        bpy.ops.transform.resize(value=(12, 12, 1))
        update()
        self.assertEqual([color_at(x, 0) for x in (34, 30.5, 37.5)], [None, ROAD, ROAD])
        self.assertIn(color_at(31.3, 0), {RED, WHITE})
        self.assert_picture_is_right()
        bpy.ops.object.mode_set(mode="OBJECT")
        for shape in shapes().values():
            bpy.data.objects.remove(shape)
        update()
        self.assertEqual((track.warnings(layer()), len(drawn().colors)), (["The road needs a closed NURBS curve"], 0))
        bpy.context.scene.cursor.location = (0, 0, 0)
        bpy.ops.k_games.add_shape(kind="RING")
        self.assertEqual((bpy.context.object.name, color_at(0, 0)), ("Road", ROAD))
        bpy.ops.object.mode_set(mode="OBJECT")
        bpy.ops.k_games.add_layer(type="VECTOR")
        self.assertEqual(bpy.ops.k_games.add_shape(kind="RING"), {"CANCELLED"})

    def test_adding_a_point_like_the_hint_says(self):
        road = shapes()["Road"]
        bpy.context.view_layer.objects.active = road
        bpy.ops.object.mode_set(mode="EDIT")
        points = road.data.splines[0].points
        for number, point in enumerate(points):
            point.select = number < 2
        bpy.ops.curve.subdivide()
        update()
        self.assertEqual(len(road.data.splines[0].points), 9)
        self.assertEqual(track.warnings(layer()), [])
        self.assert_picture_is_right()

    def test_selecting(self):
        road, island = shapes()["Road"], shapes()["Island"]
        found = [track.shape_at(layer(), x, 0) for x in (0, 27, 34, 41, 60)]
        self.assertEqual(found, [island, island, road, None, None])

    def test_layers(self):
        shapes()["Island"].location.x = 3
        layer().barrier_width = 3
        update()
        before = drawn()
        bpy.ops.k_games.duplicate_layer()
        update()
        for place in (0, 1):
            np.testing.assert_array_equal(drawn(place).points, before.points)
        shapes()["Island.001"].location.x = -3
        update()
        np.testing.assert_array_equal(drawn(1).points, before.points)
        self.assertFalse(np.array_equal(drawn(0).points, before.points))
        self.assert_picture_is_right()
        bpy.ops.k_games.remove_layer()
        self.assertEqual(sorted(shapes()), ["Island", "Road"])
        self.assert_picture_is_right()

    def test_undo_and_redo(self):
        states = [drawn().points]

        def push():
            update()
            bpy.ops.ed.undo_push(message="Step")
            states.append(drawn().points)

        shapes()["Road"].location.x = 2
        push()
        layer().barrier_length = 7
        push()
        bpy.ops.k_games.add_layer(type="TRACK")
        shapes()
        push()
        bpy.ops.k_games.remove_layer()
        push()
        steps = [(bpy.ops.ed.undo, state) for state in reversed(states[:-1])]
        steps += [(bpy.ops.ed.redo, state) for state in states[1:]]
        for step, state in steps:
            step()
            np.testing.assert_array_equal(drawn().points, state)
            self.assert_picture_is_right()

    def test_save_and_copied_scenes(self):
        shapes()["Island"].location.x = 3
        update()
        before = drawn().points
        path = os.path.join(tempfile.gettempdir(), "track.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.read_homefile(use_factory_startup=True)
        bpy.ops.wm.open_mainfile(filepath=path)
        np.testing.assert_array_equal(drawn().points, before)
        first = bpy.context.scene
        bpy.ops.scene.new(type="FULL_COPY")
        picture._repair_all()
        update()
        self.assertFalse(picture.shared_with_others(first))
        next(iter(shapes().values())).location.y = 1
        update()
        self.assert_picture_is_right()
        bpy.context.window.scene = first
        update()
        np.testing.assert_array_equal(drawn().points, before)

    def test_export(self):
        bpy.ops.k_games.add_layer(type="HEX")
        layer().scale = 5
        layers.set_cells(bpy.context.scene, layer(), np.zeros(271, int))
        layers.move(bpy.context.scene, 1)
        vertices, triangles, colors = export.flat_mesh(data())
        corners = vertices[triangles]
        sides = np.roll(corners, -1, 1) - corners
        # Without overlaps or gaps, the area of the triangles is the area of the grid.
        area = np.abs(sides[:, 0, 0] * sides[:, 1, 1] - sides[:, 0, 1] * sides[:, 1, 0]).sum() / 2
        self.assertAlmostEqual(area / (271 * 1.5 * math.sqrt(3) * 25), 1, delta=1e-6)
        for x, expected in ((0, {0}), (25, {0}), (27.3, {RED, WHITE}), (34, {ROAD}), (40.7, {RED, WHITE}), (43, {0})):
            offsets = np.array((x, 0.01)) - corners
            hits = np.nonzero((sides[..., 0] * offsets[..., 1] - sides[..., 1] * offsets[..., 0] > 0).all(1))[0]
            self.assertEqual((len(hits), {int(colors[hit]) for hit in hits} <= expected), (1, True), x)
        path = os.path.join(tempfile.gettempdir(), "track.gltf")
        with self.assertNoLogs("glTFImporter_errors"):
            bpy.ops.export_scene.gltf(filepath=path, export_format="GLTF_SEPARATE")
        with open(path, encoding="utf-8") as file:
            text = file.read()
        self.assertIn('"k-games"', text)
        for name in ("Road", "Island"):
            self.assertNotIn(f'"{name}"', text)

    def test_speed(self):
        """Only prints the times, because they depend on the computer. They don't include drawing."""
        for shape in shapes().values():
            bpy.data.objects.remove(shape)
        road = add_curve(wavy(60, 200, 0.1, 1), "Road")
        for number in range(6):
            turn = number * math.pi / 3
            add_curve(wavy(12, 25, 0.1, number) + (100 * math.cos(turn), 100 * math.sin(turn)), f"Island {number}")
        self.assertEqual(track.warnings(layer()), [])

        def measure(name, change, count=20):
            start = time.perf_counter()
            for step in range(count):
                change(step)
            print(f"\n  cells: {name}: {(time.perf_counter() - start) / count * 1e3:.1f} ms", end="")

        def drag(step):
            road.data.splines[0].points[3].co.x += 0.01 * (step + 1)
            update()

        def drag_and_check(step):
            drag(step)
            track.warnings(layer())

        print(f"\n  cells: {len(drawn().points)} points, {len(drawn().colors)} areas", end="")
        measure("move a point of the road", drag)
        measure("the same with the warnings", drag_and_check)
        measure("make everything new", lambda _step: track._Track(layer()))
        measure("make the areas", lambda _step: track.fills(layer()))
        measure("flatten it", lambda _step: export.flat_mesh(data()), 2)
        print()


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(TrackTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
