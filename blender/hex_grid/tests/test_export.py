"""Tests that glTF files and renders have exactly the colors of the palette."""

import json
import os
import struct
import sys
import tempfile
import unittest

import bpy
import numpy as np
from bl_ext.user_default.hex_grid import cells, grid

PALETTE = ((200, 30, 90), (12, 180, 240), (255, 255, 255), (128, 128, 128), (255, 128, 0), (3, 5, 9))
SIZE = 4
COUNT = cells.cell_count(SIZE)


def to_srgb(channel):
    return round(255 * (12.92 * channel if channel <= 0.0031308 else 1.055 * channel ** (1 / 2.4) - 0.055))


class ExportTest(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_homefile(use_factory_startup=True, use_empty=False)
        bpy.ops.hex_grid.create()
        self.data = bpy.context.scene.hex_grid
        # Hidden cells have to stay out of the file.
        self.data.size = SIZE + 3
        while len(self.data.palette) < len(PALETTE):
            grid.add_color(bpy.context.scene)
        for color, rgb in zip(self.data.palette, PALETTE):
            color.rgb = rgb
        grid.set_cells(bpy.context.scene, np.arange(cells.cell_count(SIZE + 3)) % len(PALETTE))
        self.data.size = SIZE
        bpy.context.view_layer.update()

    def export(self, **options):
        path = os.path.join(tempfile.gettempdir(), "exported.glb")
        bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", **options)
        with open(path, "rb") as file:
            content = file.read()
        length = struct.unpack("<I", content[12:16])[0]
        return json.loads(content[20 : 20 + length]), content[20 + length + 8 :]

    def positions(self, gltf, binary, primitive):
        """The positions of all corners of all triangles."""
        arrays = []
        for index, kind, width in ((primitive["attributes"]["POSITION"], None, 3), (primitive["indices"], None, 1)):
            accessor = gltf["accessors"][index]
            view = gltf["bufferViews"][accessor["bufferView"]]
            kind = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}[accessor["componentType"]]
            start = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
            arrays.append(np.frombuffer(binary, kind, accessor["count"] * width, start).reshape(-1, width))
        return arrays[0][arrays[1].ravel()].reshape(-1, 3, 3)

    def test_gltf_has_a_normal_mesh_with_exact_colors(self):
        gltf, binary = self.export()
        node = next(node for node in gltf["nodes"] if node["name"] == "HexGrid")
        self.assertEqual(set(node), {"name", "mesh"})
        middles = cells.mesh_arrays(SIZE)[0][:COUNT]
        seen = 0
        for primitive in gltf["meshes"][node["mesh"]]["primitives"]:
            self.assertEqual(primitive.get("mode", 4), 4)
            self.assertEqual(set(primitive["attributes"]), {"POSITION", "NORMAL"})
            material = gltf["materials"][primitive["material"]]
            self.assertIn("KHR_materials_unlit", material["extensions"])
            self.assertEqual(material.get("alphaMode", "OPAQUE"), "OPAQUE")
            factor = material["pbrMetallicRoughness"].get("baseColorFactor", (1, 1, 1, 1))
            self.assertEqual(factor[3], 1)
            rgb = tuple(to_srgb(channel) for channel in factor[:3])

            # Every triangle has to be in a cell of that color.
            triangles = self.positions(gltf, binary, primitive)
            np.testing.assert_array_equal(triangles[..., 1], 0)
            x, y = triangles[..., 0].mean(1), -triangles[..., 2].mean(1)
            cell = np.argmin((x[:, None] - middles[:, 0]) ** 2 + (y[:, None] - middles[:, 1]) ** 2, 1)
            self.assertEqual({PALETTE[i % len(PALETTE)] for i in cell}, {rgb})
            seen += len(triangles)
        self.assertEqual(seen, 6 * COUNT)

    def test_gltf_has_the_right_scale(self):
        self.data.scale = 2
        gltf, binary = self.export()
        node = next(node for node in gltf["nodes"] if node["name"] == "HexGrid")
        self.assertEqual(set(node), {"name", "mesh"})
        for primitive in gltf["meshes"][node["mesh"]]["primitives"]:
            triangles = self.positions(gltf, binary, primitive)
            # From the center to a corner is as far as from corner to corner, so all edges are 2 m long.
            np.testing.assert_allclose(np.linalg.norm(triangles - np.roll(triangles, 1, 1), axis=2), 2, rtol=1e-5)

    def test_gltf_with_other_options(self):
        def names(**options):
            return {node["name"] for node in self.export(**options)[0].get("nodes", ())}

        bpy.ops.object.select_all(action="SELECT")
        self.assertEqual(names(use_selection=True), {"Cube"})
        self.assertEqual(names(use_visible=True), {"Cube", "HexGrid"})
        bpy.ops.hex_grid.show_or_hide()
        self.assertEqual(names(), {"Cube", "HexGrid"})
        gltf, _binary = self.export(export_extras=True)
        self.assertNotIn("extras", gltf["scenes"][0])
        self.assertTrue(all("extras" not in node for node in gltf["nodes"]))

    def test_import_gives_an_ordinary_mesh(self):
        self.export()
        bpy.ops.import_scene.gltf(filepath=os.path.join(tempfile.gettempdir(), "exported.glb"))
        imported = bpy.data.objects["HexGrid.001"]
        self.assertEqual(len(imported.data.polygons), 6 * COUNT)
        self.assertFalse(imported.hide_select)
        self.assertEqual(self.data.object.name, "HexGrid")

    def test_renders_have_exact_colors(self):
        scene = bpy.context.scene
        bpy.data.objects.remove(bpy.data.objects["Cube"])
        camera = scene.camera
        camera.data.type = "ORTHO"
        camera.data.ortho_scale = 14
        camera.location, camera.rotation_euler = (0, 0, 10), (0, 0, 0)
        scene.render.resolution_x = scene.render.resolution_y = 420
        path = os.path.join(tempfile.gettempdir(), "render.png")
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(path)
        image.colorspace_settings.name = "Non-Color"
        pixels = np.empty(420 * 420 * image.channels, np.float32)
        image.pixels.foreach_get(pixels)
        pixels = np.rint(pixels.reshape(420, 420, -1)[..., :3] * 255).astype(int)
        for number, (x, y, _z) in enumerate(cells.mesh_arrays(SIZE)[0][:COUNT]):
            column, row = int(210 + x * 30), int(210 + y * 30)
            patch = pixels[row - 5 : row + 6, column - 5 : column + 6].reshape(-1, 3)
            np.testing.assert_array_equal(patch, np.tile(PALETTE[number % len(PALETTE)], (len(patch), 1)))


result = unittest.TextTestRunner(sys.stdout, verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(ExportTest))
print("ALL PASSED" if result.wasSuccessful() else "SOME FAILED")
sys.exit(not result.wasSuccessful())
