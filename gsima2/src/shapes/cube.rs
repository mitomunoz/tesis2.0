use crate::mesh::{CpuMesh, Vertex};

#[allow(dead_code)]
const DEFAULT_CUBE_COLOR: [f32; 3] = [0.92, 0.45, 0.25];

/// Cubo centrado en el origen con normales por cara para sombreado plano.
#[allow(dead_code)]
pub fn cube(size: f32) -> CpuMesh {
    let h = size * 0.5;

    let faces: [([[f32; 3]; 4], [f32; 3]); 6] = [
        // +Z (frente)
        (
            [[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]],
            [0.0, 0.0, 1.0],
        ),
        // -Z (atrás)
        (
            [[h, -h, -h], [-h, -h, -h], [-h, h, -h], [h, h, -h]],
            [0.0, 0.0, -1.0],
        ),
        // +X (derecha)
        (
            [[h, -h, h], [h, -h, -h], [h, h, -h], [h, h, h]],
            [1.0, 0.0, 0.0],
        ),
        // -X (izquierda)
        (
            [[-h, -h, -h], [-h, -h, h], [-h, h, h], [-h, h, -h]],
            [-1.0, 0.0, 0.0],
        ),
        // +Y (arriba)
        (
            [[-h, h, h], [h, h, h], [h, h, -h], [-h, h, -h]],
            [0.0, 1.0, 0.0],
        ),
        // -Y (abajo)
        (
            [[-h, -h, -h], [h, -h, -h], [h, -h, h], [-h, -h, h]],
            [0.0, -1.0, 0.0],
        ),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    for (corners, normal) in faces {
        let base = vertices.len() as u32;
        for position in corners {
            vertices.push(Vertex {
                position,
                normal,
                color: DEFAULT_CUBE_COLOR,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    CpuMesh::new(vertices, indices)
}
