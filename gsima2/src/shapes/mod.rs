pub mod cube;
pub mod grid;
pub mod sphere;
pub mod subdivision;

#[allow(unused_imports)]
pub use cube::cube;
#[allow(unused_imports)]
pub use grid::xyz_grid;
#[allow(unused_imports)]
pub use sphere::uv_sphere;
#[allow(unused_imports)]
pub use subdivision::spatial_subdivision;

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
    fn spatial_subdivision_generates_27_segments_within_bounds() {
        let half = 1.8_f32;
        let sub = spatial_subdivision(half);
        assert_eq!(sub.vertices.len(), 54);
        assert!(sub
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|&c| c.abs() <= half + 1e-6)));
    }
}
