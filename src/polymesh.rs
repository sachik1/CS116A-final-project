use glam::Vec3;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use crate::{
    material::Material,
    ray::Ray,
    shape::{HitRecord, Shape, Transform},
};

#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: [Option<usize>; 3],
}

#[derive(Debug, Clone)]
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub vertex_normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub transform: Transform,
    pub material: Material,
}

impl PolyMesh {
    pub fn new(material: Material) -> Self {
        Self {
            vertices: vec![],
            vertex_normals: vec![],
            triangles: vec![],
            transform: Transform::default(),
            material,
        }
    }

    pub fn from_obj<P: AsRef<Path>>(
        path: P,
        material: Material,
    ) -> Result<Self, String> {
        let file = File::open(path.as_ref())
            .map_err(|e| {
                format!("{}: {e}", path.as_ref().display())
            })?;

        let mut mesh = Self::new(material);

        for (line_index, line) in
            BufReader::new(file).lines().enumerate()
        {
            let line = line.map_err(|e| e.to_string())?;

            let trimmed = line
                .split('#')
                .next()
                .unwrap_or("")
                .trim();

            let mut parts = trimmed.split_whitespace();

            let Some(kind) = parts.next() else {
                continue;
            };

            let fields: Vec<&str> = parts.collect();
            let line_no = line_index + 1;

            match kind {
                "v" | "vn" => {
                    if fields.len() < 3 {
                        return Err(format!(
                            "line {line_no}: incomplete {kind}"
                        ));
                    }

                    let parse = |i: usize| {
                        fields[i].parse::<f32>().map_err(|_| {
                            format!(
                                "line {line_no}: invalid coordinate"
                            )
                        })
                    };

                    let value = Vec3::new(
                        parse(0)?,
                        parse(1)?,
                        parse(2)?,
                    );

                    if kind == "v" {
                        mesh.vertices.push(value);
                    } else {
                        mesh.vertex_normals.push(value);
                    }
                }

                "f" => {
                    if fields.len() != 3 {
                        return Err(format!(
                            "line {line_no}: only triangle faces are supported; triangulate the OBJ before exporting"
                        ));
                    }

                    let mut triangle = Triangle {
                        vertices: [0; 3],
                        normals: [None; 3],
                    };

                    for (corner, field) in
                        fields.iter().enumerate()
                    {
                        let subs: Vec<&str> =
                            field.split('/').collect();

                        triangle.vertices[corner] =
                            parse_index(
                                subs[0],
                                mesh.vertices.len(),
                                line_no,
                            )?;

                        if subs.len() > 2
                            && !subs[2].is_empty()
                        {
                            triangle.normals[corner] =
                                Some(parse_index(
                                    subs[2],
                                    mesh.vertex_normals.len(),
                                    line_no,
                                )?);
                        }
                    }

                    mesh.triangles.push(triangle);
                }

                _ => {}
            }
        }

        if mesh.triangles.is_empty() {
            return Err(
                "OBJ contains no triangle faces".into()
            );
        }

        Ok(mesh)
    }

