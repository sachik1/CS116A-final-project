import bpy
import math
from pathlib import Path
from mathutils import Vector

root = Path(
    "/Users/sachikSJSU/Downloads/CS116A/raytracer_stage3/submission"
)

assets = root / "assets"
assets.mkdir(parents=True, exist_ok=True)

bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete(use_global=False)

def make_material(name, color, roughness):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*color, 1.0)
    mat.use_nodes = True

    bsdf = mat.node_tree.nodes.get("Principled BSDF")

    if bsdf:
        bsdf.inputs["Base Color"].default_value = (
            *color, 1.0
        )
        bsdf.inputs["Roughness"].default_value = roughness

    return mat


ceramic = make_material(
    "Blue Ceramic",
    (0.07, 0.35, 0.65),
    0.22,
)

wood = make_material(
    "Warm Wood",
    (0.45, 0.23, 0.10),
    0.55,
)

background = make_material(
    "Slate Backdrop",
    (0.24, 0.28, 0.36),
    0.85,
)


def export_selected(obj, name):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj

    bpy.ops.object.transform_apply(
        location=False,
        rotation=False,
        scale=True,
    )

    bpy.ops.wm.obj_export(
        filepath=str(assets / f"{name}.obj"),
        export_selected_objects=True,
        export_materials=False,
        export_uv=False,
        export_normals=True,
        export_triangulated_mesh=True,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
    )

    obj.select_set(False)


profile = [
    (0.00, 0.00),
    (0.36, 0.00),
    (0.49, 0.11),
    (0.59, 0.30),
    (0.67, 0.70),
    (0.60, 1.08),
    (0.48, 1.46),
    (0.37, 1.80),
    (0.34, 2.02),
    (0.40, 2.13),
    (0.40, 2.19),
    (0.32, 2.19),
]

steps = 32
verts = []
faces = []

for radius, height in profile:
    for j in range(steps):
        angle = 2 * math.pi * j / steps

        verts.append((
            radius * math.cos(angle),
            radius * math.sin(angle),
            height + 0.58,
        ))

for i in range(len(profile) - 1):
    for j in range(steps):
        j2 = (j + 1) % steps

        a = i * steps + j
        b = i * steps + j2
        c = (i + 1) * steps + j
        d = (i + 1) * steps + j2

        faces.extend([
            (a, b, d),
            (a, d, c),
        ])

mesh = bpy.data.meshes.new("VaseMesh")
mesh.from_pydata(verts, [], faces)
mesh.update()

vase = bpy.data.objects.new("Vase", mesh)
bpy.context.collection.objects.link(vase)
vase.data.materials.append(ceramic)

for polygon in mesh.polygons:
    polygon.use_smooth = True

export_selected(vase, "vase")


bpy.ops.mesh.primitive_cube_add(
    size=1,
    location=(0, 0, 0.40),
)

table = bpy.context.object
table.name = "Table"
table.dimensions = (3.6, 2.7, 0.30)

table.data.materials.append(wood)

bpy.ops.object.transform_apply(
    location=False,
    rotation=False,
    scale=True,
)

export_selected(table, "table")


bpy.ops.mesh.primitive_cube_add(
    size=1,
    location=(0, 1.65, 2.0),
)

backdrop = bpy.context.object
backdrop.name = "Backdrop"
backdrop.dimensions = (10.0, 0.10, 6.0)

backdrop.data.materials.append(background)

bpy.ops.object.transform_apply(
    location=False,
    rotation=False,
    scale=True,
)

export_selected(backdrop, "backdrop")


lights = [
    ("Key Light", (-3, -4, 6), 900),
    ("Fill Light", (4, -1, 4), 500),
    ("Rim Light", (1, 3, 5), 700),
]

for name, location, power in lights:
    data = bpy.data.lights.new(
        name=name,
        type="AREA",
    )

    data.energy = power
    data.shape = "DISK"
    data.size = 4

    obj = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(obj)

    obj.location = location

    direction = Vector((0, 0, 1.5)) - obj.location

    obj.rotation_euler = direction.to_track_quat(
        "-Z", "Y"
    ).to_euler()


bpy.ops.object.camera_add(
    location=(4, -6, 3.2)
)

camera = bpy.context.object
camera.name = "Scene Camera"

direction = Vector((0, 0, 1.5)) - camera.location

camera.rotation_euler = direction.to_track_quat(
    "-Z", "Y"
).to_euler()

bpy.context.scene.camera = camera

bpy.context.scene.render.engine = "CYCLES"
bpy.context.scene.render.resolution_x = 800
bpy.context.scene.render.resolution_y = 600
bpy.context.scene.render.resolution_percentage = 100

print("Blender scene created successfully!")
print("OBJ files exported to:", assets)
