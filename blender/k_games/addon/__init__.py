"""k-games: draw a flat picture with layers.

    cells.py             The math of hex grids
    fills.py             The math of overlapping shapes
    data.py              What's stored in the scene
    layers.py            What the buttons and tools do with it
    hexes.py             What hex layers look like
    vector.py            What vector layers look like
    track.py             What track layers look like
    objects.py           The Blender objects that vector and track layers are made of
    splines.py           Turns Blender's curves into points
    nurbs.py             The math of NURBS curves
    barriers.py          The math of track barriers
    picture.py           Shows the layers with a Grease Pencil object, and repairs it
    repairs.py           Helps with repairing
    export.py            Puts the picture into glTF files
    ui.py                The tab in the sidebar
    paint.py             The Hex Paint tool
    shape_tool.py        The Shape Select tool, and the buttons for shapes
    grid_highlight.py    The lines around all cells
"""

from . import data, export, grid_highlight, objects, paint, picture, shape_tool, ui

# Blender's glTF exporter looks for these here.
from .export import glTF2_post_export_callback, glTF2_pre_export_callback, glTF2ExportUserExtension

MODULES = (data, ui, paint, shape_tool, grid_highlight, objects, picture, export)


def register():
    for module in MODULES:
        module.register()


def unregister():
    for module in reversed(MODULES):
        module.unregister()
