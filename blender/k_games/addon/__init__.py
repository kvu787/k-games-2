"""k-games: draw a flat picture with layers.

    cells.py             The math of hex grids
    fills.py             The math of overlapping shapes
    data.py              What's stored in the scene
    layers.py            What the buttons and tools do with it
    hexes.py             What hex layers look like
    picture.py           Shows the layers with a Grease Pencil object, and repairs it
    export.py            Puts the picture into glTF files
    ui.py                The tab in the sidebar
    paint.py             The Hex Paint tool
    grid_highlight.py    The lines around all cells
"""

from . import data, export, grid_highlight, paint, picture, ui

# Blender's glTF exporter looks for these here.
from .export import glTF2_post_export_callback, glTF2_pre_export_callback, glTF2ExportUserExtension

MODULES = (data, ui, paint, grid_highlight, picture, export)


def register():
    for module in MODULES:
        module.register()


def unregister():
    for module in reversed(MODULES):
        module.unregister()
