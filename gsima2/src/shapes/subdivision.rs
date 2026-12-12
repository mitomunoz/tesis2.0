use crate::mesh::{CpuLines, LineVertex};

/// Construye una caja delimitadora 3D en `[-half_extent, half_extent]^3`
/// subdividida en 8 octantes (2x2x2) como vista previa espacial del octree.
pub fn spatial_subdivision(half_extent: f32) -> CpuLines {
    let mut vertices = Vec::with_capacity(27 * 2);
    let coords = [-half_extent, 0.0, half_extent];

    let mut push_segment = |a: [f32; 3], b: [f32; 3], is_outer_edge: bool| {
        let color = if is_outer_edge {
            [0.95, 0.78, 0.30, 0.75]
        } else {
            [0.95, 0.78, 0.30, 0.32]
        };
        vertices.push(LineVertex { position: a, color });
        vertices.push(LineVertex { position: b, color });
    };

    for &u in &coords {
        for &v in &coords {
            let outer_uv = u != 0.0 && v != 0.0;
            // Paralelas a X
            push_segment([-half_extent, u, v], [half_extent, u, v], outer_uv);
            // Paralelas a Y
            push_segment([u, -half_extent, v], [u, half_extent, v], outer_uv);
            // Paralelas a Z
            push_segment([u, v, -half_extent], [u, v, half_extent], outer_uv);
        }
    }

    CpuLines::new(vertices)
}
