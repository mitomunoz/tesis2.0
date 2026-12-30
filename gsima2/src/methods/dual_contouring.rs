use crate::mesh::{CpuLines, LineVertex};
use crate::parser::Expr;
use crate::shapes::{tetrahedron::TETRA_FACE_NORMALS, TestPrimitive};

use super::{push_wire_box, SubdivisionTarget};

const PRIMITIVE_RADIUS: f32 = 1.0;

/// Nodo del octree adaptativo usado como base espacial de Dual Contouring.
#[derive(Debug)]
struct OctreeCell {
    min: [f32; 3],
    max: [f32; 3],
    depth: u8,
    is_leaf: bool,
}

/// Construye la subdivisión espacial adaptativa (octree) para Dual Contouring
/// centrada en `[-bound, bound]^3`, refinando únicamente las celdas que envuelven
/// la superficie de la primitiva seleccionada o de la fórmula parseada.
pub fn spatial_subdivision(
    half_extent: f32,
    step: f32,
    target: SubdivisionTarget<'_>,
) -> CpuLines {
    let half_cells = (half_extent / step).round().max(1.0) as i32;
    let bound = half_cells as f32 * step;
    let min_depth = 1_u8;
    let max_depth = 3_u8;

    let mut cells = Vec::new();
    collect_octree_cells(
        [-bound, -bound, -bound],
        [bound, bound, bound],
        0,
        min_depth,
        max_depth,
        target,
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
    target: SubdivisionTarget<'_>,
    out: &mut Vec<OctreeCell>,
) {
    let intersects_surface = match target {
        SubdivisionTarget::Primitive(TestPrimitive::Sphere) => {
            box_intersects_sphere(min, max, PRIMITIVE_RADIUS)
        }
        SubdivisionTarget::Primitive(TestPrimitive::Tetrahedron) => {
            box_intersects_tetrahedron(min, max, PRIMITIVE_RADIUS)
        }
        SubdivisionTarget::Formula(expr) => box_intersects_formula(min, max, expr),
    };
    let should_split = depth < max_depth && (depth < min_depth || intersects_surface);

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
                    target,
                    out,
                );
            }
        }
    }
}

fn box_dist_sq_bounds(min: [f32; 3], max: [f32; 3]) -> (f32, f32) {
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

    (min_dist_sq, max_dist_sq)
}

/// Comprueba por intervalos de distancia si la superficie esférica `||p|| = radius`
/// atraviesa la caja `[min, max]`.
fn box_intersects_sphere(min: [f32; 3], max: [f32; 3], radius: f32) -> bool {
    let (min_dist_sq, max_dist_sq) = box_dist_sq_bounds(min, max);
    let r_sq = radius * radius;
    min_dist_sq <= r_sq && max_dist_sq >= r_sq
}

/// Comprueba mediante aritmética de intervalos sobre los 4 semiespacios del tetraedro
/// regular (`max_k(n_k · p - R/3) = 0`) si la frontera del tetraedro atraviesa `[min, max]`.
fn box_intersects_tetrahedron(min: [f32; 3], max: [f32; 3], radius: f32) -> bool {
    // Toda la figura vive dentro de su esfera circunscrita: descarte rápido en esquinas lejanas.
    let (min_dist_sq, _) = box_dist_sq_bounds(min, max);
    if min_dist_sq > radius * radius {
        return false;
    }

    let offset = radius / 3.0;
    let mut f_min = f32::NEG_INFINITY;
    let mut f_max = f32::NEG_INFINITY;

    for n in TETRA_FACE_NORMALS {
        let mut g_min = -offset;
        let mut g_max = -offset;
        for axis in 0..3 {
            let ni = n[axis];
            let (lo, hi) = if ni >= 0.0 {
                (min[axis], max[axis])
            } else {
                (max[axis], min[axis])
            };
            g_min += ni * lo;
            g_max += ni * hi;
        }
        f_min = f_min.max(g_min);
        f_max = f_max.max(g_max);
    }

    f_min <= 0.0 && f_max >= 0.0
}

