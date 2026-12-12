use glam::Vec3;

use crate::mesh::{CpuMesh, Vertex};

const DEFAULT_SPHERE_COLOR: [f32; 3] = [0.25, 0.55, 0.95];

/// Esfera UV centrada en el origen: malla de ejemplo. Más adelante se
/// sustituirá por la malla extraída de la función implícita (p. ej. con
/// marching cubes).
pub fn uv_sphere(radius: f32, stacks: u32, slices: u32) -> CpuMesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=stacks {
        let phi = i as f32 / stacks as f32 * std::f32::consts::PI;
        for j in 0..=slices {
            let theta = j as f32 / slices as f32 * std::f32::consts::TAU;
            let n = Vec3::new(phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin());
            vertices.push(Vertex {
                position: (n * radius).to_array(),
                normal: n.to_array(),
                color: DEFAULT_SPHERE_COLOR,
            });
        }
    }

    let stride = slices + 1;
    for i in 0..stacks {
        for j in 0..slices {
            let a = i * stride + j;
            let b = a + stride;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }

    CpuMesh::new(vertices, indices)
}
