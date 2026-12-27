"""Tests vector layers without a window."""

import math
import os
import sys
import tempfile
import time
import unittest

import bmesh
import bpy
import numpy as np
from bl_ext.user_default.k_games import export, layers, objects, picture, splines, vector


def data():
    return bpy.context.scene.k_games


def layer(place=None):
    return data().active_layer if place is None else data().layers[place]


def tool():
    return bpy.context.window_manager.k_games_tool


def update():
    """Blender does this by itself after every step of the user."""
    bpy.context.view_layer.update()


def add_layer(layer_type="VECTOR"):
    bpy.ops.k_games.add_layer(type=layer_type)
    update()


def add_square(x=0.0, y=0.0, size=2.0, color=None):
    """The way that a user adds a mesh."""
    if color is not None:
        tool().color = color
    bpy.ops.mesh.primitive_plane_add(size=size, location=(x, y, 0))
    update()
    return bpy.context.object


def add_circle(x=0.0, y=0.0, radius=1.0, color=None):
    if color is not None:
        tool().color = color
    bpy.ops.curve.primitive_bezier_circle_add(radius=radius, location=(x, y, 0))
    update()
    return bpy.context.object


def add_curve(kind, points, *, is_closed=True, order=4, mode="UNIFORM", weights=None, resolution=12):
    curve = bpy.data.curves.new("Curve", "CURVE")
    curve.dimensions = "2D"
    spline = curve.splines.new(kind)
    if kind == "BEZIER":
        spline.bezier_points.add(len(points) - 1)
        for point, place in zip(spline.bezier_points, points):
            point.handle_left_type = point.handle_right_type = "AUTO"
            point.co = (*place, 0)
    else:
        spline.points.add(len(points) - 1)
        for number, place in enumerate(points):
            spline.points[number].co = (*place, 0, 1 if weights is None else weights[number])
    spline.use_cyclic_u = is_closed
    spline.order_u = order
    spline.use_endpoint_u, spline.use_bezier_u = mode == "ENDPOINT", mode == "BEZIER"
    spline.resolution_u = resolution
    object = bpy.data.objects.new("Curve", curve)
    layer().collection.objects.link(object)
    update()
    return object


def ring(count, radius=1.0, seed=None):
    turns = 2 * math.pi * np.arange(count) / count
    radii = radius if seed is None else np.random.default_rng(seed).uniform(0.6, 1.4, count) * radius
    return np.stack([np.cos(turns) * radii, np.sin(turns) * radii], 1)


def select(*chosen):
    for object in bpy.context.view_layer.objects:
        object.select_set(object in chosen)
    bpy.context.view_layer.objects.active = chosen[0] if chosen else None


def edit(object):
    select(object)
    bpy.ops.object.mode_set(mode="EDIT")


def stop_editing():
    bpy.ops.object.mode_set(mode="OBJECT")
    update()


def shape_names(place=None):
    return [shape.name for shape in vector.shapes(layer(place))]


def shown(place=None):
    """What Grease Pencil draws for a layer: pairs of a color and a list of loops."""
    place = data().active if place is None else place
    drawing = data().grease_pencil.layers[len(data().layers) - 1 - place].frames[0].drawing
    result = {}
    for stroke in drawing.strokes:
        points = np.array([point.position for point in stroke.points])
        assert not points[:, 2].any(), "the picture isn't flat"
        result.setdefault(stroke.fill_id, (stroke.material_index, []))[1].append(points[:, :2])
    return list(result.values())


def real_loops(object):
    """The outlines of a curve object, as Blender evaluates them."""
    mesh = object.to_mesh()
    if mesh is None:
        return []
    following = {edge.vertices[0]: edge.vertices[1] for edge in mesh.edges}
    places = [(object.matrix_world @ vertex.co)[:2] for vertex in mesh.vertices]
    object.to_mesh_clear()
    loops = []
    while following:
        start = point = min(following)
        loop = []
        while point in following:
            loop.append(places[point])
            point = following.pop(point)
        if point == start:
            loops.append(np.array(loop))
    return loops


