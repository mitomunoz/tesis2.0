use crate::mesh::CpuLines;

use super::push_wire_box;

/// Volumen delimitador del dominio de evaluación para GPU Raymarching.
pub fn spatial_subdivision(half_extent: f32) -> CpuLines {
    let mut vertices = Vec::with_capacity(24);
    push_wire_box(
        &mut vertices,
        [-half_extent, -half_extent, -half_extent],
        [half_extent, half_extent, half_extent],
        [0.95, 0.55, 0.35, 0.60],
    );
    CpuLines::new(vertices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raymarching_domain_box_has_12_edges() {
        let box_lines = spatial_subdivision(2.0);
        assert_eq!(box_lines.vertices.len(), 24);
    }
}
