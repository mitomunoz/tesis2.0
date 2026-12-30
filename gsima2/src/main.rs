mod history;
mod mesh;
mod methods;
mod parser;
mod shapes;

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use eframe::egui_wgpu::{self, CallbackResources, CallbackTrait, ScreenDescriptor};
use eframe::wgpu::{self, util::DeviceExt};
use glam::{Mat4, Vec3};

use history::FunctionHistory;
use mesh::{CpuLines, CpuMesh, LineVertex, Vertex, LINE_VERTEX_ATTRS, VERTEX_ATTRS};
use methods::{RenderMethod, SubdivisionTarget};
use parser::Expr;
use shapes::TestPrimitive;

// ---------------------------------------------------------------------------
// Shader (WGSL): iluminación Blinn-Phong con una luz direccional fija.
// Se invierte la normal si mira "hacia atrás", así la malla se ve bien por
// ambas caras (útil para superficies implícitas abiertas).
// ---------------------------------------------------------------------------
const SHADER: &str = r#"
struct Uniforms {
    view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    light_dir: vec4<f32>,
    grid_fade: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip = u.view_proj * vec4<f32>(in.position, 1.0);
    out.world_pos = in.position;
    out.normal = in.normal;
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    var n = normalize(in.normal);
    let v = normalize(u.eye.xyz - in.world_pos);
    if (dot(n, v) < 0.0) {
        n = -n;
    }
    let l = normalize(u.light_dir.xyz);
    let diffuse = max(dot(n, l), 0.0);
    let h = normalize(l + v);
    let spec = pow(max(dot(n, h), 0.0), 32.0);

    let color = in.color * (0.15 + 0.85 * diffuse) + vec3<f32>(0.35) * spec;
    return vec4<f32>(color, 1.0);
}

struct LineVsIn {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct LineVsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_line(in: LineVsIn) -> LineVsOut {
    var out: LineVsOut;
    out.clip = u.view_proj * vec4<f32>(in.position, 1.0);
    out.world_pos = in.position;
    out.color = in.color;
    return out;
}

@fragment
fn fs_line(in: LineVsOut) -> @location(0) vec4<f32> {
    let dist = length(in.world_pos);
    let fade = 1.0 - smoothstep(u.grid_fade.x, u.grid_fade.y, dist);
    return vec4<f32>(in.color.rgb, in.color.a * fade);
}

@fragment
fn fs_line_solid(in: LineVsOut) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

// ---------------------------------------------------------------------------
// Datos de GPU
// ---------------------------------------------------------------------------
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    light_dir: [f32; 4],
    grid_fade: [f32; 4],
}

struct GpuMesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

struct GpuLines {
    vertex_buffer: wgpu::Buffer,
    vertex_count: u32,
}

/// Recursos wgpu guardados en `callback_resources` de egui_wgpu.
struct Renderer3d {
    pipeline: wgpu::RenderPipeline,
    line_pipeline: wgpu::RenderPipeline,
    solid_line_pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform_buffer: wgpu::Buffer,
    meshes: Vec<GpuMesh>,
    grid: GpuLines,
    subdivision: GpuLines,
}