def wanted(place=None):
    """What a layer should show, worked out from its objects in another way than the add-on does."""
    result = []
    shapes = [object for object in layer(place).collection.all_objects if object.type in {"MESH", "CURVE"}]
    for shape in sorted(shapes, key=lambda shape: shape.k_games.order):
        if shape.type == "CURVE":
            loops = real_loops(shape)
            if loops:
                result.append((shape.k_games.color, loops))
        else:
            shape.update_from_editmode()
            for face in shape.data.polygons:
                places = [(shape.matrix_world @ shape.data.vertices[i].co)[:2] for i in face.vertices]
                result.append((face.material_index, [np.array(places)]))
    return result


class VectorTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        tool().color = 0
        bpy.ops.ed.undo_push(message="Start")

    def assert_picture_is_right(self):
        self.assertEqual(data().object.data, data().grease_pencil)
        for place, checked in enumerate(data().layers):
            if checked.type != "VECTOR":
                continue
            is_open = place == data().active and checked.visible and not checked.locked
            child = bpy.context.view_layer.layer_collection.children[checked.collection.name]
            self.assertEqual((child.collection, child.exclude), (checked.collection, False))
            self.assertEqual(child.hide_viewport, not is_open)
            self.assertTrue(checked.collection.hide_render)
            shapes = vector.shapes(checked)
            self.assertEqual([shape.k_games.order for shape in shapes], list(range(1, len(shapes) + 1)))
            for shape in shapes:
                self.assertEqual(shape.display_type, "WIRE")
                self.assertEqual((shape.location.z, *shape.rotation_euler[:2]), (0, 0, 0))
                if shape.type == "MESH":
                    self.assertEqual(shape.data.materials[:], [color.material for color in data().palette])
            actual, expected = shown(place), wanted(place)
            self.assertEqual([color for color, _loops in actual], [color for color, _loops in expected])
            for (_, loops), (_, others) in zip(actual, expected):
                self.assertEqual([len(loop) for loop in loops], [len(loop) for loop in others])
                for loop, other in zip(loops, others):
                    np.testing.assert_allclose(loop, other, atol=2e-5 * max(1, np.abs(other).max()))

    # ---- Curves

    def test_curves_are_like_in_blender(self):
        add_layer()
        cases = [
            ("BEZIER", dict(resolution=7)),
            ("BEZIER", dict(resolution=1)),
            ("POLY", {}),
        ]
        for order in (2, 3, 4, 5, 6):
            for mode in ("UNIFORM", "ENDPOINT", "BEZIER"):
                cases.append(("NURBS", dict(order=order, mode=mode, resolution=order + 3)))
        for number, (kind, options) in enumerate(cases):
            with self.subTest(kind, **options):
                count = 12 if options.get("mode") != "BEZIER" else 4 * (options["order"] - 1)
                if kind == "NURBS":
                    options = options | {"weights": np.random.default_rng(number).uniform(0.5, 2, count)}
                curve = add_curve(kind, ring(count, 5, seed=number), **options)
                self.assertEqual(len(shown()), 1)
                self.assert_picture_is_right()
                bpy.data.objects.remove(curve)
                update()

    def test_small_curves(self):
        """Whatever Blender can't make a closed line of isn't filled."""
        add_layer()
        for kind, count, order in (("BEZIER", 1, 4), ("POLY", 2, 4), ("NURBS", 2, 2), ("NURBS", 3, 4), ("BEZIER", 2, 4)):
            with self.subTest(kind, count=count, order=order):
                curve = add_curve(kind, ring(count, 5), order=order)
                self.assertEqual(len(shown()), int((kind, count) == ("BEZIER", 2) or splines.closed(curve.data) != []))
                self.assertEqual(vector.warnings(layer()), [] if shown() else ["Curve: only closed curves are filled"])
                bpy.data.objects.remove(curve)
                update()

    def test_inner_curves_cut_holes(self):
        add_layer()
        curve = add_curve("POLY", ring(8, 5))
        for radius in (3, 1):
            spline = curve.data.splines.new("POLY")
            spline.points.add(7)
            spline.points.foreach_set("co", np.column_stack([ring(8, radius), np.zeros(8), np.ones(8)]).ravel())
            spline.use_cyclic_u = True
        # An open one doesn't matter.
        curve.data.splines.new("POLY").points.add(5)
        update()
        self.assertEqual([len(loops) for _color, loops in shown()], [3])
        self.assert_picture_is_right()
        hits = [vector.shape_at(layer(), x, 0.1) == curve for x in (0, 2, 4, 6)]
        self.assertEqual(hits, [True, False, True, False])
        self.assertEqual(vector.warnings(layer()), ["Curve: only closed curves are filled"])

    # ---- Objects

    def test_new_objects_become_shapes(self):
        add_layer()
        self.assertEqual(bpy.context.view_layer.active_layer_collection.collection, layer().collection)
        square = add_square(1, 2, 3, color=2)
        circle = add_circle(-2, 0, 1.5, color=3)
        self.assertEqual([color for color, _loops in shown()], [2, 3])
        self.assertEqual(vector.shapes(layer()), [square, circle])
        self.assertEqual(vector.warnings(layer()), [])
        self.assert_picture_is_right()

    def test_transforming(self):
        add_layer()
        square, circle = add_square(), add_circle()
        square.location, square.rotation_euler, square.scale = (5, -3, 0), (0, 0, 1), (2, 0.5, 1)
        circle.location, circle.scale = (-5, 0, 0), (-2, 1, 1)
        update()
        self.assert_picture_is_right()
        select(square, circle)
        bpy.ops.transform.rotate(value=0.7, orient_axis="Z")
        bpy.ops.transform.translate(value=(1, 2, 3))
        update()
        self.assert_picture_is_right()
        empty = bpy.data.objects.new("Parent", None)
        bpy.context.scene.collection.objects.link(empty)
        square.parent = empty
        empty.location = (3, 3, 0)
        update()
        self.assert_picture_is_right()

    def test_everything_stays_flat(self):
        add_layer()
        square = add_square()
        square.location.z = 5
        square.rotation_euler = (0.5, 0.2, 0.1)
        update()
        update()
        self.assert_picture_is_right()
        for vertex in square.data.vertices:
            vertex.co.z = vertex.index + 1
        square.data.update()
        update()
        # This runs by itself when there's a window.
        objects._flatten()
        self.assertEqual({vertex.co.z for vertex in square.data.vertices}, {0})
        edit(square)
        for vertex in bmesh.from_edit_mesh(square.data).verts:
            vertex.co.z = -2
        bmesh.update_edit_mesh(square.data)
        update()
        self.assertEqual(len(shown()), 1)
        objects._flatten()
        self.assertEqual({vertex.co.z for vertex in bmesh.from_edit_mesh(square.data).verts}, {0})
        stop_editing()
        circle = add_circle()
        circle.data.dimensions = "3D"
        circle.data.splines[0].bezier_points[0].co.z = 3
        circle.data.extrude = 1
        update()
        update()
        self.assertEqual((circle.data.dimensions, circle.data.extrude), ("2D", 0))
        self.assert_picture_is_right()

    def test_repairs_the_collection(self):
        add_layer()
        add_square()
        collection = layer().collection
        child = bpy.context.view_layer.layer_collection.children[collection.name]

        def move_into_another():
            other = bpy.data.collections.new("Other")
            bpy.context.scene.collection.children.link(other)
            other.children.link(collection)
            bpy.context.scene.collection.children.unlink(collection)

        changes = {
            "hide": lambda: setattr(child, "hide_viewport", True),
            "exclude": lambda: setattr(child, "exclude", True),
            "disable": lambda: setattr(collection, "hide_viewport", True),
            "rename": lambda: setattr(collection, "name", "Something"),
            "render": lambda: setattr(collection, "hide_render", False),
            "unlink": move_into_another,
            "delete": lambda: bpy.data.collections.remove(collection),
        }
        for name, change in changes.items():
            with self.subTest(name):
                change()
                picture.repair(bpy.context.scene)
                update()
                self.assert_picture_is_right()
        self.assertEqual(shape_names(), [])
        layer().name = "Water"
        self.assertEqual(layer().collection.name, "Water")

    def test_only_the_active_layer_can_be_selected(self):
        add_layer()
        square = add_square()
        add_layer()
        circle = add_circle()
        bpy.ops.object.select_all(action="SELECT")
        self.assertIn(circle, bpy.context.selected_objects)
        self.assertNotIn(square, bpy.context.selected_objects)
        data().active = 1
        update()
        self.assertEqual((square.visible_get(), circle.visible_get()), (True, False))
        self.assertIsNone(bpy.context.view_layer.objects.active)
        self.assert_picture_is_right()
        self.assertEqual(len(shown(0)) + len(shown(1)), 2)
        for name, value in (("visible", False), ("locked", True)):
            setattr(layer(), name, value)
            update()
            self.assertFalse(square.visible_get(), name)
            self.assertFalse(bpy.ops.k_games.add_shape.poll(), name)
            self.assert_picture_is_right()
            setattr(layer(), name, not value)
        add_layer("HEX")
        self.assertEqual(bpy.context.view_layer.active_layer_collection.collection, bpy.context.scene.collection)
        cube = add_square()
        self.assertEqual((cube.k_games.is_known, cube.display_type), (False, "TEXTURED"))
        self.assert_picture_is_right()

    def test_objects_that_cannot_be_shapes(self):
        add_layer()
        bpy.ops.object.light_add(location=(0, 0, 3))
        bpy.ops.object.text_add()
        square = add_square()
        square.modifiers.new("Bevel", "BEVEL")
        empty = bpy.data.objects.new("Nothing", bpy.data.meshes.new("Nothing"))
        layer().collection.objects.link(empty)
        update()
        self.assertEqual(len(shown()), 1)
        warnings = vector.warnings(layer())
        self.assertEqual(warnings[2:], ["Plane: modifiers have no effect", "Nothing: only faces are filled"])
        self.assertTrue(all(text.endswith("can't be a shape") for text in warnings[:2]))
        self.assertEqual(next(object for object in layer().collection.objects if object.type == "LIGHT").location.z, 3)

    def test_starting_shapes_with_the_buttons(self):
        add_layer()
        tool().color = 1
        for kind, mode in (("PEN", "EDIT_CURVE"), ("CIRCLE", "EDIT_CURVE"), ("MESH", "EDIT_MESH")):
            with self.subTest(kind):
                self.assertEqual(bpy.ops.k_games.add_shape(kind=kind), {"FINISHED"})
                self.assertEqual(bpy.context.mode, mode)
                self.assertEqual(bpy.context.selected_objects, [bpy.context.object])
                stop_editing()
        self.assertEqual([color for color, _loops in shown()], [1])
        circle = shown()[0][1][0]
        np.testing.assert_allclose(np.linalg.norm(circle, axis=1), 1, atol=3e-4)
        self.assert_picture_is_right()

    # ---- Edit Mode

    def test_editing_a_mesh(self):
        add_layer()
        square = add_square(3, 0, color=1)
        edit(square)
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.subdivide()
        update()
        self.assertEqual([color for color, _loops in shown()], [1] * 4)
        bpy.ops.transform.resize(value=(2, 3, 1))
        update()
        self.assert_picture_is_right()
        # New faces get the selected color.
        bpy.ops.mesh.delete(type="ONLY_FACE")
        update()
        self.assertEqual(shown(), [])
        bpy.ops.k_games.select_color(index=3)
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.edge_face_add()
        update()
        self.assertEqual({color for color, _loops in shown()}, {3})
        self.assert_picture_is_right()
        stop_editing()
        self.assert_picture_is_right()

    def test_editing_a_curve(self):
        add_layer()
        circle = add_circle(1, 1)
        edit(circle)
        bpy.ops.curve.select_all(action="SELECT")
        bpy.ops.transform.translate(value=(2, 0, 0))
        update()
        self.assertGreater(shown()[0][1][0][:, 0].min(), 1.9)
        bpy.ops.curve.cyclic_toggle()
        update()
        self.assertEqual(shown(), [])
        bpy.ops.curve.cyclic_toggle()
        bpy.ops.k_games.select_color(index=2)
        update()
        self.assertEqual([color for color, _loops in shown()], [2])
        stop_editing()
        self.assert_picture_is_right()

    def test_colors_of_faces(self):
        add_layer()
        square = add_square(color=0)
        edit(square)
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.subdivide()
        faces = bmesh.from_edit_mesh(square.data).faces
        faces.ensure_lookup_table()
        bpy.ops.mesh.select_all(action="DESELECT")
        bpy.context.scene.tool_settings.mesh_select_mode = (False, False, True)
        faces[1].select = True
        bpy.ops.ed.undo_push(message="Before")
        self.assertEqual(bpy.ops.k_games.select_color(index=2), {"FINISHED"})
        self.assertEqual(bpy.ops.k_games.select_color(index=2), {"CANCELLED"})
        bpy.ops.ed.undo_push(message="Color")
        self.assertEqual([color for color, _loops in shown()], [0, 2, 0, 0])
        bpy.ops.ed.undo()
        self.assertEqual([color for color, _loops in shown()], [0, 0, 0, 0])
        bpy.ops.ed.redo()
        self.assertEqual([color for color, _loops in shown()], [0, 2, 0, 0])
        stop_editing()
        self.assert_picture_is_right()

    # ---- Colors and order

    def test_recoloring_selected_shapes(self):
        add_layer()
        square, circle, other = add_square(color=0), add_circle(color=0), add_circle(color=0)
        select(square, circle)
        bpy.ops.k_games.select_color(index=3)
        self.assertEqual([color for color, _loops in shown()], [3, 3, 0])
        select()
        self.assertEqual(bpy.ops.k_games.select_color(index=1), {"CANCELLED"})
        self.assertEqual(([color for color, _loops in shown()], tool().color), ([3, 3, 0], 1))
        update()
        self.assert_picture_is_right()
        self.assertEqual(other.k_games.color, 0)

    def test_removing_a_color(self):
        add_layer()
        for color in range(4):
            add_square(color, color=color)
            add_circle(color, 2, color=color)
        add_layer("HEX")
        layers.set_cells(bpy.context.scene, layer(), np.arange(271) % 5 - 1)
        layers.remove_color(bpy.context.scene, 1)
        self.assertEqual([color for color, _loops in shown(1)], [0, 0, 0, 0, 1, 1, 2, 2])
        update()
        self.assert_picture_is_right()
        layers.add_color(bpy.context.scene)
        update()
        self.assert_picture_is_right()

    def test_order(self):
        add_layer()
        made = [add_square(color=color % 4) for color in range(5)]
        for object, name in zip(made, "ABCDE"):
            object.name = name
        a, b, _c, d, e = made

        def order():
            update()
            self.assert_picture_is_right()
            return "".join(shape_names())

        self.assertEqual(order(), "ABCDE")
        select(a, b)
        bpy.ops.k_games.arrange_shapes(where="UP")
        self.assertEqual(order(), "CABDE")
        bpy.ops.k_games.arrange_shapes(where="TOP")
        self.assertEqual(order(), "CDEAB")
        self.assertEqual(bpy.ops.k_games.arrange_shapes(where="UP"), {"CANCELLED"})
        select(e, b)
        bpy.ops.k_games.arrange_shapes(where="DOWN")
        self.assertEqual(order(), "CEDBA")
        bpy.ops.k_games.arrange_shapes(where="BOTTOM")
        self.assertEqual(order(), "EBCDA")
        self.assertEqual(vector.shape_at(layer(), 0.5, 0.5), a)
        # A duplicate is right above the original.
        select(d)
        bpy.ops.object.duplicate()
        bpy.context.object.name = "F"
        self.assertEqual(order(), "EBCDFA")
        bpy.data.objects.remove(b)
        self.assertEqual(order(), "ECDFA")

    def test_joining_and_separating(self):
        add_layer()
        squares = [add_square(3 * number, color=number) for number in range(3)]
        select(*squares)
        bpy.ops.object.join()
        update()
        self.assertEqual(sorted(color for color, _loops in shown()), [0, 1, 2])
        self.assert_picture_is_right()
        edit(bpy.context.object)
        bpy.ops.mesh.separate(type="LOOSE")
        stop_editing()
        self.assertEqual(len(vector.shapes(layer())), 3)
        self.assert_picture_is_right()

    # ---- Layers

    def test_duplicating_and_removing_a_layer(self):
        add_layer()
        before = {name: len(getattr(bpy.data, name)) for name in ("objects", "meshes", "curves", "collections")}
        add_square(color=2)
        add_circle(3, color=1)
        bpy.ops.k_games.duplicate_layer()
        update()
        self.assertEqual([color for color, _loops in shown(0)], [2, 1])
        self.assertEqual(len({*layer(0).collection.objects, *layer(1).collection.objects}), 4)
        self.assert_picture_is_right()
        vector.shapes(layer())[0].location.x = 9
        update()
        self.assert_picture_is_right()
        self.assertEqual(vector.shapes(layer(1))[0].location.x, 0)
        bpy.ops.ed.undo_push(message="Before")
        bpy.ops.k_games.remove_layer()
        bpy.ops.ed.undo_push(message="Remove")
        update()
        self.assert_picture_is_right()
        bpy.ops.ed.undo()
        self.assertEqual(len(data().layers), 2)
        self.assert_picture_is_right()
        bpy.ops.ed.redo()
        for shape in vector.shapes(layer()):
            bpy.data.objects.remove(shape)
        bpy.data.orphans_purge(do_local_ids=True)
        self.assertEqual({name: len(getattr(bpy.data, name)) for name in before}, before)
        bpy.ops.k_games.remove_layer()
        self.assertEqual((len(bpy.data.objects), len(bpy.data.collections)), (3, 1))

    def test_undo_and_redo(self):
        states = []

        def state():
            return [(kept.name, kept.visible, [(color, np.concatenate(loops).round(4).tolist()) for color, loops in shown(place)])
                    for place, kept in enumerate(data().layers)]

        def push(name):
            update()
            bpy.ops.ed.undo_push(message=name)
            states.append(state())

        add_layer()
        push("Layer")
        add_square(color=1)
        push("Square")
        add_circle(color=2)
        push("Circle")
        bpy.ops.transform.translate(value=(3, 1, 0))
        push("Move")
        bpy.ops.k_games.arrange_shapes(where="BOTTOM")
        push("Lower")
        bpy.ops.k_games.select_color(index=3)
        push("Color")
        add_layer()
        push("Another layer")
        add_square(color=0)
        push("Square")
        layers.move(bpy.context.scene, 1)
        push("Move the layer")
        bpy.ops.k_games.remove_layer()
        push("Remove it")
        steps = [(bpy.ops.ed.undo, expected) for expected in reversed(states[:-1])]
        steps += [(bpy.ops.ed.redo, expected) for expected in states[1:]]
        for step, expected in steps:
            step()
            self.assertEqual(state(), expected)
            self.assert_picture_is_right()

    def test_save_and_open(self):
        add_layer()
        add_square(color=1)
        add_circle(2, color=3)
        add_layer()
        before = shown(1)
        path = os.path.join(tempfile.gettempdir(), "vector.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.read_homefile(use_factory_startup=True)
        bpy.ops.wm.open_mainfile(filepath=path)
        for (color, loops), (other, others) in zip(shown(1), before, strict=True):
            self.assertEqual(color, other)
            np.testing.assert_array_equal(loops, others)
        self.assert_picture_is_right()

    def test_copied_scenes_have_their_own_shapes(self):
        for kind in ("EMPTY", "LINK_COPY", "FULL_COPY"):
            with self.subTest(kind):
                self.setUp()
                add_layer()
                square = add_square(color=1)
                add_layer()
                add_circle(color=2)
                first = bpy.context.scene
                bpy.ops.scene.new(type=kind)
                # This runs by itself when there's a window.
                picture._repair_all()
                update()
                self.assertFalse(picture.shared_with_others(first))
                self.assertEqual([len(shown(0)), len(shown(1))], [1, 1])
                self.assert_picture_is_right()
                self.assertNotIn(square, bpy.context.scene.objects[:])
                vector.shapes(layer())[0].location.x = 7
                bpy.ops.k_games.remove_layer()
                update()
                self.assert_picture_is_right()
                bpy.context.window.scene = first
                update()
                self.assertEqual([len(shown(0)), len(shown(1))], [1, 1])
                self.assert_picture_is_right()

    # ---- Export

    def test_export(self):
        add_layer("HEX")
        layers.set_cells(bpy.context.scene, layer(), np.zeros(271, int))
        add_layer()
        green = add_curve("POLY", ring(6, 6))
        green.k_games.color = 1
        hole = green.data.splines.new("POLY")
        hole.points.add(5)
        hole.points.foreach_set("co", np.column_stack([ring(6, 3), np.zeros(6), np.ones(6)]).ravel())
        hole.use_cyclic_u = True
        add_square(5, 0, 2, color=2)
        vertices, triangles, colors = export.flat_mesh(data())
        corners = vertices[triangles]
        sides = np.roll(corners, -1, 1) - corners
        for x, y, color in ((0, 0.1, 0), (4.5, 0.5, 2), (-4, 0.1, 1), (4, -2.5, 1), (0, 9, 0), (0, 40, None)):
            offsets = np.array((x, y)) - corners
            hits = np.nonzero((sides[..., 0] * offsets[..., 1] - sides[..., 1] * offsets[..., 0] > 0).all(1))[0]
            self.assertEqual([int(colors[hit]) for hit in hits], [] if color is None else [color], (x, y))
        path = os.path.join(tempfile.gettempdir(), "vector.gltf")
        for options in ({}, {"export_hierarchy_full_collections": True}, {"use_visible": True}):
            with self.assertNoLogs("glTFImporter_errors"):
                bpy.ops.export_scene.gltf(filepath=path, export_format="GLTF_SEPARATE", **options)
            with open(path, encoding="utf-8") as file:
                text = file.read()
            self.assertIn('"k-games"', text)
            for name in ("Plane", "Curve", layer().name):
                self.assertNotIn(f'"{name}"', text, options)

    # ---- Speed

    def test_speed(self):
        """Only prints the times, because they depend on the computer. They don't include drawing."""
        add_layer()
        for number in range(200):
            add_curve("BEZIER", ring(12, 1) + (number % 20 * 3, number // 20 * 3))
        moved = vector.shapes(layer())[0]
        bpy.ops.mesh.primitive_grid_add(x_subdivisions=60, y_subdivisions=60, size=20)
        update()
        grid = bpy.context.object
        times = {}

        def measure(name, change):
            start = time.perf_counter()
            for step in range(10):
                change(step)
                update()
            times[name] = (time.perf_counter() - start) / 10 * 1e3

        measure("move one of 201 shapes", lambda step: setattr(moved.location, "x", step / 10))
        measure("move a mesh with 3,481 faces", lambda step: setattr(grid.location, "x", step / 10))
        edit(grid)

        def drag(step):
            next(iter(bmesh.from_edit_mesh(grid.data).verts)).co.x = step / 10
            bmesh.update_edit_mesh(grid.data)

        measure("drag one of its vertices", drag)
        print("\n  " + "\n  ".join(f"cells: {name}: {value:.1f} ms" for name, value in times.items()))


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(VectorTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
