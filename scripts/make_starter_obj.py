from pathlib import Path
from math import sin, cos, pi

root = Path(__file__).resolve().parent.parent / "assets"
root.mkdir(parents=True, exist_ok=True)


def write_obj(name, vertices, faces, normals=None, normal_faces=None):
    with open(root / f"{name}.obj", "w") as out:
        out.write(f"o {name}\n")

        for x, y, z in vertices:
            out.write(f"v {x:.6f} {y:.6f} {z:.6f}\n")

        if normals:
            for x, y, z in normals:
                out.write(f"vn {x:.6f} {y:.6f} {z:.6f}\n")

        for i, face in enumerate(faces):
            if normal_faces:
                out.write(
                    "f " +
                    " ".join(
                        f"{v+1}//{n+1}"
                        for v, n in zip(
                            face,
                            normal_faces[i]
                        )
                    ) + "\n"
                )
            else:
                out.write(
                    "f " +
                    " ".join(
                        str(v+1) for v in face
                    ) + "\n"
                )


def cube(name, center, size):
    cx, cy, cz = center
    sx, sy, sz = size

    corners = [
        (-1, -1, -1),
        (1, -1, -1),
        (1, 1, -1),
        (-1, 1, -1),
        (-1, -1, 1),
        (1, -1, 1),
        (1, 1, 1),
        (-1, 1, 1),
    ]

    vertices = [
        (
            cx + dx * sx / 2,
            cy + dy * sy / 2,
            cz + dz * sz / 2,
        )
        for dx, dy, dz in corners
    ]

    faces = []

    for a, b, c, d in [
        (0, 3, 2, 1),
        (4, 5, 6, 7),
        (0, 1, 5, 4),
        (1, 2, 6, 5),
        (2, 3, 7, 6),
        (3, 0, 4, 7),
    ]:
        faces.extend([
            (a, b, c),
            (a, c, d),
        ])

    write_obj(name, vertices, faces)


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

vertices = []
faces = []
normals = []
normal_faces = []

for i, (radius, height) in enumerate(profile):
    prev = profile[max(0, i - 1)]
    nex = profile[min(len(profile) - 1, i + 1)]

    dr = nex[0] - prev[0]
    dy = nex[1] - prev[1]

    length = (dy * dy + dr * dr) ** 0.5 or 1

    for j in range(steps):
        angle = 2 * pi * j / steps

        vertices.append((
            radius * cos(angle),
            height + 0.58,
            radius * sin(angle),
        ))

        normals.append((
            dy * cos(angle) / length,
            -dr / length,
            dy * sin(angle) / length,
        ))

for i in range(len(profile) - 1):
    for j in range(steps):
        j2 = (j + 1) % steps

        a = i * steps + j
        b = i * steps + j2
        c = (i + 1) * steps + j
        d = (i + 1) * steps + j2

        faces.extend([
            (a, c, b),
            (b, c, d),
        ])

        normal_faces.extend([
            (a, c, b),
            (b, c, d),
        ])

write_obj(
    "vase",
    vertices,
    faces,
    normals,
    normal_faces,
)

cube(
    "table",
    (0, 0.40, 0),
    (3.6, 0.30, 2.7),
)

cube(
    "backdrop",
    (0, 2.0, -1.65),
    (10.0, 6.0, 0.10),
)

for name in ["vase", "table", "backdrop"]:
    print("Created:", root / f"{name}.obj")
