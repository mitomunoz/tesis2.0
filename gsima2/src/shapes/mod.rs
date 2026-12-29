pub mod cube;
pub mod grid;
pub mod sphere;
pub mod tetrahedron;

use crate::mesh::CpuMesh;

#[allow(unused_imports)]
pub use cube::cube;
#[allow(unused_imports)]
pub use grid::xyz_grid;
#[allow(unused_imports)]
pub use sphere::uv_sphere;
#[allow(unused_imports)]
pub use tetrahedron::tetrahedron;

/// Primitivas de prueba disponibles para validar visualmente las grillas
/// y la envolvente adaptativa de los métodos de renderizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestPrimitive {
    Sphere,
    Tetrahedron,
}

impl TestPrimitive {
    pub const ALL: [Self; 2] = [Self::Sphere, Self::Tetrahedron];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sphere => "Esfera",
            Self::Tetrahedron => "Tetraedro",
        }
    }

    pub fn mesh(self) -> CpuMesh {
        match self {
            Self::Sphere => uv_sphere(1.0, 48, 96).with_color([0.25, 0.55, 0.95]),
            Self::Tetrahedron => tetrahedron(1.0).with_color([0.25, 0.55, 0.95]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_and_cube_have_valid_indices_and_intersect_at_origin() {
        let s = uv_sphere(1.0, 16, 32);
        let c = cube(1.6);

        assert!(!s.vertices.is_empty());
        assert_eq!(s.indices.len() % 3, 0);
        assert!(s.indices.iter().all(|&i| (i as usize) < s.vertices.len()));

        assert_eq!(c.vertices.len(), 24);
        assert_eq!(c.indices.len(), 36);
        assert!(c.indices.iter().all(|&i| (i as usize) < c.vertices.len()));

        // El centro de la esfera y del cubo está en (0, 0, 0); las caras del cubo
        // están dentro de la esfera (0.8 < 1.0) y sus esquinas sobresalen (> 1.0).
        let cube_min_dist = c
            .vertices
            .iter()
            .map(|v| {
                v.position[0]
                    .abs()
                    .min(v.position[1].abs())
                    .min(v.position[2].abs())
            })
            .fold(f32::INFINITY, f32::min);
        let cube_max_radius = c
            .vertices
            .iter()
            .map(|v| {
                (v.position[0].powi(2) + v.position[1].powi(2) + v.position[2].powi(2)).sqrt()
            })
            .fold(0.0_f32, f32::max);

        assert!(cube_min_dist < 1.0);
        assert!(cube_max_radius > 1.0);
    }

    #[test]
    fn xyz_grid_generates_even_line_vertices() {
        let g = xyz_grid(5.0, 0.5);
        assert!(!g.vertices.is_empty());
        assert_eq!(g.vertices.len() % 2, 0);
    }

    #[test]
    fn tetrahedron_has_four_outward_faces_and_unit_radius() {
        let t = tetrahedron(1.0);
        assert_eq!(t.vertices.len(), 12);
        assert_eq!(t.indices.len(), 12);
        assert!(t.indices.iter().all(|&i| (i as usize) < t.vertices.len()));

        for v in &t.vertices {
            let r = (v.position[0].powi(2) + v.position[1].powi(2) + v.position[2].powi(2)).sqrt();
            assert!((r - 1.0).abs() < 1e-5);
            let dot = v.position[0] * v.normal[0]
                + v.position[1] * v.normal[1]
                + v.position[2] * v.normal[2];
            assert!(dot > 0.0, "la normal debe apuntar hacia afuera");
        }
    }
}
