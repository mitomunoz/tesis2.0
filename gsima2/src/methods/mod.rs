use crate::mesh::{CpuLines, LineVertex};
use crate::parser::Expr;
use crate::shapes::TestPrimitive;

pub mod cfk;
pub mod dual_contouring;
pub mod raymarching;

/// Métodos de extracción/renderizado disponibles en la aplicación.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMethod {
    Cfk,
    DualContouring,
    Raymarching,
}

impl RenderMethod {
    pub const ALL: [Self; 3] = [Self::Cfk, Self::DualContouring, Self::Raymarching];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cfk => "CFK (Malla 90s)",
            Self::DualContouring => "Dual Contouring (Malla adaptativa)",
            Self::Raymarching => "Raymarching GPU",
        }
    }
}

/// Geometría objetivo que la subdivisión espacial adaptativa debe envolver.
#[derive(Clone, Copy)]
pub enum SubdivisionTarget<'a> {
    Primitive(TestPrimitive),
    Formula(&'a Expr),
}

/// Genera las líneas de subdivisión espacial correspondientes al método activo.
pub fn spatial_subdivision(
    method: RenderMethod,
    target: SubdivisionTarget<'_>,
    half_extent: f32,
    step: f32,
    show_cfk_simplices: bool,
) -> CpuLines {
    match method {
        RenderMethod::Cfk => cfk::spatial_subdivision(half_extent, step, show_cfk_simplices),
        RenderMethod::DualContouring => {
            dual_contouring::spatial_subdivision(half_extent, step, target)
        }
        RenderMethod::Raymarching => raymarching::spatial_subdivision(half_extent),
    }
}

/// Emite las 12 aristas de una caja alineada a los ejes entre `min` y `max`.
pub(crate) fn push_wire_box(
    vertices: &mut Vec<LineVertex>,
    min: [f32; 3],
    max: [f32; 3],
    color: [f32; 4],
) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let edges = [
        // Cara inferior y = y0
        ([x0, y0, z0], [x1, y0, z0]),
        ([x1, y0, z0], [x1, y0, z1]),
        ([x1, y0, z1], [x0, y0, z1]),
        ([x0, y0, z1], [x0, y0, z0]),
        // Cara superior y = y1
        ([x0, y1, z0], [x1, y1, z0]),
        ([x1, y1, z0], [x1, y1, z1]),
        ([x1, y1, z1], [x0, y1, z1]),
        ([x0, y1, z1], [x0, y1, z0]),
        // Pilares verticales
        ([x0, y0, z0], [x0, y1, z0]),
        ([x1, y0, z0], [x1, y1, z0]),
        ([x1, y0, z1], [x1, y1, z1]),
        ([x0, y0, z1], [x0, y1, z1]),
    ];
    for (a, b) in edges {
        vertices.push(LineVertex { position: a, color });
        vertices.push(LineVertex { position: b, color });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_methods_include_all_three_variants() {
        assert_eq!(RenderMethod::ALL.len(), 3);
        assert!(RenderMethod::Cfk.label().contains("CFK"));
        assert!(RenderMethod::DualContouring
            .label()
            .contains("Dual Contouring"));
        assert!(RenderMethod::Raymarching.label().contains("Raymarching"));
    }
}
