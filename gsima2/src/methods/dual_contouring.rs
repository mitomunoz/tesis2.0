use crate::mesh::{CpuLines, LineVertex};

use super::push_wire_box;

/// Nodo del octree adaptativo usado como base espacial de Dual Contouring.
#[derive(Debug)]
struct OctreeCell {
    min: [f32; 3],
    max: [f32; 3],
    depth: u8,
    is_leaf: bool,
}

/// Construye la subdivisión espacial adaptativa (octree) para Dual Contouring
/// centrada en `[-bound, bound]^3`, refinando las celdas cercanas a la superficie
/// de prueba (`r = 0.5 * bound`, que en escala base corresponde a la esfera unitaria `r = 1.0`).
pub fn spatial_subdivision(half_extent: f32, step: f32) -> CpuLines {
    let half_cells = (half_extent / step).round().max(1.0) as i32;
    let bound = half_cells as f32 * step;
    let target_radius = bound * 0.5;
    // Profundidad 2 divide [-bound, bound]^3 en celdas de tamaño `step` (= bound/2),
    // y profundidad 3 refina adaptativamente en octantes de tamaño `step/2` sobre la superficie.
    let min_depth = 1_u8;
    let max_depth = 3_u8;

    let mut cells = Vec::new();
    collect_octree_cells(
        [-bound, -bound, -bound],
        [bound, bound, bound],
        0,
        min_depth,
        max_depth,
        target_radius,
        &mut cells,
    );

    let mut vertices = Vec::new();
    for cell in &cells {
        let color = match (cell.depth, cell.is_leaf) {
            (0, _) => [0.72, 0.55, 0.96, 0.65],
            (1, _) => [0.72, 0.55, 0.96, 0.32],
            (2, true) => [0.72, 0.55, 0.96, 0.22],
            (2, false) => [0.72, 0.55, 0.96, 0.28],
            (_, true) => [0.88, 0.62, 1.00, 0.42],
            _ => [0.72, 0.55, 0.96, 0.25],
        };
        push_wire_box(&mut vertices, cell.min, cell.max, color);

        // Marca sutil del vértice dual potencial en el centro de las hojas refinadas.
        if cell.is_leaf && cell.depth == max_depth {
            push_dual_center_marker(&mut vertices, cell.min, cell.max);
        }
    }

    CpuLines::new(vertices)
}

fn collect_octree_cells(
    min: [f32; 3],
    max: [f32; 3],
    depth: u8,
    min_depth: u8,
    max_depth: u8,
    target_radius: f32,
    out: &mut Vec<OctreeCell>,
) {
    let intersects_shell = box_intersects_sphere(min, max, target_radius);
    let should_split = depth < max_depth && (depth < min_depth || intersects_shell);

    out.push(OctreeCell {
        min,
        max,
        depth,
        is_leaf: !should_split,
    });

    if !should_split {
        return;
    }

    let mid = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];

    for ix in 0..2 {
        let x0 = if ix == 0 { min[0] } else { mid[0] };
        let x1 = if ix == 0 { mid[0] } else { max[0] };
        for iy in 0..2 {
            let y0 = if iy == 0 { min[1] } else { mid[1] };
            let y1 = if iy == 0 { mid[1] } else { max[1] };
            for iz in 0..2 {
                let z0 = if iz == 0 { min[2] } else { mid[2] };
                let z1 = if iz == 0 { mid[2] } else { max[2] };
                collect_octree_cells(
                    [x0, y0, z0],
                    [x1, y1, z1],
                    depth + 1,
                    min_depth,
                    max_depth,
                    target_radius,
                    out,
                );
            }
        }
    }
}

/// Comprueba por intervalos de distancia si la superficie esférica `||p|| = radius`
/// atraviesa la caja `[min, max]`.
fn box_intersects_sphere(min: [f32; 3], max: [f32; 3], radius: f32) -> bool {
    let mut min_dist_sq = 0.0_f32;
    let mut max_dist_sq = 0.0_f32;

    for axis in 0..3 {
        let a = min[axis];
        let b = max[axis];
        let closest = 0.0_f32.clamp(a, b);
        let farthest = a.abs().max(b.abs());
        min_dist_sq += closest * closest;
        max_dist_sq += farthest * farthest;
    }

    let r_sq = radius * radius;
    min_dist_sq <= r_sq && max_dist_sq >= r_sq
}

fn push_dual_center_marker(vertices: &mut Vec<LineVertex>, min: [f32; 3], max: [f32; 3]) {
    let center = [
        0.5 * (min[0] + max[0]),
        0.5 * (min[1] + max[1]),
        0.5 * (min[2] + max[2]),
    ];
    let arm = (max[0] - min[0]) * 0.14;
    let color = [0.40, 0.95, 0.70, 0.65];

    let axes = [
        ([center[0] - arm, center[1], center[2]], [center[0] + arm, center[1], center[2]]),
        ([center[0], center[1] - arm, center[2]], [center[0], center[1] + arm, center[2]]),
        ([center[0], center[1], center[2] - arm], [center[0], center[1], center[2] + arm]),
    ];
    for (a, b) in axes {
        vertices.push(LineVertex { position: a, color });
        vertices.push(LineVertex { position: b, color });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_contouring_octree_generates_adaptive_cells_within_bounds() {
        let half = 2.0_f32;
        let step = 1.0_f32;
        let lines = spatial_subdivision(half, step);

        assert!(!lines.vertices.is_empty());
        assert_eq!(lines.vertices.len() % 2, 0);
        assert!(lines
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|&c| c.abs() <= half + 1e-6)));

        // Debe existir refinamiento de profundidad 3 (hojas con marcadores de vértice dual).
        let has_dual_markers = lines
            .vertices
            .iter()
            .any(|v| v.color == [0.40, 0.95, 0.70, 0.65]);
        assert!(has_dual_markers);
    }
}