    fn triangle_hit(
        &self,
        tri: &Triangle,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<(f32, [f32; 3])> {
        let [i0, i1, i2] = tri.vertices;

        let a = self.vertices[i0];
        let b = self.vertices[i1];
        let c = self.vertices[i2];

        let e1 = b - a;
        let e2 = c - a;

        let p = ray.direction().cross(e2);
        let det = e1.dot(p);

        if det.abs() < 1e-8 {
            return None;
        }

        let inv_det = 1.0 / det;

        let tvec = ray.origin() - a;
        let u = tvec.dot(p) * inv_det;

        if !(0.0..=1.0).contains(&u) {
            return None;
        }

        let q = tvec.cross(e1);
        let v = ray.direction().dot(q) * inv_det;

        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = e2.dot(q) * inv_det;

        if t < t_min || t > t_max {
            return None;
        }

        Some((t, [1.0 - u - v, u, v]))
    }

    fn triangle_normal(
        &self,
        tri: &Triangle,
        weights: [f32; 3],
    ) -> Vec3 {
        let a = self.vertices[tri.vertices[0]];
        let b = self.vertices[tri.vertices[1]];
        let c = self.vertices[tri.vertices[2]];

        let geometric =
            (b - a).cross(c - a).normalize_or_zero();

        if let [Some(n0), Some(n1), Some(n2)] =
            tri.normals
        {
            let interpolated =
                self.vertex_normals[n0] * weights[0]
                + self.vertex_normals[n1] * weights[1]
                + self.vertex_normals[n2] * weights[2];

            if interpolated.length_squared() > 1e-12 {
                return interpolated.normalize();
            }
        }

        geometric
    }
}

fn parse_index(
    value: &str,
    len: usize,
    line: usize,
) -> Result<usize, String> {
    let raw = value.parse::<isize>().map_err(|_| {
        format!("line {line}: invalid OBJ index '{value}'")
    })?;

    let resolved = if raw > 0 {
        raw - 1
    } else {
        len as isize + raw
    };

    if raw == 0
        || resolved < 0
        || resolved >= len as isize
    {
        return Err(format!(
            "line {line}: index '{value}' out of range (length {len})"
        ));
    }

    Ok(resolved as usize)
}

impl Shape for PolyMesh {
    fn hit(
        &self,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> Option<HitRecord> {
        let model = self.transform.matrix();
        let inv = model.inverse();
        let local_ray = ray.transform(inv);

        let mut nearest = t_max;
        let mut result = None;

        for tri in &self.triangles {
            if let Some((t, weights)) =
                self.triangle_hit(
                    tri,
                    &local_ray,
                    t_min,
                    nearest,
                )
            {
                let local_normal =
                    self.triangle_normal(tri, weights);

                if local_normal.length_squared() < 1e-12 {
                    continue;
                }

                let point = model.transform_point3(
                    local_ray.at(t)
                );

                let mut normal = inv
                    .transpose()
                    .transform_vector3(local_normal)
                    .normalize();

                if normal.dot(ray.direction()) > 0.0 {
                    normal = -normal;
                }

                nearest = t;

                result = Some(HitRecord {
                    t,
                    point,
                    normal,
                    material: self.material,
                });
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat() -> Material {
        Material::new(Vec3::ONE, Vec3::ZERO, 10.0)
    }

    #[test]
    fn triangle_intersection_and_interpolated_normal() {
        let mut m = PolyMesh::new(mat());

        m.vertices = vec![
            Vec3::new(-1.0, -1.0, -3.0),
            Vec3::new(1.0, -1.0, -3.0),
            Vec3::new(0.0, 1.0, -3.0),
        ];

        m.vertex_normals = vec![
            Vec3::Z,
            Vec3::Z,
            Vec3::new(0.0, 1.0, 1.0).normalize(),
        ];

        m.triangles.push(Triangle {
            vertices: [0, 1, 2],
            normals: [Some(0), Some(1), Some(2)],
        });

        let ray = Ray::new(
            Vec3::ZERO,
            -Vec3::Z,
        );

        let h = m.hit(&ray, 0.001, 100.0).unwrap();

        assert!((h.t - 3.0).abs() < 1e-5);
        assert!(h.normal.y > 0.0);
    }

    #[test]
    fn fallback_flat_normal() {
        let mut m = PolyMesh::new(mat());

        m.vertices = vec![
            Vec3::new(-1.0, -1.0, -2.0),
            Vec3::new(1.0, -1.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
        ];

        m.triangles.push(Triangle {
            vertices: [0, 1, 2],
            normals: [None; 3],
        });

        let ray = Ray::new(
            Vec3::ZERO,
            -Vec3::Z,
        );

        let h = m.hit(&ray, 0.001, 10.0).unwrap();

        assert!((h.normal - Vec3::Z).length() < 1e-5);
    }

    #[test]
    fn independent_normal_indices_for_shared_vertices() {
        let mut m = PolyMesh::new(mat());

        m.vertices = vec![
            Vec3::ZERO,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
        ];

        m.vertex_normals = vec![
            Vec3::Z,
            Vec3::Y,
        ];

        m.triangles.push(Triangle {
            vertices: [0, 1, 2],
            normals: [Some(0); 3],
        });

        m.triangles.push(Triangle {
            vertices: [0, 2, 3],
            normals: [Some(1); 3],
        });

        assert_eq!(
            m.triangles[0].vertices[0],
            m.triangles[1].vertices[0]
        );

        assert_ne!(
            m.triangles[0].normals[0],
            m.triangles[1].normals[0]
        );
    }
}