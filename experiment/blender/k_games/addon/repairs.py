"""Putting things back like they should be. Nothing changes if they already are, because Blender reports every change."""


def repair_state(datablock, state):
    """Sets every property that has another value."""
    for prop, wanted in state.items():
        value = getattr(datablock, prop)
        if (tuple(value) if isinstance(wanted, tuple) else value) != wanted:
            setattr(datablock, prop, wanted)


def repair_name(datablock, wanted, collection):
    # Something else can already have the name, for example the picture of another scene. Then it gets a number.
    if datablock.name != wanted and not (datablock.name.startswith(wanted + ".") and wanted in collection):
        datablock.name = wanted


def repair_materials(object, scene_data):
    """Gives an object the whole palette as its materials."""
    for slot in object.material_slots:
        if slot.link != "DATA":
            slot.material = None
            slot.link = "DATA"
    materials = object.data.materials
    wanted = [color.material for color in scene_data.palette]
    if materials[:] == wanted:
        return
    # Without clear(), because that also resets the material of every face.
    for index, material in enumerate(wanted):
        if index == len(materials):
            materials.append(material)
        elif materials[index] != material:
            materials[index] = material
    while len(materials) > len(wanted):
        materials.pop()