impl Renderer3d {
    fn create_line_pipeline(
        device: &wgpu::Device,
        pipeline_layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        target_format: wgpu::TextureFormat,
        label: &str,
        fragment_entry: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: "vs_line",
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<LineVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &LINE_VERTEX_ATTRS,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: fragment_entry,
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        })
    }

    fn new(
        device: &wgpu::Device,
        target_format: wgpu::TextureFormat,
        meshes: &[CpuMesh],
        grid: &CpuLines,
        subdivision: &CpuLines,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("implicit_viewer_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniform_buffer"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bind_group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("implicit_viewer_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &VERTEX_ATTRS,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(target_format.into())],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None, // doble cara
                ..Default::default()
            },
            // Debe coincidir con `depth_buffer: 32` de NativeOptions.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let line_pipeline = Self::create_line_pipeline(
            device,
            &pipeline_layout,
            &shader,
            target_format,
            "implicit_viewer_line_pipeline",
            "fs_line",
        );
        let solid_line_pipeline = Self::create_line_pipeline(
            device,
            &pipeline_layout,
            &shader,
            target_format,
            "implicit_viewer_solid_line_pipeline",
            "fs_line_solid",
        );

        let gpu_meshes = meshes
            .iter()
            .map(|mesh| Self::upload_mesh(device, mesh))
            .collect();
        let grid = Self::upload_lines(device, grid);
        let subdivision = Self::upload_lines(device, subdivision);

        Self {
            pipeline,
            line_pipeline,
            solid_line_pipeline,
            bind_group,
            uniform_buffer,
            meshes: gpu_meshes,
            grid,
            subdivision,
        }
    }

    fn upload_lines(device: &wgpu::Device, lines: &CpuLines) -> GpuLines {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("grid_vertex_buffer"),
            contents: bytemuck::cast_slice(&lines.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        GpuLines {
            vertex_buffer,
            vertex_count: lines.vertices.len() as u32,
        }
    }

    fn upload_mesh(device: &wgpu::Device, mesh: &CpuMesh) -> GpuMesh {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vertex_buffer"),
            contents: bytemuck::cast_slice(&mesh.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("index_buffer"),
            contents: bytemuck::cast_slice(&mesh.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        GpuMesh {
            vertex_buffer,
            index_buffer,
            index_count: mesh.indices.len() as u32,
        }
    }

    fn set_meshes(&mut self, device: &wgpu::Device, meshes: &[CpuMesh]) {
        self.meshes = meshes
            .iter()
            .map(|mesh| Self::upload_mesh(device, mesh))
            .collect();
    }

    fn set_grid(&mut self, device: &wgpu::Device, grid: &CpuLines) {
        self.grid = Self::upload_lines(device, grid);
    }

    fn set_subdivision(&mut self, device: &wgpu::Device, subdivision: &CpuLines) {
        self.subdivision = Self::upload_lines(device, subdivision);
    }
}

/// Callback que egui ejecuta dentro de su render pass.
struct Viewport3dCallback {
    uniforms: Uniforms,
    show_surface: bool,
    show_grid: bool,
    show_subdivision: bool,
}

impl CallbackTrait for Viewport3dCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get::<Renderer3d>() {
            queue.write_buffer(&res.uniform_buffer, 0, bytemuck::bytes_of(&self.uniforms));
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &CallbackResources,
    ) {
        // egui ya ajusta viewport y scissor al rectángulo del callback.
        if let Some(res) = callback_resources.get::<Renderer3d>() {
            if self.show_surface {
                render_pass.set_pipeline(&res.pipeline);
                render_pass.set_bind_group(0, &res.bind_group, &[]);
                for mesh in &res.meshes {
                    render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    render_pass
                        .set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }
            }

            for (lines, line_pipeline, visible) in [
                (&res.grid, &res.line_pipeline, self.show_grid),
                (&res.subdivision, &res.solid_line_pipeline, self.show_subdivision),
            ] {
                if visible && lines.vertex_count > 0 {
                    render_pass.set_pipeline(line_pipeline);
                    render_pass.set_bind_group(0, &res.bind_group, &[]);
                    render_pass.set_vertex_buffer(0, lines.vertex_buffer.slice(..));
                    render_pass.draw(0..lines.vertex_count, 0..1);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Cámara orbital y proyección de etiquetas
// ---------------------------------------------------------------------------
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.6,
            pitch: 0.4,
            distance: 4.0,
            target: Vec3::ZERO,
        }
    }
}

impl OrbitCamera {
    fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + self.distance * Vec3::new(cp * sy, sp, cp * cy)
    }

    fn view_proj(&self, aspect: f32) -> Mat4 {
        let eye = self.eye();
        let view = Mat4::look_at_rh(eye, self.target, Vec3::Y);
        let near = (self.distance * 0.01).clamp(0.0005, 0.1);
        let far = (self.distance * 25.0).max(100.0);
        let proj = Mat4::perspective_rh(45f32.to_radians(), aspect, near, far);
        proj * view
    }

    fn uniforms(&self, aspect: f32, grid_half: f32) -> Uniforms {
        let eye = self.eye();
        let light = Vec3::new(1.0, 1.5, 1.0).normalize();
        Uniforms {
            view_proj: self.view_proj(aspect).to_cols_array_2d(),
            eye: [eye.x, eye.y, eye.z, 1.0],
            light_dir: [light.x, light.y, light.z, 0.0],
            grid_fade: [grid_half * 0.65, grid_half, 0.0, 0.0],
        }
    }
}

/// Escala adaptativa de los ejes y la grilla según la distancia de cámara (Hito 1.2).
#[derive(Clone, Copy, Debug, PartialEq)]
struct AxisScale {
    /// Semirrango de las etiquetas numéricas (`[-extent, extent]`).
    extent: f32,
    /// Paso entre etiquetas sucesivas.
    step: f32,
    /// Semirrango de la grilla XYZ (`grid_half > extent`).
    grid_half: f32,
    /// Semirrango de la caja de subdivisión en 8 octantes (`[-subdivision_half, subdivision_half]^3`).
    subdivision_half: f32,
    /// Cantidad de subdivisiones por semieje (`extent / step`).
    ticks_per_side: i32,
    /// Decimales máximos al formatear etiquetas (`0` para enteros).
    decimals: usize,
}

impl AxisScale {
    fn from_camera_distance(distance: f32) -> Self {
        let visible_half = distance * (22.5_f32.to_radians()).tan();
        if visible_half <= 1.0 {
            let exp = visible_half.max(1e-5).log2().ceil().min(0.0) as i32;
            let extent = 2.0_f32.powi(exp);
            Self {
                extent,
                step: extent * 0.5,
                grid_half: extent * 1.25,
                subdivision_half: extent,
                ticks_per_side: 2,
                decimals: (-exp + 1) as usize,
            }
        } else if visible_half <= 5.0 {
            Self {
                extent: 5.0,
                step: 1.0,
                grid_half: 6.0,
                subdivision_half: 2.0,
                ticks_per_side: 5,
                decimals: 0,
            }
        } else {
            let exp = (visible_half / 5.0).log2().ceil().max(1.0) as i32;
            let factor = 2.0_f32.powi(exp);
            Self {
                extent: 5.0 * factor,
                step: factor,
                grid_half: 6.0 * factor,
                subdivision_half: 2.0 * factor,
                ticks_per_side: 5,
                decimals: 0,
            }
        }
    }
}

/// Formatea un valor numérico sobre un eje sin ceros superfluos ni ruido flotante.
fn format_axis_value(val: f64, decimals: usize) -> String {
    if val.abs() < 1e-12 {
        return "0".to_owned();
    }
    if decimals == 0 {
        return format!("{}", val.round() as i64);
    }
    let mut s = format!("{:.*}", decimals, val);
    if decimals >= 2 {
        while s.ends_with('0') && !s.ends_with(".0") {
            s.pop();
        }
    }
    s
}

/// Proyecta un punto 3D del espacio mundo a coordenadas 2D dentro de `rect`.
/// Devuelve `None` si queda detrás de la cámara o fuera del rectángulo visible.
fn project_world_to_screen(world: Vec3, view_proj: Mat4, rect: egui::Rect) -> Option<egui::Pos2> {
    let clip = view_proj * world.extend(1.0);
    if clip.w <= 1e-4 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if !(0.0..=1.0).contains(&ndc.z) {
        return None;
    }
    let x = rect.left() + (ndc.x * 0.5 + 0.5) * rect.width();
    let y = rect.top() + (0.5 - ndc.y * 0.5) * rect.height();
    let pos = egui::pos2(x, y);
    rect.contains(pos).then_some(pos)
}

/// Dibuja las etiquetas numéricas adaptativas (incluyendo el 0 en el origen) y X, Y, Z.
fn paint_axis_labels(
    painter: &egui::Painter,
    rect: egui::Rect,
    view_proj: Mat4,
    scale: AxisScale,
) {
    const AXES: [(Vec3, &str, [u8; 3]); 3] = [
        (Vec3::X, "X", [235, 95, 95]),
        (Vec3::Y, "Y", [95, 220, 120]),
        (Vec3::Z, "Z", [105, 160, 245]),
    ];

    if let Some(origin_pos) = project_world_to_screen(Vec3::ZERO, view_proj, rect) {
        painter.text(
            origin_pos + egui::vec2(0.0, 6.0),
            egui::Align2::CENTER_TOP,
            "0",
            egui::FontId::monospace(11.0),
            egui::Color32::from_rgba_unmultiplied(210, 210, 210, 185),
        );
    }

    let letter_offset = scale.extent + (scale.grid_half - scale.extent) * 0.6;

    for (dir, axis_name, [r, g, b]) in AXES {
        for i in -scale.ticks_per_side..=scale.ticks_per_side {
            if i == 0 {
                continue;
            }
            let val = i as f64 * scale.step as f64;
            let world = dir * val as f32;
            if let Some(pos) = project_world_to_screen(world, view_proj, rect) {
                let norm = i.abs() as f32 / scale.ticks_per_side as f32;
                let dist_fade = 1.0 - ((norm - 0.65) / 0.35).clamp(0.0, 1.0);
                let alpha = if i > 0 {
                    (145.0 + 85.0 * dist_fade) as u8
                } else {
                    (85.0 + 65.0 * dist_fade) as u8
                };
                painter.text(
                    pos + egui::vec2(0.0, -5.0),
                    egui::Align2::CENTER_BOTTOM,
                    format_axis_value(val, scale.decimals),
                    egui::FontId::monospace(11.0),
                    egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
                );
            }
        }

        if let Some(pos) = project_world_to_screen(dir * letter_offset, view_proj, rect) {
            painter.text(
                pos,
                egui::Align2::CENTER_CENTER,
                axis_name,
                egui::FontId::proportional(13.0),
                egui::Color32::from_rgb(r, g, b),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Aplicación
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SceneSource {
    Primitive(TestPrimitive),
    Formula,
}

struct ImplicitApp {
    expression: String,
    status: String,
    history: FunctionHistory,
    scene_source: SceneSource,
    parsed_expr: Option<Expr>,
    formula_version: u64,
    show_surface: bool,
    show_grid: bool,
    show_axis_numbers: bool,
    show_subdivision: bool,
    show_cfk_simplices: bool,
    render_method: RenderMethod,
    camera: OrbitCamera,
    last_grid_scale: (f32, f32),
    last_subdivision_state: (f32, f32, RenderMethod, SceneSource, u64, bool),
    render_state: egui_wgpu::RenderState,
}

/// Construye la figura de prueba seleccionada centrada en el origen.
fn build_primitive_meshes(primitive: TestPrimitive) -> Vec<CpuMesh> {
    vec![primitive.mesh()]
}

impl ImplicitApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let render_state = cc
            .wgpu_render_state
            .clone()
            .expect("Se requiere el backend wgpu (NativeOptions::renderer = Wgpu)");

        let primitive = TestPrimitive::Sphere;
        let scene_source = SceneSource::Primitive(primitive);
        let meshes = build_primitive_meshes(primitive);
        let camera = OrbitCamera::default();
        let axis_scale = AxisScale::from_camera_distance(camera.distance);
        let render_method = RenderMethod::Cfk;
        let show_cfk_simplices = true;
        let grid = shapes::xyz_grid(axis_scale.grid_half, axis_scale.step);
        let subdivision = methods::spatial_subdivision(
            render_method,
            SubdivisionTarget::Primitive(primitive),
            axis_scale.subdivision_half,
            axis_scale.step,
            show_cfk_simplices,
        );
        let renderer = Renderer3d::new(
            &render_state.device,
            render_state.target_format,
            &meshes,
            &grid,
            &subdivision,
        );
        render_state
            .renderer
            .write()
            .callback_resources
            .insert(renderer);

        Self {
            expression: "x^2 + y^2 + z^2 - 1".to_owned(),
            status: format!(
                "Listo. Mostrando figura de prueba ({}); pulsa 'Renderizar' para graficar la fórmula.",
                primitive.label()
            ),
            history: FunctionHistory::load_default(),
            scene_source,
            parsed_expr: None,
            formula_version: 0,
            show_surface: true,
            show_grid: true,
            show_axis_numbers: true,
            show_subdivision: true,
            show_cfk_simplices,
            render_method,
            camera,
            last_grid_scale: (axis_scale.grid_half, axis_scale.step),
            last_subdivision_state: (
                axis_scale.subdivision_half,
                axis_scale.step,
                render_method,
                scene_source,
                0,
                show_cfk_simplices,
            ),
            render_state,
        }
    }

    fn upload_meshes(&self, meshes: &[CpuMesh]) {
        let mut renderer = self.render_state.renderer.write();
        if let Some(res) = renderer.callback_resources.get_mut::<Renderer3d>() {
            res.set_meshes(&self.render_state.device, meshes);
        }
    }

    /// Parsea `self.expression`, reemplaza la figura de prueba por la malla
    /// extraída de `f(x, y, z) = 0` dentro del dominio activo y actualiza el estado.
    fn render(&mut self) {
        match Expr::parse(&self.expression) {
            Ok(expr) => {
                let axis_scale = AxisScale::from_camera_distance(self.camera.distance);
                let bound = axis_scale.subdivision_half;
                let mesh = methods::cfk::extract_mesh(&expr, bound, 32);
                let tri_count = mesh.indices.len() / 3;
                let vert_count = mesh.vertices.len();

                self.upload_meshes(&[mesh]);
                self.scene_source = SceneSource::Formula;
                self.parsed_expr = Some(expr);
                self.formula_version += 1;

                self.status = if tri_count == 0 {
                    format!(
                        "Sin superficie en [-{bound}..{bound}]³ para f(x,y,z) = {} (prueba hacer zoom out o ajustar la ecuación)",
                        self.expression
                    )
                } else {
                    let history_warn = self
                        .history
                        .record(&self.expression)
                        .err()
                        .map(|e| format!(" [no se pudo guardar historial: {e}]"))
                        .unwrap_or_default();
                    format!(
                        "Graficada f(x,y,z) = {} ({tri_count} triángulos, {vert_count} vértices) en [-{bound}..{bound}]³{history_warn}",
                        self.expression
                    )
                };
            }
            Err(err) => {
                self.status = format!("Error de sintaxis: {err}");
            }
        }
    }
}

impl eframe::App for ImplicitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.heading("Superficie implícita");
                ui.label("f(x, y, z) = 0");
                let expr_response = ui.add(
                    egui::TextEdit::singleline(&mut self.expression)
                        .desired_width(f32::INFINITY)
                        .hint_text("x^2 + y^2 + z^2 - 1"),
                );
                let enter_pressed =
                    expr_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let mut picked_from_history: Option<String> = None;
                ui.horizontal(|ui| {
                    if ui.button("Renderizar").clicked() || enter_pressed {
                        self.render();
                    }

                    let history_entries = self.history.entries();
                    let history_label = if history_entries.is_empty() {
                        "Historial (vacío)".to_owned()
                    } else {
                        format!("Historial ({})", history_entries.len())
                    };
                    ui.add_enabled_ui(!history_entries.is_empty(), |ui| {
                        egui::ComboBox::from_id_salt("function_history")
                            .selected_text(history_label)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for entry in history_entries {
                                    let selected = entry == self.expression.trim();
                                    if ui.selectable_label(selected, entry).clicked() {
                                        picked_from_history = Some(entry.clone());
                                    }
                                }
                            });
                    });
                });
                if let Some(formula) = picked_from_history {
                    self.expression = formula;
                    self.render();
                }

                ui.separator();
                ui.strong("Escena");
                ui.horizontal_wrapped(|ui| {
                    for primitive in TestPrimitive::ALL {
                        let source = SceneSource::Primitive(primitive);
                        if ui
                            .radio_value(&mut self.scene_source, source, primitive.label())
                            .clicked()
                        {
                            self.upload_meshes(&build_primitive_meshes(primitive));
                            self.status = format!(
                                "Figura de prueba: {} (validando grilla de {}).",
                                primitive.label(),
                                self.render_method.label()
                            );
                        }
                    }
                    if ui
                        .radio_value(&mut self.scene_source, SceneSource::Formula, "Fórmula f=0")
                        .clicked()
                    {
                        self.render();
                    }
                });

                ui.separator();
                ui.strong("Visualización");
                ui.checkbox(&mut self.show_surface, "Mostrar gráfica de la función");
                ui.checkbox(&mut self.show_grid, "Mostrar grilla XYZ");
                ui.checkbox(&mut self.show_axis_numbers, "Mostrar números en ejes XYZ");
                ui.checkbox(
                    &mut self.show_subdivision,
                    "Mostrar líneas de subdivisión del espacio",
                );
                let panel_scale = AxisScale::from_camera_distance(self.camera.distance);
                ui.small(format!(
                    "Escala ejes: [-{0} .. {0}] (paso {1}) | Subdivisión: [-{2} .. {2}]³",
                    format_axis_value(panel_scale.extent as f64, panel_scale.decimals),
                    format_axis_value(panel_scale.step as f64, panel_scale.decimals),
                    format_axis_value(panel_scale.subdivision_half as f64, panel_scale.decimals),
                ));

                ui.separator();
                ui.strong("Método de renderizado");
                for method in RenderMethod::ALL {
                    if ui
                        .radio_value(&mut self.render_method, method, method.label())
                        .changed()
                    {
                        self.status = format!(
                            "Método seleccionado: {} (integración pendiente en Hitos 3 y 4)",
                            self.render_method.label()
                        );
                    }
                    if method == RenderMethod::Cfk {
                        ui.indent("cfk_simplices_option", |ui| {
                            ui.add_enabled(
                                self.render_method == RenderMethod::Cfk,
                                egui::Checkbox::new(
                                    &mut self.show_cfk_simplices,
                                    "Mostrar simplexos (tetraedros)",
                                ),
                            );
                        });
                    }
                }

                ui.separator();
                ui.label(&self.status);
                ui.separator();
                ui.small("Clic izquierdo + arrastrar: rotar\nRueda del ratón: zoom");
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());

                // Entrada de cámara
                if response.dragged_by(egui::PointerButton::Primary) {
                    let d = response.drag_delta();
                    self.camera.yaw -= d.x * 0.01;
                    self.camera.pitch = (self.camera.pitch + d.y * 0.01).clamp(-1.5, 1.5);
                }
                if response.hovered() {
                    let scroll = ui.input(|i| i.raw_scroll_delta.y);
                    if scroll != 0.0 {
                        self.camera.distance =
                            (self.camera.distance * (-scroll * 0.002).exp()).clamp(0.02, 500.0);
                    }
                }

                // Actualizar grilla y subdivisión cuando cambia escala, método o escena
                let axis_scale = AxisScale::from_camera_distance(self.camera.distance);
                let grid_key = (axis_scale.grid_half, axis_scale.step);
                let sub_key = (
                    axis_scale.subdivision_half,
                    axis_scale.step,
                    self.render_method,
                    self.scene_source,
                    self.formula_version,
                    self.show_cfk_simplices,
                );
                if grid_key != self.last_grid_scale || sub_key != self.last_subdivision_state {
                    let target = match (self.scene_source, self.parsed_expr.as_ref()) {
                        (SceneSource::Primitive(primitive), _) => {
                            SubdivisionTarget::Primitive(primitive)
                        }
                        (SceneSource::Formula, Some(expr)) => SubdivisionTarget::Formula(expr),
                        (SceneSource::Formula, None) => {
                            SubdivisionTarget::Primitive(TestPrimitive::Sphere)
                        }
                    };
                    let mut renderer = self.render_state.renderer.write();
                    if let Some(res) = renderer.callback_resources.get_mut::<Renderer3d>() {
                        if grid_key != self.last_grid_scale {
                            let grid = shapes::xyz_grid(axis_scale.grid_half, axis_scale.step);
                            res.set_grid(&self.render_state.device, &grid);
                            self.last_grid_scale = grid_key;
                        }
                        if sub_key != self.last_subdivision_state {
                            let subdivision = methods::spatial_subdivision(
                                self.render_method,
                                target,
                                axis_scale.subdivision_half,
                                axis_scale.step,
                                self.show_cfk_simplices,
                            );
                            res.set_subdivision(&self.render_state.device, &subdivision);
                            self.last_subdivision_state = sub_key;
                        }
                    }
                }

                // Fondo + callback 3D
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_gray(24));

                let aspect = rect.width() / rect.height().max(1.0);
                let view_proj = self.camera.view_proj(aspect);
                let uniforms = self.camera.uniforms(aspect, axis_scale.grid_half);
                ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                    rect,
                    Viewport3dCallback {
                        uniforms,
                        show_surface: self.show_surface,
                        show_grid: self.show_grid,
                        show_subdivision: self.show_subdivision,
                    },
                ));

                if self.show_axis_numbers {
                    paint_axis_labels(&ui.painter_at(rect), rect, view_proj, axis_scale);
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        depth_buffer: 32,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("Superficies implícitas 3D"),
        ..Default::default()
    };

    eframe::run_native(
        "Superficies implícitas 3D",
        options,
        Box::new(|cc| Ok(Box::new(ImplicitApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_projects_to_viewport_center() {
        let cam = OrbitCamera::default();
        let rect = egui::Rect::from_min_size(egui::pos2(300.0, 0.0), egui::vec2(800.0, 600.0));
        let vp = cam.view_proj(rect.width() / rect.height());

        let center = project_world_to_screen(Vec3::ZERO, vp, rect)
            .expect("el origen debe ser visible en la cámara por defecto");
        assert!((center.x - rect.center().x).abs() < 1e-3);
        assert!((center.y - rect.center().y).abs() < 1e-3);
    }

    #[test]
    fn point_behind_camera_returns_none() {
        let cam = OrbitCamera::default();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let vp = cam.view_proj(rect.width() / rect.height());
        let behind = cam.eye() * 2.0;

        assert!(project_world_to_screen(behind, vp, rect).is_none());
    }

    #[test]
    fn axis_scale_splits_in_two_on_zoom_in_and_doubles_on_zoom_out() {
        let tan_half_fov = (22.5_f32.to_radians()).tan();

        // Base [-5..5] con paso 1 y subdivisión [-2..2]^3
        let base = AxisScale::from_camera_distance(4.0);
        assert_eq!(
            (base.extent, base.step, base.subdivision_half, base.decimals),
            (5.0, 1.0, 2.0, 0)
        );

        // Zoom-in dentro de [-1..1] -> [-1.0, -0.5, 0, 0.5, 1.0] y subdivisión [-1..1]^3
        let z1 = AxisScale::from_camera_distance(0.9 / tan_half_fov);
        assert_eq!(
            (z1.extent, z1.step, z1.subdivision_half, z1.decimals),
            (1.0, 0.5, 1.0, 1)
        );

        // Zoom-in dentro de [-0.5..0.5] -> paso 0.25 y subdivisión [-0.5..0.5]^3
        let z2 = AxisScale::from_camera_distance(0.45 / tan_half_fov);
        assert_eq!(
            (z2.extent, z2.step, z2.subdivision_half, z2.decimals),
            (0.5, 0.25, 0.5, 2)
        );

        // Zoom-in dentro de [-0.25..0.25] -> paso 0.125 y subdivisión [-0.25..0.25]^3
        let z3 = AxisScale::from_camera_distance(0.20 / tan_half_fov);
        assert_eq!(
            (z3.extent, z3.step, z3.subdivision_half, z3.decimals),
            (0.25, 0.125, 0.25, 3)
        );

        // Zoom-out más allá de [-5..5] -> [-10..10] paso 2 (subdivisión [-4..4]^3), luego [-20..20] paso 4 (subdivisión [-8..8]^3)
        let out1 = AxisScale::from_camera_distance(6.0 / tan_half_fov);
        assert_eq!(
            (out1.extent, out1.step, out1.subdivision_half, out1.decimals),
            (10.0, 2.0, 4.0, 0)
        );

        let out2 = AxisScale::from_camera_distance(12.0 / tan_half_fov);
        assert_eq!(
            (out2.extent, out2.step, out2.subdivision_half, out2.decimals),
            (20.0, 4.0, 8.0, 0)
        );
    }

    #[test]
    fn format_axis_value_handles_integers_and_dyadic_fractions() {
        assert_eq!(format_axis_value(0.0, 1), "0");
        assert_eq!(format_axis_value(-5.0, 0), "-5");
        assert_eq!(format_axis_value(-1.0, 1), "-1.0");
        assert_eq!(format_axis_value(0.5, 1), "0.5");
        assert_eq!(format_axis_value(-0.5, 2), "-0.5");
        assert_eq!(format_axis_value(0.25, 2), "0.25");
        assert_eq!(format_axis_value(-0.125, 3), "-0.125");
    }
}