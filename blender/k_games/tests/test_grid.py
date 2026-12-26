"""Tests creating, resizing, coloring and protecting the grid, without a window."""

import os
import sys
import tempfile
import time
import unittest
import unittest.mock

import bpy
import numpy as np
from bl_ext.user_default.hex_grid import cells, grid


def data():
    return bpy.context.scene.hex_grid


def update():
    """Blender does this by itself after every step of the user."""
    bpy.context.view_layer.update()


def colors(count=None):
    return data().read_cells()[:count]


def set_random_colors(seed=1):
    wanted = np.random.default_rng(seed).integers(0, len(data().palette), len(colors()))
    grid.set_cells(bpy.context.scene, wanted)
    return wanted


def outliners():
    spaces = [space for screen in bpy.data.screens for area in screen.areas for space in area.spaces]
    return [space for space in spaces if space.type == "OUTLINER"]


def outliner_filters():
    return {space.filter_state for space in outliners()}


def set_outliner_filters(state):
    for space in outliners():
        space.filter_state = state


def save_and_open(name):
    path = os.path.join(tempfile.gettempdir(), name)
    bpy.ops.wm.save_as_mainfile(filepath=path)
    bpy.ops.wm.read_homefile(use_factory_startup=True)
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=True)


class GridTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        bpy.ops.ed.undo_push(message="Start")

    def create(self, size=None):
        bpy.ops.hex_grid.create()
        if size:
            data().size = size
        update()

    def assert_grid_is_right(self, name_end=""):
        """Compares what Blender shows with what the scene says. Names end with a number if another scene has them."""
        hex_grid, mesh = data().object, data().object.data
        count = cells.cell_count(data().size)
        vertices, triangles = cells.mesh_arrays(data().size)
        self.assertIn(hex_grid, bpy.context.view_layer.objects[:])
        self.assertEqual(hex_grid.users_collection, (bpy.context.scene.collection,))
        self.assertTrue(hex_grid.hide_select)
        self.assertEqual(hex_grid.matrix_world, hex_grid.matrix_world.Identity(4))
        self.assertEqual(len(hex_grid.modifiers), 0)
        np.testing.assert_array_equal([vertex.co[:] for vertex in mesh.vertices], vertices * data().scale)
        np.testing.assert_array_equal([face.vertices[:] for face in mesh.polygons], triangles)
        shown = [face.material_index for face in mesh.polygons]
        np.testing.assert_array_equal(shown, np.repeat(colors(count), 6))
        self.assertEqual(mesh.materials[:], [color.material for color in data().palette])
        self.assertEqual([slot.material for slot in hex_grid.material_slots], mesh.materials[:])
        for number, color in enumerate(data().palette, 1):
            self.assertEqual(color.material.name, f".HexGrid {number}{name_end}")
            self.assertTrue(grid._is_unlit(color.material, color.rgb))

    # ---- Creating and deleting

    def test_nothing_happens_without_a_grid(self):
        bpy.context.scene.objects["Cube"].location.x = 1
        update()
        self.assertFalse(data().exists)
        self.assertEqual(len(bpy.data.objects), 3)
        self.assertEqual(bpy.context.scene.view_settings.view_transform, "AgX")

    def test_create(self):
        self.create()
        self.assertEqual(data().size, 10)
        self.assertEqual(len(data().object.data.polygons), 271 * 6)
        self.assert_grid_is_right()
        self.assertFalse(bpy.ops.hex_grid.create.poll())

    def test_delete_leaves_nothing(self):
        before = {name: len(getattr(bpy.data, name)) for name in ("objects", "meshes", "materials")}
        self.create()
        set_random_colors()
        bpy.ops.hex_grid.delete()
        update()
        self.assertEqual({name: len(getattr(bpy.data, name)) for name in before}, before)
        self.assertFalse(bpy.ops.hex_grid.delete.poll())
        self.create()
        self.assertEqual(set(colors()), {0})
        self.assert_grid_is_right()

    def test_delete_and_undo(self):
        self.create(4)
        data().scale = 3
        wanted = set_random_colors()
        bpy.ops.ed.undo_push(message="Paint")
        bpy.ops.hex_grid.delete()
        bpy.ops.ed.undo_push(message="Delete")
        bpy.ops.ed.undo()
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_grid_is_right()

    # ---- Size

    def test_shrinking_keeps_hidden_colors(self):
        self.create(12)
        wanted = set_random_colors()
        data().size = 3
        self.assert_grid_is_right()
        self.assertTrue(grid.paint(bpy.context.scene, np.array([0]), 3))
        wanted[0] = 3
        data().size = 12
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_grid_is_right()

    def test_size_has_limits(self):
        self.create()
        data().size = 0
        self.assertEqual(data().size, 1)
        self.assert_grid_is_right()
        data().size = 100000
        self.assertEqual(data().size, 200)
        self.assertEqual(len(data().object.data.polygons), 119401 * 6)

    def test_scale_is_the_distance_from_center_to_corner(self):
        self.create(6)
        self.assertEqual(data().scale, 1)
        wanted = set_random_colors()
        for scale in (2, 0.1, 37.5, 1000):
            data().scale = scale
            mesh = data().object.data
            corners = np.array([[mesh.vertices[i].co[:] for i in face.vertices] for face in mesh.polygons])
            for corner in (1, 2):
                distances = np.linalg.norm(corners[:, corner] - corners[:, 0], axis=1)
                np.testing.assert_allclose(distances, scale, rtol=1e-4)
            # Only the mesh changes, so exported files have the real lengths and no extra scale.
            self.assertEqual(data().object.scale[:], (1, 1, 1))
            np.testing.assert_array_equal(colors(), wanted)
            self.assert_grid_is_right()
        data().size = 9
        self.assert_grid_is_right()

    def test_scale_has_limits_and_starts_at_1(self):
        self.create(2)
        data().scale = 0
        self.assertAlmostEqual(data().scale, 0.001)
        self.assert_grid_is_right()
        bpy.ops.hex_grid.delete()
        self.create(2)
        self.assertEqual(data().scale, 1)

    def test_undo_and_redo(self):
        self.create(5)
        states = []

        def state():
            return data().size, data().scale, colors().tolist(), [tuple(color.rgb) for color in data().palette]

        def push(name):
            update()
            bpy.ops.ed.undo_push(message=name)
            states.append(state())

        push("Create")
        set_random_colors()
        push("Paint")
        data().size = 2
        push("Shrink")
        data().scale = 2.5
        push("Scale")
        grid.paint(bpy.context.scene, np.array([0, 1]), 2)
        push("Paint again")
        data().palette[2].hex = "#C81E5A"
        push("Color")
        data().size = 6
        push("Grow")
        steps = [(bpy.ops.ed.undo, wanted) for wanted in reversed(states[:-1])]
        steps += [(bpy.ops.ed.redo, wanted) for wanted in states[1:]]
        for step, wanted in steps:
            step()
            self.assertEqual(state(), wanted)
            self.assert_grid_is_right()

    def test_save_and_open_while_shrunk(self):
        self.create(9)
        wanted = set_random_colors()
        data().size = 2
        data().scale = 2
        path = os.path.join(tempfile.gettempdir(), "saved.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.read_homefile(use_factory_startup=True)
        bpy.ops.wm.open_mainfile(filepath=path)
        self.assertEqual(data().scale, 2)
        data().size = 9
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_grid_is_right()

    # ---- Colors

    def test_ways_to_set_a_color(self):
        self.create()
        color = data().palette[1]
        for text, rgb in (("#C81E5A", (200, 30, 90)), ("0cb4f0", (12, 180, 240)), ("#F80", (255, 136, 0))):
            color.hex = text
            self.assertEqual(tuple(color.rgb), rgb)
        for text in ("", "red", "#12345", "#1234567"):
            color.hex = text
            self.assertEqual(tuple(color.rgb), (255, 136, 0))
        # Every value survives the way through the color picker.
        for value in range(256):
            color.rgb = (value, 0, 255 - value)
            color.swatch = color.swatch
            self.assertEqual(tuple(color.rgb), (value, 0, 255 - value))
        self.assert_grid_is_right()

    def test_adding_and_removing_colors(self):
        self.create(6)
        self.assertEqual(grid.add_color(bpy.context.scene), 4)
        wanted = set_random_colors()
        rgb = [tuple(color.rgb) for color in data().palette]
        self.assertEqual(len(set(rgb)), 5)
        data().size = 2
        grid.remove_color(bpy.context.scene, 2)
        data().size = 6
        np.testing.assert_array_equal(colors(), [{2: 0, 3: 2, 4: 3}.get(color, color) for color in wanted])
        self.assertEqual([tuple(color.rgb) for color in data().palette], rgb[:2] + rgb[3:])
        self.assert_grid_is_right()
        grid.remove_color(bpy.context.scene, 0)
        self.assert_grid_is_right()
        while bpy.ops.hex_grid.remove_color.poll():
            bpy.ops.hex_grid.remove_color()
        self.assertEqual(len(data().palette), 1)
        self.assert_grid_is_right()
        while bpy.ops.hex_grid.add_color.poll():
            bpy.ops.hex_grid.add_color()
        self.assertEqual(len(data().palette), 255)
        grid.paint(bpy.context.scene, np.array([3]), 254)
        self.assertEqual(colors()[3], 254)
        self.assert_grid_is_right()

    def test_color_settings(self):
        self.create()
        scene = bpy.context.scene
        self.assertEqual(grid.wrong_color_settings(scene), [])
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.exposure = 1
        scene.render.dither_intensity = 1
        self.assertEqual(grid.wrong_color_settings(scene), ["View Transform", "Exposure", "Dither"])
        bpy.ops.hex_grid.fix_color_settings()
        self.assertEqual(grid.wrong_color_settings(scene), [])

    # ---- Protection

    def test_other_objects_can_be_deleted_without_the_grid(self):
        self.create()
        bpy.ops.object.select_all(action="SELECT")
        self.assertEqual(len(bpy.context.selected_objects), 3)
        bpy.ops.object.delete()
        update()
        self.assertEqual(bpy.context.scene.objects[:], [data().object])
        self.assert_grid_is_right()

    def test_repairs_everything(self):
        self.create(3)
        data().scale = 2
        set_random_colors()
        other = bpy.data.materials.new("Other")

        def hex_grid():
            return data().object

        def material():
            return data().palette[1].material

        def node(kind):
            return next(node for node in material().node_tree.nodes if node.type == kind)

        def move_vertex():
            hex_grid().data.vertices[3].co.z = 1
            hex_grid().data.update()

        def color_face():
            hex_grid().data.polygons[0].material_index = 3
            hex_grid().data.update()

        def animate():
            hex_grid().location.x = 5
            hex_grid().keyframe_insert("location", frame=1)

        def move_to_excluded_collection():
            collection = bpy.data.collections.new("Excluded")
            bpy.context.scene.collection.children.link(collection)
            collection.objects.link(hex_grid())
            bpy.context.scene.collection.objects.unlink(hex_grid())
            bpy.context.view_layer.layer_collection.children["Excluded"].exclude = True

        def link_slot_to_object():
            slot = hex_grid().material_slots[1]
            slot.link = "OBJECT"
            slot.material = other

        def edit_mode():
            # Without this, the grid stops being the active object before the mode can change.
            with grid._writing():
                bpy.context.view_layer.objects.active = hex_grid()
                bpy.ops.object.mode_set(mode="EDIT")
            update()
            # This runs by itself when there's a window.
            grid._leave_mode()
            self.assertEqual(hex_grid().mode, "OBJECT")

        changes = {
            "move": lambda: setattr(hex_grid(), "location", (1, 2, 3)),
            "rotate": lambda: setattr(hex_grid(), "rotation_euler", (1, 0, 0)),
            "scale": lambda: setattr(hex_grid(), "scale", (2, 2, 2)),
            "make selectable": lambda: setattr(hex_grid(), "hide_select", False),
            "hide from renders": lambda: setattr(hex_grid(), "hide_render", True),
            "rename": lambda: setattr(hex_grid(), "name", "Something"),
            "parent": lambda: setattr(hex_grid(), "parent", bpy.data.objects["Cube"]),
            "modifier": lambda: hex_grid().modifiers.new("Modifier", "SUBSURF"),
            "constraint": lambda: hex_grid().constraints.new("COPY_LOCATION"),
            "animate": animate,
            "move a vertex": move_vertex,
            "color a face": color_face,
            "delete all faces": lambda: hex_grid().data.clear_geometry(),
            "other mesh": lambda: setattr(hex_grid(), "data", bpy.data.meshes["Cube"]),
            "edit mode": edit_mode,
            "unlink": lambda: bpy.context.scene.collection.objects.unlink(hex_grid()),
            "move to an excluded collection": move_to_excluded_collection,
            "delete the object": lambda: bpy.data.objects.remove(hex_grid()),
            "delete the mesh": lambda: bpy.data.meshes.remove(hex_grid().data),
            "material: color": lambda: setattr(node("EMISSION").inputs["Color"], "default_value", (0, 1, 0, 1)),
            "material: strength": lambda: setattr(node("EMISSION").inputs["Strength"], "default_value", 2),
            "material: remove a node": lambda: material().node_tree.nodes.remove(node("EMISSION")),
            "material: add a node": lambda: material().node_tree.nodes.new("ShaderNodeBsdfPrincipled"),
            "material: mute a node": lambda: setattr(node("EMISSION"), "mute", True),
            "material: remove links": lambda: material().node_tree.links.clear(),
            "material: viewport color": lambda: setattr(material(), "diffuse_color", (0, 1, 0, 1)),
            "material: rename": lambda: setattr(material(), "name", "Something"),
            "material: delete": lambda: bpy.data.materials.remove(material()),
            "material: replace": lambda: hex_grid().data.materials.__setitem__(1, other),
            "material: clear": lambda: hex_grid().data.materials.clear(),
            "material: link a slot to the object": link_slot_to_object,
        }
        for name, change in changes.items():
            with self.subTest(name):
                change()
                update()
                update()
                self.assert_grid_is_right()
        self.assertIn("Cube", bpy.context.scene.objects)

    def test_linked_grid_with_the_same_name(self):
        self.create(2)
        path = os.path.join(tempfile.gettempdir(), "library.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        self.setUp()
        self.create(3)
        with bpy.data.libraries.load(path, link=True) as (_source, target):
            target.objects = ["HexGrid"]
        # In this order, looking for the name finds the linked one.
        objects = bpy.context.scene.collection.objects
        objects.unlink(data().object)
        objects.link(target.objects[0])
        update()
        self.assertIsNotNone(objects[0].library)
        grid.repair(bpy.context.scene)
        self.assert_grid_is_right()

    def test_settings_cannot_be_animated(self):
        self.create()
        for path in ("size", "scale", "palette[0].rgb", "palette[0].swatch", "palette[0].hex"):
            with self.subTest(path), self.assertRaisesRegex(TypeError, "not animatable"):
                bpy.context.scene.keyframe_insert("hex_grid." + path)

    def test_buttons_only_work_in_object_mode(self):
        names = ("delete", "show_or_hide", "fix_color_settings", "add_color", "remove_color")
        for mode, is_on in (("SCULPT", False), ("EDIT", False), ("OBJECT", True)):
            bpy.ops.object.mode_set(mode=mode)
            self.assertEqual(bpy.ops.hex_grid.create.poll(), is_on, mode)
        self.create()
        bpy.context.view_layer.objects.active = bpy.data.objects["Cube"]
        for mode, is_on in (("SCULPT", False), ("EDIT", False), ("OBJECT", True)):
            bpy.ops.object.mode_set(mode=mode)
            for name in names:
                self.assertEqual(getattr(bpy.ops.hex_grid, name).poll(), is_on, f"{name} in {mode}")

    def test_painting_does_not_compare_the_whole_mesh(self):
        self.create(3)
        update()
        with unittest.mock.patch.object(grid, "_repair_mesh", wraps=grid._repair_mesh) as repair_mesh:
            for color in (1, 2, 1):
                grid.paint(bpy.context.scene, np.arange(7), color)
                update()
            repair_mesh.assert_not_called()
            # But a change by something else right after that gets noticed.
            data().object.data.vertices[3].co.z = 1
            data().object.data.update()
            update()
            repair_mesh.assert_called()
        update()
        self.assert_grid_is_right()

    def test_never_becomes_the_active_object(self):
        self.create()
        bpy.context.view_layer.objects.active = data().object
        update()
        self.assertIsNone(bpy.context.view_layer.objects.active)

    def test_two_scenes_do_not_disturb_each_other(self):
        self.create(3)
        first = bpy.context.scene
        wanted = set_random_colors()
        bpy.ops.scene.new(type="NEW")
        self.create(4)
        self.assertNotEqual(first.hex_grid.object, data().object)
        for _ in range(3):
            update()
        bpy.context.window.scene = first
        update()
        np.testing.assert_array_equal(colors(), wanted)
        self.assertEqual(len(first.hex_grid.object.data.polygons), 19 * 6)

    def test_copied_scenes_have_their_own_grids(self):
        for kind in ("EMPTY", "LINK_COPY", "FULL_COPY"):
            with self.subTest(kind):
                self.setUp()
                self.create(3)
                first = bpy.context.scene
                wanted = set_random_colors()
                rgb = [tuple(color.rgb) for color in data().palette]
                bpy.ops.scene.new(type=kind)
                # This runs by itself when there's a window.
                grid._repair_all()
                second = bpy.context.scene
                np.testing.assert_array_equal(colors(), wanted)
                self.assert_grid_is_right(name_end=".001")
                self.assertNotIn(first.hex_grid.object, second.objects[:])

                data().size = 4
                data().palette[1].rgb = (1, 2, 3)
                grid.paint(second, np.arange(7), 1)
                update()
                self.assert_grid_is_right(name_end=".001")
                bpy.context.window.scene = first
                update()
                self.assertEqual([tuple(color.rgb) for color in data().palette], rgb)
                np.testing.assert_array_equal(colors(), wanted)
                self.assert_grid_is_right()

                bpy.context.window.scene = second
                bpy.ops.hex_grid.delete()
                bpy.context.window.scene = first
                update()
                self.assert_grid_is_right()

    def test_turning_the_add_on_off_and_on(self):
        self.create(4)
        wanted = set_random_colors()
        name = "bl_ext.user_default.hex_grid"
        bpy.ops.preferences.addon_disable(module=name)
        self.assertFalse(hasattr(bpy.types.Scene, "hex_grid"))
        self.assertEqual(outliner_filters(), {"ALL"})
        self.assertEqual(len(bpy.data.objects["HexGrid"].data.polygons), 37 * 6)
        bpy.data.objects["HexGrid"].location.x = 1
        path = os.path.join(tempfile.gettempdir(), "without_add_on.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.open_mainfile(filepath=path)
        bpy.ops.preferences.addon_enable(module=name)
        # This runs by itself when there's a window.
        grid._check_open_file()
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_grid_is_right()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})

    # ---- Outliner

    def test_outliner_filter_is_on_while_there_is_a_grid(self):
        self.assertEqual(outliner_filters(), {"ALL"})
        bpy.ops.hex_grid.create()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        bpy.ops.ed.undo_push(message="Create")
        bpy.ops.ed.undo()
        self.assertEqual(outliner_filters(), {"ALL"})
        bpy.ops.ed.redo()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        save_and_open("filtered.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        bpy.ops.hex_grid.delete()
        self.assertEqual(outliner_filters(), {"ALL"})

    def test_outliner_filter_of_the_user_stays(self):
        set_outliner_filters("SELECTABLE")
        save_and_open("without_grid.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        bpy.ops.hex_grid.create()
        bpy.ops.hex_grid.delete()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        set_outliner_filters("ALL")
        bpy.ops.hex_grid.create()
        set_outliner_filters("ALL")
        save_and_open("without_filter.blend")
        self.assertEqual(outliner_filters(), {"ALL"})
        bpy.ops.hex_grid.delete()
        set_outliner_filters("SELECTABLE")
        save_and_open("without_grid.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})

    # ---- Speed

    def test_speed(self):
        """Only prints the times, because they depend on the computer."""
        self.create(2)
        for size in (10, 58, 100):
            start = time.perf_counter()
            data().size = size
            update()
            resized = time.perf_counter()
            data().scale = 2 if data().scale == 1 else 1
            update()
            scaled = time.perf_counter()
            for color in range(10):
                grid.paint(bpy.context.scene, np.arange(19), color % 2 + 1)
                update()
            painted = time.perf_counter()
            print(
                f"\n  size {size}, {cells.cell_count(size)} cells: "
                f"resize {(resized - start) * 1e3:.0f} ms, scale {(scaled - resized) * 1e3:.0f} ms, "
                f"paint 19 cells {(painted - scaled) * 1e2:.1f} ms",
                end="",
            )
        print()


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(GridTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
