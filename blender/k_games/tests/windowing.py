"""Helps the tests that use a real window: simulates clicks and keys, and takes screenshots."""

import os
import sys
import tempfile
import time
import traceback

import bpy
import numpy as np
from bpy_extras.view3d_utils import location_3d_to_region_2d

START = time.time()
SCREENSHOTS = os.environ.get("K_GAMES_SCREENSHOTS") or tempfile.gettempdir()

failures = []


def check(name, actual, expected):
    has_array = isinstance(actual, np.ndarray) or isinstance(expected, np.ndarray)
    is_ok = np.array_equal(actual, expected) if has_array else actual == expected
    print(f"{'ok  ' if is_ok else 'FAIL'} {name}" + ("" if is_ok else f": got {actual}, expected {expected}"), flush=True)
    if not is_ok:
        failures.append(name)


def window():
    return bpy.context.window_manager.windows[0]


def scene():
    return window().scene


def data():
    return scene().k_games


def layer():
    return data().active_layer


def tool():
    return bpy.context.window_manager.k_games_tool


def area(kind):
    return max((area for area in window().screen.areas if area.type == kind), key=lambda area: area.height)


def region(area, kind="WINDOW"):
    return next(region for region in area.regions if region.type == kind)


def event(kind, value, position, **modifiers):
    window().event_simulate(type=kind, value=value, x=int(position[0]), y=int(position[1]), **modifiers)


def drag(positions, end=("LEFTMOUSE", "RELEASE"), **modifiers):
    event("MOUSEMOVE", "NOTHING", positions[0])
    # Blender has to notice what's under the pointer first.
    yield 0.2
    event("LEFTMOUSE", "PRESS", positions[0], **modifiers)
    yield 0.05
    for position in positions[1:]:
        event("MOUSEMOVE", "NOTHING", position)
        yield 0.05
    event(*end, positions[-1])
    yield 0.05
    if end[0] != "LEFTMOUSE":
        event("LEFTMOUSE", "RELEASE", positions[-1])
    # Two clicks in a short time would be a double click.
    yield 0.4


def click(position, **modifiers):
    yield from drag([position], **modifiers)


def press(key, position, **modifiers):
    event("MOUSEMOVE", "NOTHING", position)
    yield 0.1
    event(key, "PRESS", position, **modifiers)
    yield 0.05
    # Without the modifiers, because otherwise, Blender thinks that those keys stay down.
    event(key, "RELEASE", position)
    yield 0.3


def type_number(position, digit):
    """Clicks a number field, which selects its value, and types a new one."""
    yield from click(position)
    window().event_simulate(type="NUMPAD_" + digit, value="PRESS", unicode=digit, x=int(position[0]), y=int(position[1]))
    yield 0.05
    event("NUMPAD_" + digit, "RELEASE", position)
    yield from press("RET", position)


def in_sidebar(x, y):
    """A place in the sidebar: x from 0 to 1, y in units from the top."""
    sidebar = region(area("VIEW_3D"), "UI")
    scale = bpy.context.preferences.system.ui_scale
    return sidebar.x + sidebar.width * x, sidebar.y + sidebar.height - y * scale


def screenshot(name):
    """The pixels of the whole window, by row from the bottom and column."""
    path = os.path.join(SCREENSHOTS, name + ".png")
    with bpy.context.temp_override(window=window()):
        bpy.ops.screen.screenshot(filepath=path)
    image = bpy.data.images.load(path)
    image.colorspace_settings.name = "Non-Color"
    width, height = image.size
    pixels = np.empty(width * height * image.channels, np.float32)
    image.pixels.foreach_get(pixels)
    bpy.data.images.remove(image)
    pixels = np.rint(pixels.reshape(height, width, -1)[..., :3] * 255).astype(int)
    if pixels.mean() < 1:
        raise RuntimeError("Blender couldn't read what's in its window, so this says nothing about the add-on. Try again.")
    return pixels


def set_tool(name):
    view = area("VIEW_3D")
    with bpy.context.temp_override(window=window(), area=view, region=region(view)):
        bpy.ops.wm.tool_set_by_id(name=name)


def pixel_of(x, y):
    """Where a place in the picture is in the window."""
    view = area("VIEW_3D")
    x, y = location_3d_to_region_2d(region(view), view.spaces.active.region_3d, (x, y, 0))
    return region(view).x + x, region(view).y + y


def color_at(pixels, x, y):
    """The palette number of what's at a place in the picture, or the RGB if it isn't in the palette."""
    x, y = pixel_of(x, y)
    rgb = tuple(pixels[int(y), int(x)].tolist())
    return next((number for number, color in enumerate(data().palette) if tuple(color.rgb) == rgb), rgb)


def run(steps):
    """Runs a generator that does the test, and yields how many seconds to wait until the next step."""

    def tick():
        try:
            if time.time() - START > 100:
                raise TimeoutError("The window tests took too long.")
            return next(steps)
        except StopIteration:
            pass
        except Exception:
            traceback.print_exc()
            failures.append("exception")
        print("ALL PASSED" if not failures else f"{len(failures)} FAILED", flush=True)
        bpy.ops.wm.quit_blender()

    bpy.context.preferences.view.show_splash = False
    bpy.app.timers.register(tick, first_interval=1.0)
