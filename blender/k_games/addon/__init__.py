"""k-games: make a flat hex grid and paint its cells.

    cells.py             The math of the grid
    fills.py             The math of overlapping shapes
    data.py              What's stored in the scene
    grid.py              Makes the object, mesh and materials from that, and repairs them
    ui.py                The tab in the sidebar
    paint.py             The Hex Paint tool
    grid_highlight.py    The lines around all cells
"""

from . import data, grid, grid_highlight, paint, ui

MODULES = (data, ui, paint, grid_highlight, grid)


def register():
    for module in MODULES:
        module.register()


def unregister():
    for module in reversed(MODULES):
        module.unregister()
