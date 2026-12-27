"""Tests layers, their colors, and protecting the picture, without a window."""

import os
import sys
import tempfile
import time
import unittest
import unittest.mock

import bpy
import numpy as np
from bl_ext.user_default.k_games import cells, layers, picture

EMPTY = -1


def data():
    return bpy.context.scene.k_games


def layer(place=None):
    return data().active_layer if place is None else data().layers[place]


def update():
    """Blender does this by itself after every step of the user."""
    bpy.context.view_layer.update()


def add(size=None):
    bpy.ops.k_games.add_layer(type="HEX")
    if size:
        layer().size = size
    update()


def colors(place=None):
    return layer(place).read_cells()


def set_random_colors(place=None, seed=1):
    wanted = np.random.default_rng(seed).integers(EMPTY, len(data().palette), len(colors(place)))
    layers.set_cells(bpy.context.scene, layer(place), wanted)
    return wanted


def names():
    return [layer.name for layer in data().layers]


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


def read(drawing, name, count, kind, prop="value"):
    values = np.zeros(count, kind)
    drawing.attributes[name].data.foreach_get(prop, values)
    return values


class LayersTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        bpy.ops.ed.undo_push(message="Start")

    def assert_picture_is_right(self, name_end=""):
        """Compares what Blender shows with what the scene says. Names end with a number if another scene has them."""
        shown = data().object
        self.assertIn(shown, bpy.context.view_layer.objects[:])
        self.assertEqual(shown.users_collection, (bpy.context.scene.collection,))
        self.assertTrue(shown.hide_select)
        self.assertTrue(shown.visible_get())
        self.assertEqual(shown.matrix_world, shown.matrix_world.Identity(4))
        self.assertEqual((len(shown.modifiers), len(shown.constraints)), (0, 0))
        self.assertEqual(shown.data, data().grease_pencil)
        self.assertEqual(shown.data.stroke_depth_order, "2D")
        self.assertEqual(shown.data.materials[:], [color.material for color in data().palette])
        self.assertEqual([slot.material for slot in shown.material_slots], shown.data.materials[:])
        for number, color in enumerate(data().palette, 1):
            self.assertEqual(color.material.name, f".k-games {number}{name_end}")
            self.assertTrue(picture.is_unlit(color.material, color.rgb))
            style = color.material.grease_pencil
            self.assertEqual((style.show_fill, style.show_stroke, style.fill_style), (True, False, "SOLID"))
            np.testing.assert_allclose(style.fill_color, picture.linear_rgba(color.rgb), atol=1e-6)

        self.assertEqual(len(shown.data.layers), len(data().layers))
        for wanted, drawn in zip(reversed(data().layers), shown.data.layers):
            self.assertEqual(drawn.hide, not wanted.visible)
            self.assertEqual((drawn.opacity, drawn.use_lights, drawn.blend_mode), (1, False, "REGULAR"))
            self.assertEqual(len(drawn.frames), 1)
            drawing = drawn.frames[0].drawing
            shown_colors = wanted.read_cells()[: cells.cell_count(wanted.size)]
            painted = np.nonzero(shown_colors >= 0)[0]
            self.assertEqual(len(drawing.strokes), len(painted))
            if not len(painted):
                continue
            corners = cells.corner_points(wanted.size)[painted] * wanted.scale
            positions = read(drawing, "position", len(painted) * 18, np.float32, "vector").reshape(-1, 6, 3)
            np.testing.assert_array_equal(positions[..., :2], corners.astype(np.float32))
            np.testing.assert_array_equal(positions[..., 2], 0)
            np.testing.assert_array_equal(read(drawing, "radius", len(painted) * 6, np.float32), 0)
            np.testing.assert_array_equal(read(drawing, "material_index", len(painted), np.int32), shown_colors[painted])
            np.testing.assert_array_equal(read(drawing, "fill_id", len(painted), np.int32), np.arange(len(painted)) + 1)
            self.assertTrue(read(drawing, "cyclic", len(painted), bool).all())

    # ---- Layers

    def test_nothing_happens_without_layers(self):
        bpy.context.scene.objects["Cube"].location.x = 1
        update()
        self.assertFalse(data().exists)
        self.assertEqual(len(bpy.data.objects), 3)
        self.assertEqual(bpy.context.scene.view_settings.view_transform, "AgX")
        for name in ("remove_layer", "duplicate_layer", "move_layer", "add_color", "remove_color"):
            self.assertFalse(getattr(bpy.ops.k_games, name).poll(), name)

    def test_a_new_layer_is_empty(self):
        add()
        self.assertEqual((names(), layer().size, layer().scale), (["Hex Layer"], 10, 1))
        self.assertEqual(set(colors()), {EMPTY})
        self.assertEqual(len(data().palette), 4)
        self.assert_picture_is_right()
        layers.paint(bpy.context.scene, layer(), np.array([0, 5]), 2)
        update()
        self.assertEqual(len(data().grease_pencil.layers[0].frames[0].drawing.strokes), 2)
        self.assert_picture_is_right()

    def test_new_layers_go_above_the_active_one(self):
        add(3)
        add(4)
        self.assertEqual((names(), data().active), (["Hex Layer 2", "Hex Layer"], 0))
        data().active = 1
        add(5)
        self.assertEqual((names(), data().active), (["Hex Layer 2", "Hex Layer 3", "Hex Layer"], 1))
        self.assertEqual([layer.size for layer in data().layers], [4, 5, 3])
        for place in range(3):
            set_random_colors(place, seed=place)
        self.assert_picture_is_right()

    def test_moving_layers(self):
        for size in (3, 4, 5):
            add(size)
            set_random_colors(seed=size)
        bpy.ops.k_games.move_layer(step=1)
        self.assertEqual(([layer.size for layer in data().layers], data().active), ([4, 5, 3], 1))
        self.assert_picture_is_right()
        bpy.ops.k_games.move_layer(step=1)
        bpy.ops.k_games.move_layer(step=1)
        self.assertEqual(([layer.size for layer in data().layers], data().active), ([4, 3, 5], 2))
        bpy.ops.k_games.move_layer(step=-1)
        self.assertEqual(([layer.size for layer in data().layers], data().active), ([4, 5, 3], 1))
        self.assert_picture_is_right()

    def test_duplicate(self):
        add(4)
        layer().scale = 2
        wanted = set_random_colors()
        bpy.ops.k_games.duplicate_layer()
        self.assertEqual((names(), data().active), (["Hex Layer 2", "Hex Layer"], 0))
        np.testing.assert_array_equal(colors(0), wanted)
        self.assertEqual((layer().size, layer().scale), (4, 2))
        layers.paint(bpy.context.scene, layer(), np.arange(5), 3)
        np.testing.assert_array_equal(colors(1), wanted)
        update()
        self.assert_picture_is_right()

    def test_hidden_layers(self):
        add(3)
        set_random_colors()
        layer().visible = False
        update()
        self.assertTrue(data().grease_pencil.layers[0].hide)
        self.assert_picture_is_right()
        layer().visible = True
        self.assert_picture_is_right()

    def test_removing_all_layers_leaves_only_the_palette(self):
        kinds = ("objects", "grease_pencils", "materials", "meshes")
        before = {name: len(getattr(bpy.data, name)) for name in kinds}
        add()
        add()
        set_random_colors()
        data().palette[1].rgb = (1, 2, 3)
        bpy.ops.k_games.remove_layer()
        self.assertEqual((names(), data().active), (["Hex Layer"], 0))
        self.assert_picture_is_right()
        bpy.ops.k_games.remove_layer()
        update()
        self.assertEqual({name: len(getattr(bpy.data, name)) for name in kinds}, before)
        self.assertFalse(data().exists)
        add()
        self.assertEqual(tuple(data().palette[1].rgb), (1, 2, 3))
        self.assertEqual(set(colors()), {EMPTY})
        self.assert_picture_is_right()

    def test_remove_and_undo(self):
        add(4)
        layer().scale = 3
        wanted = set_random_colors()
        bpy.ops.ed.undo_push(message="Paint")
        bpy.ops.k_games.remove_layer()
        bpy.ops.ed.undo_push(message="Remove")
        bpy.ops.ed.undo()
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_picture_is_right()

    # ---- Cells

    def test_shrinking_keeps_hidden_colors(self):
        add(12)
        wanted = set_random_colors()
        layer().size = 3
        self.assert_picture_is_right()
        layers.paint(bpy.context.scene, layer(), np.array([0]), 3)
        wanted[0] = 3
        layer().size = 12
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_picture_is_right()

    def test_size_has_limits(self):
        add()
        layer().size = 0
        self.assertEqual(layer().size, 1)
        self.assert_picture_is_right()
        layer().size = 100000
        self.assertEqual(layer().size, 200)
        layers.set_cells(bpy.context.scene, layer(), np.zeros(119401, int))
        self.assertEqual(len(data().grease_pencil.layers[0].frames[0].drawing.strokes), 119401)

    def test_scale(self):
        add(6)
        wanted = set_random_colors()
        for scale in (2, 0.1, 37.5, 1000):
            layer().scale = scale
            np.testing.assert_array_equal(colors(), wanted)
            self.assert_picture_is_right()
        layer().scale = 0
        self.assertAlmostEqual(layer().scale, 0.001)
        self.assert_picture_is_right()

    def test_erasing(self):
        add(3)
        layers.paint(bpy.context.scene, layer(), np.arange(19), 1)
        self.assertTrue(layers.paint(bpy.context.scene, layer(), np.arange(7), EMPTY))
        self.assertFalse(layers.paint(bpy.context.scene, layer(), np.arange(7), EMPTY))
        update()
        self.assertEqual(len(data().grease_pencil.layers[0].frames[0].drawing.strokes), 12)
        self.assert_picture_is_right()
        layers.paint(bpy.context.scene, layer(), np.arange(19), EMPTY)
        update()
        self.assert_picture_is_right()

    # ---- Undo and files

    def test_undo_and_redo(self):
        states = []

        def state():
            every = [(layer.name, layer.size, layer.scale, layer.visible, layer.cells) for layer in data().layers]
            return data().active, every, [tuple(color.rgb) for color in data().palette]

        def push(name):
            update()
            bpy.ops.ed.undo_push(message=name)
            states.append(state())

        add(5)
        push("Create")
        set_random_colors()
        push("Paint")
        layer().size = 2
        push("Shrink")
        add(4)
        push("Add")
        set_random_colors(seed=2)
        layer().scale = 2.5
        push("Scale")
        layers.move(bpy.context.scene, 1)
        push("Move")
        layers.paint(bpy.context.scene, layer(), np.array([0, 1]), 2)
        push("Paint again")
        data().palette[2].hex = "#C81E5A"
        push("Color")
        layer(1).visible = False
        push("Hide")
        layers.remove(bpy.context.scene)
        push("Remove")
        steps = [(bpy.ops.ed.undo, wanted) for wanted in reversed(states[:-1])]
        steps += [(bpy.ops.ed.redo, wanted) for wanted in states[1:]]
        for step, wanted in steps:
            step()
            self.assertEqual(state(), wanted)
            self.assert_picture_is_right()

    def test_save_and_open_while_shrunk(self):
        add(9)
        wanted = set_random_colors()
        layer().size = 2
        layer().scale = 2
        add(3)
        path = os.path.join(tempfile.gettempdir(), "saved.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.read_homefile(use_factory_startup=True)
        bpy.ops.wm.open_mainfile(filepath=path)
        self.assertEqual((names(), layer(1).scale), (["Hex Layer 2", "Hex Layer"], 2))
        layer(1).size = 9
        np.testing.assert_array_equal(colors(1), wanted)
        self.assert_picture_is_right()

    # ---- Colors

    def test_ways_to_set_a_color(self):
        add()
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
        self.assert_picture_is_right()

    def test_adding_and_removing_colors(self):
        add(3)
        add(6)
        self.assertEqual(layers.add_color(bpy.context.scene), 4)
        wanted = [set_random_colors(place, seed=place) for place in (0, 1)]
        rgb = [tuple(color.rgb) for color in data().palette]
        self.assertEqual(len(set(rgb)), 5)
        layer().size = 2
        layers.remove_color(bpy.context.scene, 2)
        layer().size = 6
        for place in (0, 1):
            after = [{2: 0, 3: 2, 4: 3}.get(color, color) for color in wanted[place]]
            np.testing.assert_array_equal(colors(place), after)
        self.assertEqual([tuple(color.rgb) for color in data().palette], rgb[:2] + rgb[3:])
        self.assert_picture_is_right()
        layers.remove_color(bpy.context.scene, 0)
        self.assert_picture_is_right()
        while bpy.ops.k_games.remove_color.poll():
            bpy.ops.k_games.remove_color()
        self.assertEqual(len(data().palette), 1)
        self.assert_picture_is_right()
        while bpy.ops.k_games.add_color.poll():
            bpy.ops.k_games.add_color()
        self.assertEqual(len(data().palette), 254)
        layers.paint(bpy.context.scene, layer(), np.array([3]), 253)
        self.assertEqual(colors()[3], 253)
        self.assert_picture_is_right()

    def test_color_settings(self):
        add()
        scene = bpy.context.scene
        self.assertEqual(picture.wrong_color_settings(scene), [])
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.exposure = 1
        scene.render.dither_intensity = 1
        self.assertEqual(picture.wrong_color_settings(scene), ["View Transform", "Exposure", "Dither"])
        bpy.ops.k_games.fix_color_settings()
        self.assertEqual(picture.wrong_color_settings(scene), [])

    # ---- Protection

    def test_other_objects_can_be_deleted_without_the_picture(self):
        add()
        bpy.ops.object.select_all(action="SELECT")
        self.assertEqual(len(bpy.context.selected_objects), 3)
        bpy.ops.object.delete()
        update()
        self.assertEqual(bpy.context.scene.objects[:], [data().object])
        self.assert_picture_is_right()

    def test_repairs_everything(self):
        add(3)
        layer().scale = 2
        set_random_colors()
        add(2)
        set_random_colors()
        other = bpy.data.materials.new("Other")

        def shown():
            return data().object

        def drawn():
            return data().grease_pencil.layers[0]

        def drawing():
            return drawn().frames[0].drawing

        def material():
            return data().palette[1].material

        def node(kind):
            return next(node for node in material().node_tree.nodes if node.type == kind)

        def change_drawing(name, values, prop="value"):
            drawing().attributes[name].data.foreach_set(prop, values)
            drawing().tag_positions_changed()
            data().grease_pencil.update_tag()

        def delete_stroke():
            drawing().remove_strokes(indices=(1,))
            data().grease_pencil.update_tag()

        def add_drawn(collection):
            collection.new("Other")
            data().grease_pencil.update_tag()

        def animate():
            shown().location.x = 5
            shown().keyframe_insert("location", frame=1)

        def move_to_excluded_collection():
            collection = bpy.data.collections.new("Excluded")
            bpy.context.scene.collection.children.link(collection)
            collection.objects.link(shown())
            bpy.context.scene.collection.objects.unlink(shown())
            bpy.context.view_layer.layer_collection.children["Excluded"].exclude = True

        def link_slot_to_object():
            slot = shown().material_slots[1]
            slot.link = "OBJECT"
            slot.material = other

        def edit_mode():
            # Without this, the picture stops being the active object before the mode can change.
            with picture.writing():
                bpy.context.view_layer.objects.active = shown()
                bpy.ops.object.mode_set(mode="EDIT")
            update()
            # This runs by itself when there's a window.
            picture._leave_mode()
            self.assertEqual(shown().mode, "OBJECT")

        strokes = len(drawing().strokes)
        changes = {
            "move": lambda: setattr(shown(), "location", (1, 2, 3)),
            "rotate": lambda: setattr(shown(), "rotation_euler", (1, 0, 0)),
            "scale": lambda: setattr(shown(), "scale", (2, 2, 2)),
            "make selectable": lambda: setattr(shown(), "hide_select", False),
            "hide": lambda: shown().hide_set(True),
            "hide from renders": lambda: setattr(shown(), "hide_render", True),
            "rename": lambda: setattr(shown(), "name", "Something"),
            "parent": lambda: setattr(shown(), "parent", bpy.data.objects["Cube"]),
            "modifier": lambda: shown().modifiers.new("Modifier", "GREASE_PENCIL_NOISE"),
            "constraint": lambda: shown().constraints.new("COPY_LOCATION"),
            "animate": animate,
            "move points": lambda: change_drawing("position", np.ones(strokes * 18, np.float32), "vector"),
            "change colors": lambda: change_drawing("material_index", np.full(strokes, 3, np.int32)),
            "thicker strokes": lambda: change_drawing("radius", np.ones(strokes * 6, np.float32)),
            "open strokes": lambda: change_drawing("cyclic", np.zeros(strokes, bool)),
            "delete a stroke": delete_stroke,
            "add a frame": lambda: drawn().frames.new(5),
            "other draw order": lambda: setattr(data().grease_pencil, "stroke_depth_order", "3D"),
            "hide a drawn layer": lambda: setattr(drawn(), "hide", True),
            "move a drawn layer": lambda: setattr(drawn(), "translation", (1, 0, 0)),
            "delete a drawn layer": lambda: data().grease_pencil.layers.remove(drawn()),
            "add a drawn layer": lambda: add_drawn(data().grease_pencil.layers),
            "group drawn layers": lambda: add_drawn(data().grease_pencil.layer_groups),
            "other data": lambda: setattr(shown(), "data", bpy.data.grease_pencils.new("Other")),
            "edit mode": edit_mode,
            "unlink": lambda: bpy.context.scene.collection.objects.unlink(shown()),
            "move to an excluded collection": move_to_excluded_collection,
            "delete the object": lambda: bpy.data.objects.remove(shown()),
            "delete the data": lambda: bpy.data.grease_pencils.remove(shown().data),
            "material: fill color": lambda: setattr(material().grease_pencil, "fill_color", (0, 1, 0, 1)),
            "material: show strokes": lambda: setattr(material().grease_pencil, "show_stroke", True),
            "material: color": lambda: setattr(node("EMISSION").inputs["Color"], "default_value", (0, 1, 0, 1)),
            "material: strength": lambda: setattr(node("EMISSION").inputs["Strength"], "default_value", 2),
            "material: remove a node": lambda: material().node_tree.nodes.remove(node("EMISSION")),
            "material: add a node": lambda: material().node_tree.nodes.new("ShaderNodeBsdfPrincipled"),
            "material: mute a node": lambda: setattr(node("EMISSION"), "mute", True),
            "material: remove links": lambda: material().node_tree.links.clear(),
            "material: rename": lambda: setattr(material(), "name", "Something"),
            "material: delete": lambda: bpy.data.materials.remove(material()),
            "material: replace": lambda: data().grease_pencil.materials.__setitem__(1, other),
            "material: clear": lambda: data().grease_pencil.materials.clear(),
            "material: link a slot to the object": link_slot_to_object,
        }
        for name, change in changes.items():
            with self.subTest(name):
                change()
                update()
                update()
                self.assert_picture_is_right()
        self.assertIn("Cube", bpy.context.scene.objects)

    def test_linked_picture_with_the_same_name(self):
        add(2)
        path = os.path.join(tempfile.gettempdir(), "library.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        self.setUp()
        add(3)
        with bpy.data.libraries.load(path, link=True) as (_source, target):
            target.objects = ["k-games"]
        # In this order, looking for the name finds the linked one.
        objects = bpy.context.scene.collection.objects
        objects.unlink(data().object)
        objects.link(target.objects[0])
        update()
        self.assertIsNotNone(objects[0].library)
        picture.repair(bpy.context.scene)
        self.assert_picture_is_right()

    def test_settings_cannot_be_animated(self):
        add()
        paths = ["active", "palette[0].rgb", "palette[0].swatch", "palette[0].hex"]
        paths += ["layers[0]." + name for name in ("size", "scale", "visible", "locked")]
        for path in paths:
            with self.subTest(path), self.assertRaisesRegex(TypeError, "not animatable"):
                bpy.context.scene.keyframe_insert("k_games." + path)

    def test_buttons_only_work_in_object_mode(self):
        add()
        bpy.context.view_layer.objects.active = bpy.data.objects["Cube"]
        buttons = ("add_layer", "remove_layer", "duplicate_layer", "move_layer")
        buttons += ("fix_color_settings", "add_color", "remove_color")
        for mode, is_on in (("SCULPT", False), ("EDIT", False), ("OBJECT", True)):
            bpy.ops.object.mode_set(mode=mode)
            for name in buttons:
                self.assertEqual(getattr(bpy.ops.k_games, name).poll(), is_on, f"{name} in {mode}")

    def test_painting_does_not_compare_the_whole_picture(self):
        add(3)
        add(4)
        for place in (0, 1):
            layers.paint(bpy.context.scene, layer(place), np.arange(19), 0)
        update()
        update()
        with unittest.mock.patch.object(picture, "_write_drawing", wraps=picture._write_drawing) as write:
            for color in (1, 2, 1):
                layers.paint(bpy.context.scene, layer(), np.arange(7), color)
                update()
            self.assertEqual(write.call_count, 3)
            bpy.data.objects["Cube"].location.x += 1
            update()
            self.assertEqual(write.call_count, 3)
            # But a change by something else gets noticed.
            drawing = data().grease_pencil.layers[0].frames[0].drawing
            drawing.attributes["material_index"].data.foreach_set("value", np.full(19, 3, np.int32))
            data().grease_pencil.update_tag()
            update()
            self.assertGreater(write.call_count, 3)
        update()
        self.assert_picture_is_right()

    def test_never_becomes_the_active_object(self):
        add()
        bpy.context.view_layer.objects.active = data().object
        update()
        self.assertIsNone(bpy.context.view_layer.objects.active)

    # ---- Several scenes

    def test_two_scenes_do_not_disturb_each_other(self):
        add(3)
        first = bpy.context.scene
        wanted = set_random_colors()
        bpy.ops.scene.new(type="NEW")
        add(4)
        self.assertNotEqual(first.k_games.object, data().object)
        for _ in range(3):
            update()
        bpy.context.window.scene = first
        update()
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_picture_is_right()

    def test_copied_scenes_have_their_own_pictures(self):
        for kind in ("EMPTY", "LINK_COPY", "FULL_COPY"):
            with self.subTest(kind):
                self.setUp()
                add(3)
                add(3)
                first = bpy.context.scene
                wanted = set_random_colors()
                rgb = [tuple(color.rgb) for color in data().palette]
                bpy.ops.scene.new(type=kind)
                # This runs by itself when there's a window.
                picture._repair_all()
                second = bpy.context.scene
                np.testing.assert_array_equal(colors(), wanted)
                self.assert_picture_is_right(name_end=".001")
                self.assertNotIn(first.k_games.object, second.objects[:])

                layer().size = 4
                data().palette[1].rgb = (1, 2, 3)
                layers.paint(second, layer(), np.arange(7), 1)
                update()
                self.assert_picture_is_right(name_end=".001")
                bpy.context.window.scene = first
                update()
                self.assertEqual([tuple(color.rgb) for color in data().palette], rgb)
                np.testing.assert_array_equal(colors(), wanted)
                self.assert_picture_is_right()

                bpy.context.window.scene = second
                bpy.ops.k_games.remove_layer()
                bpy.ops.k_games.remove_layer()
                bpy.context.window.scene = first
                update()
                self.assert_picture_is_right()

    def test_turning_the_add_on_off_and_on(self):
        add(4)
        wanted = set_random_colors()
        name = "bl_ext.user_default.k_games"
        bpy.ops.preferences.addon_disable(module=name)
        self.assertFalse(hasattr(bpy.types.Scene, "k_games"))
        self.assertEqual(outliner_filters(), {"ALL"})
        strokes = bpy.data.objects["k-games"].data.layers[0].frames[0].drawing.strokes
        self.assertEqual(len(strokes), (wanted >= 0).sum())
        bpy.data.objects["k-games"].location.x = 1
        path = os.path.join(tempfile.gettempdir(), "without_add_on.blend")
        bpy.ops.wm.save_as_mainfile(filepath=path)
        bpy.ops.wm.open_mainfile(filepath=path)
        bpy.ops.preferences.addon_enable(module=name)
        # This runs by itself when there's a window.
        picture._check_open_file()
        np.testing.assert_array_equal(colors(), wanted)
        self.assert_picture_is_right()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})

    # ---- Outliner

    def test_outliner_filter_is_on_while_there_are_layers(self):
        self.assertEqual(outliner_filters(), {"ALL"})
        add()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        bpy.ops.ed.undo_push(message="Create")
        bpy.ops.ed.undo()
        self.assertEqual(outliner_filters(), {"ALL"})
        bpy.ops.ed.redo()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        save_and_open("filtered.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        bpy.ops.k_games.remove_layer()
        self.assertEqual(outliner_filters(), {"ALL"})

    def test_outliner_filter_of_the_user_stays(self):
        set_outliner_filters("SELECTABLE")
        save_and_open("without_layers.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        add()
        bpy.ops.k_games.remove_layer()
        self.assertEqual(outliner_filters(), {"SELECTABLE"})
        set_outliner_filters("ALL")
        add()
        set_outliner_filters("ALL")
        save_and_open("without_filter.blend")
        self.assertEqual(outliner_filters(), {"ALL"})
        bpy.ops.k_games.remove_layer()
        set_outliner_filters("SELECTABLE")
        save_and_open("without_layers.blend")
        self.assertEqual(outliner_filters(), {"SELECTABLE"})

    # ---- Speed

    def test_speed(self):
        """Only prints the times, because they depend on the computer. They don't include drawing."""
        add(2)
        for size in (10, 58, 100, 200):
            layer().size = size
            layers.set_cells(bpy.context.scene, layer(), np.zeros(cells.cell_count(size), int))
            update()
            times = []
            for change in (
                lambda i: setattr(layer(), "scale", 1 + i % 2),
                lambda i: layers.paint(bpy.context.scene, layer(), np.arange(19), i % 2 + 1),
                lambda i: layers.paint(bpy.context.scene, layer(), np.arange(19), i % 2 - 1),
            ):
                start = time.perf_counter()
                for i in range(6):
                    change(i)
                    update()
                times.append((time.perf_counter() - start) / 6 * 1e3)
            print(
                f"\n  size {size}, {cells.cell_count(size)} cells: "
                f"scale {times[0]:.0f} ms, paint 19 cells {times[1]:.1f} ms, erase 19 cells {times[2]:.1f} ms",
                end="",
            )
        print()


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(LayersTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