/// Muestrea una rejilla `3×3×3` en `[min, max]` para detectar cambios de signo de `expr`
/// mientras llega la evaluación exacta por aritmética de intervalos en el Hito 3.
fn box_intersects_formula(min: [f32; 3], max: [f32; 3], expr: &Expr) -> bool {
    let mut has_inside = false;
    let mut has_outside = false;

    for ix in 0..=2 {
        let tx = ix as f64 * 0.5;
        let x = min[0] as f64 + tx * (max[0] - min[0]) as f64;
        for iy in 0..=2 {
            let ty = iy as f64 * 0.5;
            let y = min[1] as f64 + ty * (max[1] - min[1]) as f64;
            for iz in 0..=2 {
                let tz = iz as f64 * 0.5;
                let z = min[2] as f64 + tz * (max[2] - min[2]) as f64;
                let (val, _) = expr.eval(x, y, z);
                if !val.is_finite() {
                    continue;
                }
                if val <= 0.0 {
                    has_inside = true;
                } else {
                    has_outside = true;
                }
                if has_inside && has_outside {
                    return true;
                }
            }
        }
    }

    false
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
        (
            [center[0] - arm, center[1], center[2]],
            [center[0] + arm, center[1], center[2]],
        ),
        (
            [center[0], center[1] - arm, center[2]],
            [center[0], center[1] + arm, center[2]],
        ),
        (
            [center[0], center[1], center[2] - arm],
            [center[0], center[1], center[2] + arm],
        ),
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
    fn dual_contouring_octree_wraps_both_sphere_and_tetrahedron() {
        let half = 2.0_f32;
        let step = 1.0_f32;

        let sphere_lines =
            spatial_subdivision(half, step, SubdivisionTarget::Primitive(TestPrimitive::Sphere));
        let tetra_lines = spatial_subdivision(
            half,
            step,
            SubdivisionTarget::Primitive(TestPrimitive::Tetrahedron),
        );

        for lines in [&sphere_lines, &tetra_lines] {
            assert!(!lines.vertices.is_empty());
            assert_eq!(lines.vertices.len() % 2, 0);
            assert!(lines
                .vertices
                .iter()
                .all(|v| v.position.iter().all(|&c| c.abs() <= half + 1e-6)));
            assert!(lines
                .vertices
                .iter()
                .any(|v| v.color == [0.40, 0.95, 0.70, 0.65]));
        }

        // El tetraedro ocupa menos volumen superficial que la esfera unitaria,
        // por lo que su envolvente refinada produce un conjunto distinto de celdas.
        assert_ne!(sphere_lines.vertices.len(), tetra_lines.vertices.len());
    }

    #[test]
    fn dual_contouring_octree_wraps_parsed_formula() {
        let expr = Expr::parse("(sqrt(x^2 + y^2) - 1.1)^2 + z^2 - 0.35^2").unwrap();
        let lines = spatial_subdivision(2.0, 1.0, SubdivisionTarget::Formula(&expr));
        assert!(!lines.vertices.is_empty());
        assert!(lines
            .vertices
            .iter()
            .any(|v| v.color == [0.40, 0.95, 0.70, 0.65]));
    }

    #[test]
    fn tetrahedron_interval_test_rejects_far_octant_and_accepts_face_octant() {
        // Esquina lejana fuera de la esfera circunscrita -> rechazada.
        assert!(!box_intersects_tetrahedron([1.0, 1.0, 1.0], [2.0, 2.0, 2.0], 1.0));
        // Octante opuesto a una cara (totalmente fuera de ese semiespacio) -> rechazado.
        assert!(!box_intersects_tetrahedron([-1.0, -1.0, -1.0], [-0.5, -0.5, -0.5], 1.0));
        // Octante que contiene el vértice v0=(1/sqrt(3), 1/sqrt(3), 1/sqrt(3)) -> aceptado.
        assert!(box_intersects_tetrahedron([0.5, 0.5, 0.5], [1.0, 1.0, 1.0], 1.0));
    }
}
