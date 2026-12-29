use crate::mesh::{CpuMesh, Vertex};

const DEFAULT_TETRA_COLOR: [f32; 3] = [0.25, 0.55, 0.95];

/// Normales unitarias salientes de las 4 caras de un tetraedro regular centrado
/// en el origen con vértices en las esquinas alternas de un cubo `[-a, a]^3`.
pub(crate) const TETRA_FACE_NORMALS: [[f32; 3]; 4] = {
    // 1 / sqrt(3)
    const INV_SQRT3: f32 = 0.57735026;
    [
        [INV_SQRT3, INV_SQRT3, -INV_SQRT3],
        [INV_SQRT3, -INV_SQRT3, INV_SQRT3],
        [-INV_SQRT3, INV_SQRT3, INV_SQRT3],
        [-INV_SQRT3, -INV_SQRT3, -INV_SQRT3],
    ]
};

/// Tetraedro regular centrado en el origen con radio circunscrito `radius`
/// y normales por cara para sombreado plano.
pub fn tetrahedron(radius: f32) -> CpuMesh {
    let a = radius / 3.0_f32.sqrt();
    let v0 = [a, a, a];
    let v1 = [a, -a, -a];
    let v2 = [-a, a, -a];
    let v3 = [-a, -a, a];

    let faces: [([[f32; 3]; 3], [f32; 3]); 4] = [
        ([v0, v1, v2], TETRA_FACE_NORMALS[0]),
        ([v0, v3, v1], TETRA_FACE_NORMALS[1]),
        ([v0, v2, v3], TETRA_FACE_NORMALS[2]),
        ([v1, v3, v2], TETRA_FACE_NORMALS[3]),
    ];

    let mut vertices = Vec::with_capacity(12);
    let mut indices = Vec::with_capacity(12);

    for (corners, normal) in faces {
        let base = vertices.len() as u32;
        for position in corners {
            vertices.push(Vertex {
                position,
                normal,
                color: DEFAULT_TETRA_COLOR,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    CpuMesh::new(vertices, indices)
}
