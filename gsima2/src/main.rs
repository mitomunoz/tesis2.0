mod mesh;
mod shapes;

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use eframe::egui_wgpu::{self, CallbackResources, CallbackTrait, ScreenDescriptor};
use eframe::wgpu::{self, util::DeviceExt};
use glam::{Mat4, Vec3};

use mesh::{CpuLines, CpuMesh, LineVertex, Vertex, LINE_VERTEX_ATTRS, VERTEX_ATTRS};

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
    let fade = 1.0 - smoothstep(3.5, 6.0, dist);
    return vec4<f32>(in.color.rgb, in.color.a * fade);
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
    bind_group: wgpu::BindGroup,
    uniform_buffer: wgpu::Buffer,
    meshes: Vec<GpuMesh>,
    grid: GpuLines,
    subdivision: GpuLines,
}

impl Renderer3d {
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

        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("implicit_viewer_line_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_line",
                compilation_options: Default::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<LineVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &LINE_VERTEX_ATTRS,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_line",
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
        });

        let gpu_meshes = meshes
            .iter()
            .map(|mesh| Self::upload_mesh(device, mesh))
            .collect();
        let grid = Self::upload_lines(device, grid);
        let subdivision = Self::upload_lines(device, subdivision);

        Self {
            pipeline,
            line_pipeline,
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

            for (lines, visible) in [
                (&res.grid, self.show_grid),
                (&res.subdivision, self.show_subdivision),
            ] {
                if visible && lines.vertex_count > 0 {
                    render_pass.set_pipeline(&res.line_pipeline);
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
        let proj = Mat4::perspective_rh(45f32.to_radians(), aspect, 0.1, 100.0);
        proj * view
    }

    fn uniforms(&self, aspect: f32) -> Uniforms {
        let eye = self.eye();
        let light = Vec3::new(1.0, 1.5, 1.0).normalize();
        Uniforms {
            view_proj: self.view_proj(aspect).to_cols_array_2d(),
            eye: [eye.x, eye.y, eye.z, 1.0],
            light_dir: [light.x, light.y, light.z, 0.0],
        }
    }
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

/// Dibuja las unidades enteras (-5..=5, sin 0) y las letras X, Y, Z sobre el viewport 3D.
fn paint_axis_labels(painter: &egui::Painter, rect: egui::Rect, view_proj: Mat4) {
    const AXES: [(Vec3, &str, [u8; 3]); 3] = [
        (Vec3::X, "X", [235, 95, 95]),
        (Vec3::Y, "Y", [95, 220, 120]),
        (Vec3::Z, "Z", [105, 160, 245]),
    ];
    const MAX_UNIT: i32 = 5;

    for (dir, axis_name, [r, g, b]) in AXES {
        for unit in -MAX_UNIT..=MAX_UNIT {
            if unit == 0 {
                continue;
            }
            let world = dir * unit as f32;
            if let Some(pos) = project_world_to_screen(world, view_proj, rect) {
                let dist_fade = 1.0 - ((unit.abs() as f32 - 3.5) / 2.5).clamp(0.0, 1.0);
                let alpha = if unit > 0 {
                    (130.0 + 95.0 * dist_fade) as u8
                } else {
                    (75.0 + 70.0 * dist_fade) as u8
                };
                painter.text(
                    pos + egui::vec2(0.0, -5.0),
                    egui::Align2::CENTER_BOTTOM,
                    unit.to_string(),
                    egui::FontId::monospace(11.0),
                    egui::Color32::from_rgba_unmultiplied(r, g, b, alpha),
                );
            }
        }

        if let Some(pos) = project_world_to_screen(dir * 5.6, view_proj, rect) {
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
enum RenderMethod {
    Cfk,
    DualContouring,
    Raymarching,
}

impl RenderMethod {
    const ALL: [Self; 3] = [Self::Cfk, Self::DualContouring, Self::Raymarching];

    fn label(self) -> &'static str {
        match self {
            Self::Cfk => "CFK (Malla 90s)",
            Self::DualContouring => "Dual Contouring (Malla adaptativa)",
            Self::Raymarching => "Raymarching GPU",
        }
    }
}

struct ImplicitApp {
    expression: String,
    status: String,
    show_surface: bool,
    show_grid: bool,
    show_axis_numbers: bool,
    show_subdivision: bool,
    render_method: RenderMethod,
    camera: OrbitCamera,
    render_state: egui_wgpu::RenderState,
}

/// Construye las figuras de la escena centradas en el origen para que el cubo
/// y la esfera se intersecten entre sí.
fn build_scene_meshes() -> Vec<CpuMesh> {
    vec![
        shapes::uv_sphere(1.0, 48, 96).with_color([0.25, 0.55, 0.95]),
        shapes::cube(1.6).with_color([0.92, 0.45, 0.25]),
    ]
}

impl ImplicitApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let render_state = cc
            .wgpu_render_state
            .clone()
            .expect("Se requiere el backend wgpu (NativeOptions::renderer = Wgpu)");

        let meshes = build_scene_meshes();
        let grid = shapes::xyz_grid(6.0, 0.5);
        let subdivision = shapes::spatial_subdivision(1.8);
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
            status: "Listo. Escena de ejemplo: esfera y cubo intersectados.".to_owned(),
            show_surface: true,
            show_grid: true,
            show_axis_numbers: true,
            show_subdivision: true,
            render_method: RenderMethod::Cfk,
            camera: OrbitCamera::default(),
            render_state,
        }
    }

    /// TODO: parsear `self.expression`, evaluar f(x, y, z) y ejecutar el método
    /// seleccionado (`self.render_method`). Por ahora solo regenera las mallas
    /// de ejemplo para validar el flujo CPU -> GPU.
    fn render(&mut self) {
        let meshes = build_scene_meshes();
        let mut renderer = self.render_state.renderer.write();
        if let Some(res) = renderer.callback_resources.get_mut::<Renderer3d>() {
            res.set_meshes(&self.render_state.device, &meshes);
        }
        self.status = format!(
            "Expresión: f(x,y,z) = {} | Método: {} (parser y motores pendientes)",
            self.expression,
            self.render_method.label()
        );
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
                ui.add(
                    egui::TextEdit::singleline(&mut self.expression)
                        .desired_width(f32::INFINITY)
                        .hint_text("x^2 + y^2 + z^2 - 1"),
                );
                if ui.button("Renderizar").clicked() {
                    self.render();
                }

                ui.separator();
                ui.strong("Visualización");
                ui.checkbox(&mut self.show_surface, "Mostrar gráfica de la función");
                ui.checkbox(&mut self.show_grid, "Mostrar grilla XYZ");
                ui.checkbox(&mut self.show_axis_numbers, "Mostrar números en ejes XYZ");
                ui.checkbox(
                    &mut self.show_subdivision,
                    "Mostrar líneas de subdivisión del espacio",
                );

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
                            (self.camera.distance * (-scroll * 0.002).exp()).clamp(0.5, 50.0);
                    }
                }

                // Fondo + callback 3D
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_gray(24));

                let aspect = rect.width() / rect.height().max(1.0);
                let view_proj = self.camera.view_proj(aspect);
                let uniforms = self.camera.uniforms(aspect);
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
                    paint_axis_labels(&ui.painter_at(rect), rect, view_proj);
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
    fn render_methods_include_all_three_variants() {
        assert_eq!(RenderMethod::ALL.len(), 3);
        assert!(RenderMethod::Cfk.label().contains("CFK"));
        assert!(RenderMethod::DualContouring
            .label()
            .contains("Dual Contouring"));
        assert!(RenderMethod::Raymarching.label().contains("Raymarching"));
    }
}