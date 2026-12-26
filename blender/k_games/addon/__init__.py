"""k-games: draw a flat picture with layers.

    cells.py             The math of hex grids
    fills.py             The math of overlapping shapes
    data.py              What's stored in the scene
    layers.py            What the buttons and tools do with it
    hexes.py             What hex layers look like
    picture.py           Shows the layers with a Grease Pencil object, and repairs it
    ui.py                The tab in the sidebar
    paint.py             The Hex Paint tool
    grid_highlight.py    The lines around all cells
"""

from . import data, grid_highlight, paint, picture, ui

MODULES = (data, ui, paint, grid_highlight, picture)


def register():
    for module in MODULES:
        module.register()


def unregister():
    for module in reversed(MODULES):
        module.unregister()
