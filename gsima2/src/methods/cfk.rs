use crate::mesh::{CpuLines, LineVertex};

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
}
