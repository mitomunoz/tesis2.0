use bytemuck::{Pod, Zeroable};
use eframe::wgpu;

/// Vértice 3D con posición, normal y color base.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

pub const VERTEX_ATTRS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];

/// Malla indexada en CPU lista para subirse a buffers de GPU.
pub struct CpuMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl CpuMesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Self {
        Self { vertices, indices }
    }

    /// Asigna un color uniforme a todos los vértices de la malla.
    pub fn with_color(mut self, color: [f32; 3]) -> Self {
        for v in &mut self.vertices {
            v.color = color;
        }
        self
    }
}

/// Vértice para líneas 3D con color RGBA (el canal alfa controla la suavidad).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LineVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

pub const LINE_VERTEX_ATTRS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];

/// Lista de segmentos de línea (pares de vértices) en CPU.
pub struct CpuLines {
    pub vertices: Vec<LineVertex>,
}

impl CpuLines {
    pub fn new(vertices: Vec<LineVertex>) -> Self {
        Self { vertices }
    }
}
