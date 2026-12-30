use glam::Vec3;

use crate::mesh::{CpuLines, CpuMesh, LineVertex, Vertex};
use crate::parser::Expr;

const SURFACE_COLOR: [f32; 3] = [0.25, 0.55, 0.95];

/// Permutaciones de los 6 tetraedros de Coxeter-Freudenthal-Kuhn (CFK)
/// dentro de un cubo unitario con índices `idx(dx, dy, dz) = dx*4 + dy*2 + dz`.
const KUHN_TETRAHEDRA: [[usize; 4]; 6] = [
    [0, 4, 6, 7],
    [0, 4, 5, 7],
    [0, 2, 6, 7],
    [0, 2, 3, 7],
    [0, 1, 5, 7],
    [0, 1, 3, 7],
];

/// Construye la subdivisión cúbica uniforme de Coxeter-Freudenthal-Kuhn (CFK)
/// centrada en `[-half_extent, half_extent]^3` alineada a los pasos `step` de los ejes.
/// Cuando `include_simplices` es `true`, agrega en otro color las diagonales de caras
/// y diagonales principales que dividen cada cubo en 6 tetraedros (simplexos CFK).
pub fn spatial_subdivision(
    half_extent: f32,
    step: f32,
    include_simplices: bool,
) -> CpuLines {
    let half_cells = (half_extent / step).round().max(1.0) as i32;
    let bound = half_cells as f32 * step;
    let mut vertices = Vec::new();

    let mut push_segment = |a: [f32; 3], b: [f32; 3], color: [f32; 4]| {
        vertices.push(LineVertex { position: a, color });
        vertices.push(LineVertex { position: b, color });
    };

    // 1. Cubicación del espacio (ámbar): líneas alineadas a las subdivisiones de los ejes.
    for iu in -half_cells..=half_cells {
        let u = iu as f32 * step;
        for iv in -half_cells..=half_cells {
            let v = iv as f32 * step;
            let is_outer_edge = iu.abs() == half_cells && iv.abs() == half_cells;
            let color = if is_outer_edge {
                [0.95, 0.78, 0.30, 0.72]
            } else {
                [0.95, 0.78, 0.30, 0.28]
            };

            push_segment([-bound, u, v], [bound, u, v], color);
            push_segment([u, -bound, v], [u, bound, v], color);
            push_segment([u, v, -bound], [u, v, bound], color);
        }
    }

    // 2. Simplexos CFK (cian/celeste): diagonales de caras y diagonal principal (0,0,0)->(1,1,1).
    if include_simplices {
        let face_color = [0.25, 0.82, 0.95, 0.18];
        let body_color = [0.35, 0.90, 1.00, 0.34];

        for plane in -half_cells..=half_cells {
            let p = plane as f32 * step;
            for ia in -half_cells..half_cells {
                let a0 = ia as f32 * step;
                let a1 = (ia + 1) as f32 * step;
                for ib in -half_cells..half_cells {
                    let b0 = ib as f32 * step;
                    let b1 = (ib + 1) as f32 * step;

                    push_segment([p, a0, b0], [p, a1, b1], face_color);
                    push_segment([a0, p, b0], [a1, p, b1], face_color);
                    push_segment([a0, b0, p], [a1, b1, p], face_color);
                }
            }
        }

        for ix in -half_cells..half_cells {
            let x0 = ix as f32 * step;
            let x1 = (ix + 1) as f32 * step;
            for iy in -half_cells..half_cells {
                let y0 = iy as f32 * step;
                let y1 = (iy + 1) as f32 * step;
                for iz in -half_cells..half_cells {
                    let z0 = iz as f32 * step;
                    let z1 = (iz + 1) as f32 * step;

                    push_segment([x0, y0, z0], [x1, y1, z1], body_color);
                }
            }
        }
    }

    CpuLines::new(vertices)
}

#[derive(Clone, Copy)]
struct GridSample {
    pos: Vec3,
    val: f64,
}

