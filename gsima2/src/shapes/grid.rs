use crate::mesh::{CpuLines, LineVertex};

/// Construye la grilla del espacio XYZ con ejes coloreados (X rojo, Y verde, Z azul)
/// y líneas tenues en el plano XZ para mostrar el espacio de manera suave.
pub fn xyz_grid(half_extent: f32, step: f32) -> CpuLines {
    let mut vertices = Vec::new();
    let count = (half_extent / step).floor() as i32;

    let push_line = |verts: &mut Vec<LineVertex>, a: [f32; 3], b: [f32; 3], color: [f32; 4]| {
        verts.push(LineVertex { position: a, color });
        verts.push(LineVertex { position: b, color });
    };

    // Grilla en el plano XZ (y = 0), saltando los ejes centrales (i = 0).
    for i in -count..=count {
        if i == 0 {
            continue;
        }
        let coord = i as f32 * step;
        let is_major = (coord - coord.round()).abs() < 1e-4;

        // Líneas paralelas al eje X (tinte rojizo muy tenue).
        let x_alpha = if is_major { 0.18 } else { 0.08 };
        push_line(
            &mut vertices,
            [-half_extent, 0.0, coord],
            [half_extent, 0.0, coord],
            [0.72, 0.40, 0.40, x_alpha],
        );

        // Líneas paralelas al eje Z (tinte azulado muy tenue).
        let z_alpha = if is_major { 0.18 } else { 0.08 };
        push_line(
            &mut vertices,
            [coord, 0.0, -half_extent],
            [coord, 0.0, half_extent],
            [0.40, 0.54, 0.80, z_alpha],
        );
    }

    // Eje X (rojo): semieje negativo tenue, positivo más definido.
    push_line(
        &mut vertices,
        [-half_extent, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.88, 0.32, 0.32, 0.30],
    );
    push_line(
        &mut vertices,
        [0.0, 0.0, 0.0],
        [half_extent, 0.0, 0.0],
        [0.92, 0.34, 0.34, 0.72],
    );

    // Eje Y (verde): semieje negativo tenue, positivo más definido.
    push_line(
        &mut vertices,
        [0.0, -half_extent, 0.0],
        [0.0, 0.0, 0.0],
        [0.32, 0.80, 0.42, 0.30],
    );
    push_line(
        &mut vertices,
        [0.0, 0.0, 0.0],
        [0.0, half_extent, 0.0],
        [0.34, 0.86, 0.44, 0.72],
    );

    // Eje Z (azul): semieje negativo tenue, positivo más definido.
    push_line(
        &mut vertices,
        [0.0, 0.0, -half_extent],
        [0.0, 0.0, 0.0],
        [0.34, 0.56, 0.92, 0.30],
    );
    push_line(
        &mut vertices,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, half_extent],
        [0.36, 0.60, 0.96, 0.72],
    );

    // Marcas suaves en unidades enteras a lo largo del eje Y.
    let max_unit = half_extent.floor() as i32;
    let tick = 0.07;
    for y in -max_unit..=max_unit {
        if y == 0 {
            continue;
        }
        let yf = y as f32;
        push_line(
            &mut vertices,
            [-tick, yf, 0.0],
            [tick, yf, 0.0],
            [0.34, 0.86, 0.44, 0.25],
        );
        push_line(
            &mut vertices,
            [0.0, yf, -tick],
            [0.0, yf, tick],
            [0.34, 0.86, 0.44, 0.25],
        );
    }

    CpuLines::new(vertices)
}
