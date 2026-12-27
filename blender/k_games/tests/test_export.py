"""Tests that glTF files and renders look like the layers, and have exactly the colors of the palette."""

import json
import os
import struct
import sys
import tempfile
import unittest

import bpy
import numpy as np
from bl_ext.user_default.k_games import cells, export, layers

PALETTE = ((200, 30, 90), (12, 180, 240), (255, 255, 255), (128, 128, 128), (255, 128, 0), (3, 5, 9))
SIZE = 4
COUNT = cells.cell_count(SIZE)
PATH = os.path.join(tempfile.gettempdir(), "exported.glb")


def to_srgb(channel):
    return round(255 * (12.92 * channel if channel <= 0.0031308 else 1.055 * channel ** (1 / 2.4) - 0.055))


def write_file(**options):
    """Exports and returns the JSON and binary parts of the file."""
    # The exporter only logs it if something in the add-on fails.
    with unittest.TestCase().assertNoLogs("glTFImporter_errors"):
        bpy.ops.export_scene.gltf(filepath=PATH, export_format="GLB", **options)
    with open(PATH, "rb") as file:
        content = file.read()
    length = struct.unpack("<I", content[12:16])[0]
    return json.loads(content[20 : 20 + length]), content[20 + length + 8 :]


def node_names(**options):
    return sorted(node["name"] for node in write_file(**options)[0].get("nodes", ()))


class ExportTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        self.scene = bpy.context.scene
        bpy.ops.k_games.add_layer(type="HEX")
        self.data = self.scene.k_games
        while len(self.data.palette) < len(PALETTE):
            layers.add_color(self.scene)
        for color, rgb in zip(self.data.palette, PALETTE):
            color.rgb = rgb
        # Hidden cells have to stay out of the file.
        self.data.active_layer.size = SIZE + 3
        layers.set_cells(self.scene, self.data.active_layer, np.arange(cells.cell_count(SIZE + 3)) % len(PALETTE))
        self.data.active_layer.size = SIZE
        self.kinds = {name: len(getattr(bpy.data, name)) for name in ("meshes", "objects", "materials")}

    def add_layer(self, size, scale, colors):
        bpy.ops.k_games.add_layer(type="HEX")
        layer = self.data.active_layer
        layer.size, layer.scale = size, scale
        layers.set_cells(self.scene, layer, colors)

    def triangles(self, gltf, binary, name="k-games"):
        """The corners (triangles, 3, 2) and RGB colors of the picture in a file."""

        def read(index, width):
            accessor = gltf["accessors"][index]
            view = gltf["bufferViews"][accessor["bufferView"]]
            kind = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}[accessor["componentType"]]
            start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
            return np.frombuffer(binary, kind, accessor["count"] * width, start).reshape(-1, width)

        node = next(node for node in gltf["nodes"] if node["name"] == name)
        self.assertEqual(set(node), {"name", "mesh"})
        self.assertEqual(gltf["meshes"][node["mesh"]]["name"], name)
        corners, colors = [], []
        for primitive in gltf["meshes"][node["mesh"]]["primitives"]:
            self.assertEqual(primitive.get("mode", 4), 4)
            self.assertEqual(set(primitive["attributes"]), {"POSITION", "NORMAL"})
            np.testing.assert_array_equal(read(primitive["attributes"]["NORMAL"], 3)[:, 1], 1)
            material = gltf["materials"][primitive["material"]]
            self.assertIn("KHR_materials_unlit", material["extensions"])
            self.assertEqual(material.get("alphaMode", "OPAQUE"), "OPAQUE")
            factor = material["pbrMetallicRoughness"].get("baseColorFactor", (1, 1, 1, 1))
            self.assertEqual(factor[3], 1)
            positions = read(primitive["attributes"]["POSITION"], 3)[read(primitive["indices"], 1).ravel()]
            np.testing.assert_array_equal(positions[:, 1], 0)
            corners.append(np.stack([positions[:, 0], -positions[:, 2]], 1).reshape(-1, 3, 2).astype(float))
            colors += [tuple(to_srgb(channel) for channel in factor[:3])] * len(corners[-1])
        return np.concatenate(corners), colors

    def assert_file_is_right(self, gltf, binary):
        """Compares random places in the file with what the layers have there."""
        corners, colors = self.triangles(gltf, binary)
        start, end = corners, np.roll(corners, -1, 1)
        reach = np.abs(corners).max() * 1.1
        places = np.random.default_rng(1).uniform(-reach, reach, (4000, 2))
        side = end - start
        offset = places[:, None, None] - start
        hits = (side[..., 0] * offset[..., 1] - side[..., 1] * offset[..., 0] > 0).all(-1)
        self.assertLessEqual(hits.sum(1).max(), 1, "triangles overlap")
        for (x, y), hit in zip(places, hits):
            wanted = None
            for layer in self.data.layers:
                if layer.visible and wanted is None:
                    numbers = cells.numbers_inside(cells.cell_at(x / layer.scale, y / layer.scale), layer.size)
                    color = layer.read_cells()[numbers[0]] if len(numbers) else -1
                    wanted = PALETTE[color] if color >= 0 else None
            self.assertEqual(colors[np.argmax(hit)] if hit.any() else None, wanted)

    def assert_nothing_is_left(self):
        self.assertEqual({name: len(getattr(bpy.data, name)) for name in self.kinds}, self.kinds)

    def test_one_layer(self):
        gltf, binary = write_file()
        self.assert_file_is_right(gltf, binary)
        corners, _colors = self.triangles(gltf, binary)
        # Six corners need four triangles, and here, no two neighbors have the same color.
        self.assertEqual(len(corners), 4 * COUNT)
        self.assertEqual(node_names(), ["Cube", "k-games"])
        self.assert_nothing_is_left()

    def test_several_layers_become_one_mesh(self):
        self.data.active_layer.scale = 2
        colors = np.random.default_rng(2).integers(-1, 3, cells.cell_count(7))
        self.add_layer(7, 0.7, colors)
        self.add_layer(3, 1.3, np.where(np.arange(cells.cell_count(3)) % 2, 4, -1))
        self.kinds["objects"] = len(bpy.data.objects)
        self.assert_file_is_right(*write_file())
        self.data.layers[1].visible = False
        self.assert_file_is_right(*write_file())
        self.assert_nothing_is_left()

    def test_empty_pictures_stay_out(self):
        for layer in self.data.layers:
            layer.visible = False
        self.assertEqual(node_names(), ["Cube"])
        self.data.layers[0].visible = True
        layers.set_cells(self.scene, self.data.layers[0], np.full(COUNT, -1))
        self.assertEqual(node_names(), ["Cube"])

    def test_other_options(self):
        bpy.ops.object.select_all(action="SELECT")
        self.assertEqual(node_names(use_selection=True), ["Cube"])
        self.assertEqual(node_names(use_visible=True, use_renderable=True), ["Cube", "k-games"])
        gltf, _binary = write_file(export_extras=True)
        self.assertNotIn("extras", gltf["scenes"][0])
        self.assertTrue(all("extras" not in node for node in gltf["nodes"]))
        self.assert_file_is_right(*write_file(export_apply=True, export_yup=True, export_cameras=False))

    def test_several_scenes(self):
        bpy.ops.scene.new(type="NEW")
        bpy.ops.k_games.add_layer(type="HEX")
        second = bpy.context.scene
        self.assertEqual(node_names(use_active_scene=True), [])
        layers.set_cells(second, second.k_games.active_layer, np.zeros(cells.cell_count(10), int))
        self.assertEqual(node_names(use_active_scene=True), ["k-games.001"])
        self.assertEqual(node_names(), ["Cube", "k-games", "k-games.001"])

    def test_a_failed_export_leaves_nothing(self):
        # If the exporter fails, it never gets to the other function.
        export.glTF2_pre_export_callback({"gltf_active_scene": False})
        self.assertEqual(len(bpy.data.meshes), self.kinds["meshes"] + 1)
        self.assertTrue(bpy.app.timers.is_registered(export._clean_up))
        # The next export doesn't have two of them, even if the timer hasn't run yet.
        self.assertEqual(node_names(), ["Cube", "k-games"])
        self.assert_nothing_is_left()

    def test_import_gives_an_ordinary_mesh(self):
        write_file()
        bpy.ops.import_scene.gltf(filepath=PATH)
        imported = bpy.data.objects["k-games.001"]
        self.assertEqual(len(imported.data.polygons), 4 * COUNT)
        self.assertFalse(imported.hide_select)
        self.assertEqual(self.data.object.name, "k-games")

    def test_renders_have_exact_colors(self):
        bpy.data.objects.remove(bpy.data.objects["Cube"])
        self.add_layer(1, 1.5, np.array([4]))
        camera = self.scene.camera
        camera.data.type = "ORTHO"
        camera.data.ortho_scale = 14
        camera.location, camera.rotation_euler = (0, 0, 10), (0, 0, 0)
        self.scene.render.resolution_x = self.scene.render.resolution_y = 420
        path = os.path.join(tempfile.gettempdir(), "render.png")
        self.scene.render.filepath = path
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(path)
        image.colorspace_settings.name = "Non-Color"
        pixels = np.empty(420 * 420 * image.channels, np.float32)
        image.pixels.foreach_get(pixels)
        pixels = np.rint(pixels.reshape(420, 420, -1)[..., :3] * 255).astype(int)
        for number, (x, y) in enumerate(cells.middle_points(SIZE)):
            column, row = int(210 + x * 30), int(210 + y * 30)
            patch = pixels[row - 5 : row + 6, column - 5 : column + 6].reshape(-1, 3)
            color = PALETTE[number % len(PALETTE) if number else 4]
            np.testing.assert_array_equal(patch, np.tile(color, (len(patch), 1)))


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(ExportTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