/// Extrae una malla triangular de la isosuperficie `expr(x, y, z) = 0` dentro de
/// `[-half_extent, half_extent]^3` usando triangulación Coxeter-Freudenthal-Kuhn (CFK)
/// con normales exactas calculadas mediante diferenciación automática (`Dual3`).
pub fn extract_mesh(expr: &Expr, half_extent: f32, resolution: usize) -> CpuMesh {
    let n = resolution.max(2);
    let side = n + 1;
    let step = (2.0 * half_extent as f64) / n as f64;
    let min_coord = -(half_extent as f64);

    let mut grid = Vec::with_capacity(side * side * side);
    for ix in 0..side {
        let x = min_coord + ix as f64 * step;
        for iy in 0..side {
            let y = min_coord + iy as f64 * step;
            for iz in 0..side {
                let z = min_coord + iz as f64 * step;
                let (val, _) = expr.eval(x, y, z);
                grid.push(GridSample {
                    pos: Vec3::new(x as f32, y as f32, z as f32),
                    val,
                });
            }
        }
    }

    let grid_idx = |ix: usize, iy: usize, iz: usize| -> usize { (ix * side + iy) * side + iz };

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for ix in 0..n {
        for iy in 0..n {
            for iz in 0..n {
                let corners = [
                    grid[grid_idx(ix, iy, iz)],
                    grid[grid_idx(ix, iy, iz + 1)],
                    grid[grid_idx(ix, iy + 1, iz)],
                    grid[grid_idx(ix, iy + 1, iz + 1)],
                    grid[grid_idx(ix + 1, iy, iz)],
                    grid[grid_idx(ix + 1, iy, iz + 1)],
                    grid[grid_idx(ix + 1, iy + 1, iz)],
                    grid[grid_idx(ix + 1, iy + 1, iz + 1)],
                ];

                if !corners.iter().all(|c| c.val.is_finite()) {
                    continue;
                }
                let has_inside = corners.iter().any(|c| c.val <= 0.0);
                let has_outside = corners.iter().any(|c| c.val > 0.0);
                if !(has_inside && has_outside) {
                    continue;
                }

                for tet in KUHN_TETRAHEDRA {
                    triangulate_tetrahedron(
                        expr,
                        [
                            corners[tet[0]],
                            corners[tet[1]],
                            corners[tet[2]],
                            corners[tet[3]],
                        ],
                        &mut vertices,
                        &mut indices,
                    );
                }
            }
        }
    }

    CpuMesh::new(vertices, indices)
}

fn triangulate_tetrahedron(
    expr: &Expr,
    tet: [GridSample; 4],
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
) {
    let mut inside = [0usize; 4];
    let mut outside = [0usize; 4];
    let mut in_count = 0usize;
    let mut out_count = 0usize;

    for (idx, s) in tet.iter().enumerate() {
        if s.val <= 0.0 {
            inside[in_count] = idx;
            in_count += 1;
        } else {
            outside[out_count] = idx;
            out_count += 1;
        }
    }

    match in_count {
        0 | 4 => {}
        1 => {
            let i0 = tet[inside[0]];
            let p0 = interpolate_surface_vertex(expr, i0, tet[outside[0]]);
            let p1 = interpolate_surface_vertex(expr, i0, tet[outside[1]]);
            let p2 = interpolate_surface_vertex(expr, i0, tet[outside[2]]);
            push_oriented_triangle(p0, p1, p2, vertices, indices);
        }
        3 => {
            let o0 = tet[outside[0]];
            let p0 = interpolate_surface_vertex(expr, o0, tet[inside[0]]);
            let p1 = interpolate_surface_vertex(expr, o0, tet[inside[1]]);
            let p2 = interpolate_surface_vertex(expr, o0, tet[inside[2]]);
            push_oriented_triangle(p0, p1, p2, vertices, indices);
        }
        2 => {
            let i0 = tet[inside[0]];
            let i1 = tet[inside[1]];
            let o0 = tet[outside[0]];
            let o1 = tet[outside[1]];
            let p0 = interpolate_surface_vertex(expr, i0, o0);
            let p1 = interpolate_surface_vertex(expr, i0, o1);
            let p2 = interpolate_surface_vertex(expr, i1, o1);
            let p3 = interpolate_surface_vertex(expr, i1, o0);
            push_oriented_triangle(p0, p1, p2, vertices, indices);
            push_oriented_triangle(p0, p2, p3, vertices, indices);
        }
        _ => unreachable!(),
    }
}

