"""The grid highlight: lines around all cells, in every viewport that shows the grid.

A big grid has hundreds of thousands of edges, so the graphics card does the math that ribbons() in paint.py does for
the few edges of the cell highlight. That way, the edges only have to be sent to it when the size changes.
"""

import functools

import bpy
import gpu
import numpy as np
from gpu_extras.batch import batch_for_shader

from . import cells, data

# Turns each edge into a rectangle that has the thickness of the line. All lengths are in pixels.
VERTEX_SOURCE = """
void main()
{
    vec4 start = matrix * vec4(edge.xy, 0.0, 1.0);
    vec4 end = matrix * vec4(edge.zw, 0.0, 1.0);
    /* What's behind the view has no place on the screen, so the edge has to end before that. */
    float start_depth = start.z + start.w;
    float end_depth = end.z + end.w;
    if (start_depth < 0.0 && end_depth < 0.0) {
        place = vec3(0.0);
        gl_Position = vec4(0.0, 0.0, 2.0, 1.0);
        return;
    }
    if (start_depth < 0.0) {
        start = mix(start, end, start_depth / (start_depth - end_depth));
    }
    else if (end_depth < 0.0) {
        end = mix(end, start, end_depth / (end_depth - start_depth));
    }

    vec2 to_pixels = view_size / 2.0;
    vec2 along = (end.xy / end.w - start.xy / start.w) * to_pixels;
    float len = length(along);
    along = (len > 1e-6) ? along / len : vec2(1.0, 0.0);

    bool is_end = gl_VertexID % 4 >= 2;
    float side = (gl_VertexID % 2 == 0) ? -1.0 : 1.0;
    float reach = (thickness + 1.0) / 2.0;
    vec2 offset = reach * (along * (is_end ? 1.0 : -1.0) + vec2(-along.y, along.x) * side);
    place = vec3(is_end ? len + reach : -reach, reach * side, len);

    vec4 corner = is_end ? end : start;
    vec3 position = corner.xyz / corner.w;
    position.xy += offset / to_pixels;
    position.z += dot(depth_slope.xy, offset) - depth_slope.z;
    gl_Position = vec4(position, 1.0);
}
"""

# The ends are round, so that lines meet without gaps. The outermost pixel is a mix, which makes the sides smooth.
FRAGMENT_SOURCE = """
void main()
{
    float past_the_end = max(max(-place.x, place.x - place.z), 0.0);
    float distance_to_edge = length(vec2(past_the_end, place.y));
    line_color = vec4(color, clamp((thickness + 1.0) / 2.0 - distance_to_edge, 0.0, 1.0));
}
"""


@functools.cache
def _shader():
    # How far along the edge a pixel is, how far to the side, and the length of the edge.
    interface = gpu.types.GPUStageInterfaceInfo("hex_grid_line")
    interface.no_perspective("VEC3", "place")
    info = gpu.types.GPUShaderCreateInfo()
    info.push_constant("MAT4", "matrix")
    info.push_constant("VEC3", "color")
    info.push_constant("FLOAT", "thickness")
    info.push_constant("VEC3", "depth_slope")
    info.push_constant("VEC2", "view_size")
    info.vertex_in(0, "VEC4", "edge")
    info.vertex_out(interface)
    info.fragment_out(0, "VEC4", "line_color")
    info.vertex_source(VERTEX_SOURCE)
    info.fragment_source(FRAGMENT_SOURCE)
    return gpu.shader.create_from_info(info)


@functools.lru_cache(maxsize=1)
def _batch(size):
    edges = cells.all_edges(size).reshape(-1, 4).astype(np.float32)
    corners = 4 * np.arange(len(edges), dtype=np.int32)[:, None, None] + np.array(((0, 1, 2), (2, 1, 3)), np.int32)
    return batch_for_shader(_shader(), "TRIS", {"edge": np.repeat(edges, 4, 0)}, indices=corners.reshape(-1, 3))


def depth_slope(matrix, view_size):
    """How the depth of the ground changes per pixel to the right and up, and how much closer to draw the lines.

    A line is flat on the screen, but it has to be as deep as the ground on both of its sides. Otherwise, the grid
    would cover half of it. Returns None if the view is exactly from the side, where the ground is only a line.
    """
    # On the screen, the depth of a plane is a * x + b * y + c.
    to_screen = matrix[np.ix_((0, 1, 3), (0, 1, 3))]
    if np.linalg.cond(to_screen) > 1e12:
        return None
    slope = (matrix[2, (0, 1, 3)] @ np.linalg.inv(to_screen))[:2] / view_size * 2
    # One pixel, because Blender moves the scene by parts of a pixel to make it smooth, plus the rounding.
    return *slope, np.abs(slope).sum() + 5e-7


def draw():
    context = bpy.context
    preferences = data.preferences()
    if not preferences.grid_highlight or not context.space_data.overlay.show_overlays:
        return
    scene_data = context.scene.hex_grid
    if not scene_data.is_visible_in(context.space_data):
        return
    view_size = np.array((context.region.width, context.region.height))
    matrix = np.array(context.region_data.perspective_matrix) @ np.diag((scene_data.scale, scene_data.scale, 1, 1))
    slope = depth_slope(matrix, view_size)
    if slope is None:
        return

    shader = _shader()
    shader.bind()
    shader.uniform_float("matrix", matrix.T.ravel())
    # Blender mixes linear colors here, and then uses exactly this gamma to show them.
    shader.uniform_float("color", np.array(preferences.grid_highlight_color) ** 2.2)
    shader.uniform_float("thickness", preferences.grid_highlight_thickness * context.preferences.system.ui_scale)
    shader.uniform_float("depth_slope", slope)
    shader.uniform_float("view_size", view_size)
    gpu.state.blend_set("ALPHA")
    gpu.state.depth_test_set("LESS_EQUAL")
    # Otherwise, the transparent corners of a line would cut into the next ones.
    had_depth_mask = gpu.state.depth_mask_get()
    gpu.state.depth_mask_set(False)
    _batch(scene_data.size).draw(shader)
    gpu.state.depth_mask_set(had_depth_mask)
    gpu.state.depth_test_set("NONE")
    gpu.state.blend_set("NONE")


_handler = None


def register():
    global _handler
    _handler = bpy.types.SpaceView3D.draw_handler_add(draw, (), "WINDOW", "POST_VIEW")


def unregister():
    bpy.types.SpaceView3D.draw_handler_remove(_handler, "WINDOW")
    _batch.cache_clear()
    _shader.cache_clear()
