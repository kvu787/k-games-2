"""What hex layers look like."""

import numpy as np

from . import cells
from .fills import Fills


def key(layer):
    return layer.size, layer.scale, layer.cells


def fills(layer):
    """Every cell that isn't empty, as an area of its own. So painting only has to change the colors."""
    colors = _visible_cells(layer)
    painted = np.nonzero(colors >= 0)[0]
    return Fills(
        cells.corner_points(layer.size)[painted].reshape(-1, 2) * layer.scale,
        np.full(len(painted), 6, np.int32),
        np.arange(len(painted), dtype=np.int32),
        colors[painted],
    )


def outlines(layer):
    """All cells of the same color as one area, because that takes far fewer triangles."""
    return cells.color_outlines(_visible_cells(layer), layer.size, layer.scale)


def _visible_cells(layer):
    return layer.read_cells()[: cells.cell_count(layer.size)]