fn interpolate_surface_vertex(expr: &Expr, a: GridSample, b: GridSample) -> Vertex {
    let denom = a.val - b.val;
    let t = if denom.abs() > 1e-12 {
        (a.val / denom).clamp(0.0, 1.0) as f32
    } else {
        0.5
    };
    let pos = a.pos.lerp(b.pos, t);
    let (_, grad) = expr.eval(pos.x as f64, pos.y as f64, pos.z as f64);
    let g = Vec3::new(grad[0] as f32, grad[1] as f32, grad[2] as f32);
    let normal = if g.is_finite() && g.length_squared() > 1e-12 {
        g.normalize()
    } else {
        Vec3::ZERO
    };

    Vertex {
        position: pos.to_array(),
        normal: normal.to_array(),
        color: SURFACE_COLOR,
    }
}

fn push_oriented_triangle(
    mut a: Vertex,
    mut b: Vertex,
    mut c: Vertex,
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
) {
    let pa = Vec3::from_array(a.position);
    let pb = Vec3::from_array(b.position);
    let pc = Vec3::from_array(c.position);
    let geom = (pb - pa).cross(pc - pa);
    if geom.length_squared() <= 1e-18 {
        return;
    }

    let geom_normal = geom.normalize();
    for v in [&mut a, &mut b, &mut c] {
        if Vec3::from_array(v.normal).length_squared() <= 1e-12 {
            v.normal = geom_normal.to_array();
        }
    }

    let avg_normal =
        Vec3::from_array(a.normal) + Vec3::from_array(b.normal) + Vec3::from_array(c.normal);
    if geom.dot(avg_normal) < 0.0 {
        std::mem::swap(&mut b, &mut c);
    }

    let base = vertices.len() as u32;
    vertices.extend_from_slice(&[a, b, c]);
    indices.extend_from_slice(&[base, base + 1, base + 2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfk_subdivision_separates_cubic_grid_and_simplices() {
        let half = 2.0_f32;
        let step = 1.0_f32;

        // 5x5 líneas por cada uno de los 3 ejes = 75 segmentos = 150 vértices.
        let cubic = spatial_subdivision(half, step, false);
        assert_eq!(cubic.vertices.len(), 150);
        assert!(cubic
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|&c| c.abs() <= half + 1e-6)));

        // Con simplexos CFK: 75 cúbicos + 240 diagonales de cara + 64 diagonales principales = 379 segmentos.
        let cfk = spatial_subdivision(half, step, true);
        assert_eq!(cfk.vertices.len(), 379 * 2);
        assert!(cfk
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|&c| c.abs() <= half + 1e-6)));
        assert_ne!(cfk.vertices[0].color, cfk.vertices[150].color);
    }

    #[test]
    fn cfk_extract_mesh_builds_unit_sphere_from_parsed_expr() {
        let expr = Expr::parse("x^2 + y^2 + z^2 - 1").unwrap();
        let mesh = extract_mesh(&expr, 2.0, 20);

        assert!(!mesh.vertices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));

        for v in &mesh.vertices {
            let p = Vec3::from_array(v.position);
            let n = Vec3::from_array(v.normal);
            assert!(p.is_finite() && n.is_finite());
            assert!((p.length() - 1.0).abs() < 0.08);
            assert!((n.length() - 1.0).abs() < 1e-4);
            assert!(p.dot(n) > 0.0, "la normal debe apuntar hacia afuera");
        }
    }

    #[test]
    fn cfk_extract_mesh_handles_empty_and_partial_domains_safely() {
        let empty = Expr::parse("x^2 + y^2 + z^2 + 4").unwrap();
        let empty_mesh = extract_mesh(&empty, 2.0, 12);
        assert!(empty_mesh.vertices.is_empty());
        assert!(empty_mesh.indices.is_empty());

        let partial = Expr::parse("sqrt(x) + y^2 + z^2 - 1").unwrap();
        let partial_mesh = extract_mesh(&partial, 2.0, 16);
        assert!(!partial_mesh.vertices.is_empty());
        assert!(partial_mesh
            .vertices
            .iter()
            .all(|v| v.position.iter().all(|c| c.is_finite())));
    }
}
