# Arquitectura actual (`gsima2`)

Este documento describe el estado real implementado del proyecto `implicit-viewer` dentro de `gsima2/`.

## 1. Stack y dependencias (`gsima2/Cargo.toml`)

- **Lenguaje:** Rust (edición 2021).
- **UI y ventana:** `eframe = "0.29"` con feature `wgpu` (re-exporta `wgpu` 22 como `eframe::wgpu`).
- **Álgebra lineal:** `glam = "0.29"` (`Mat4`, `Vec3`).
- **Serialización binaria hacia GPU:** `bytemuck = "1"` (`Pod`, `Zeroable`).
- **Perfil `dev`:** `opt-level = 1`.

## 2. Estructura de archivos fuente

```text
gsima2/
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── main.rs            # App egui, cámara orbital, pipelines wgpu y shaders WGSL
    ├── mesh.rs            # Tipos Vertex, CpuMesh, LineVertex, CpuLines
    └── shapes/
        ├── mod.rs         # Re-exportaciones y tests unitarios de geometría
        ├── cube.rs        # Generador de cubo de prueba
        ├── sphere.rs      # Generador de esfera UV de prueba
        ├── grid.rs        # Generador de grilla XYZ
        └── subdivision.rs # Vista previa 3D de subdivisión en 8 octantes
```

## 3. Componentes implementados

### `src/mesh.rs`
- `Vertex` (`position`, `normal`, `color` `[f32; 3]`) + `VERTEX_ATTRS` y `CpuMesh` (`vertices`, `indices`, `.with_color(...)`).
- `LineVertex` (`position` `[f32; 3]`, `color` `[f32; 4]`) + `LINE_VERTEX_ATTRS` y `CpuLines`.

### `src/shapes/`
- `uv_sphere(radius, stacks, slices)`: malla de esfera de prueba.
- `cube(size)`: malla de cubo de prueba (24 vértices, 36 índices).
- `xyz_grid(extent, step)`: grilla de referencia espacial en líneas.
- `spatial_subdivision(half_extent)`: caja 3D subdividida en 8 octantes (27 segmentos) como vista previa espacial del octree.
- `shapes::tests`: verifica índices válidos, intersección esfera-cubo en el origen, cantidad par de vértices en `xyz_grid` y los 27 segmentos dentro de límites en `spatial_subdivision`.

### `src/main.rs`
- **Shader WGSL embebido (`SHADER`):**
  - `vs_main` / `fs_main`: iluminación Blinn-Phong con una luz direccional fija e inversión automática de normal si apunta hacia atrás (`dot(n, v) < 0.0`) para renderizar superficies abiertas por ambas caras.
  - `vs_line` / `fs_line`: dibujo de la grilla con desvanecimiento suave por distancia (`smoothstep(3.5, 6.0, dist)`).
- **`Renderer3d`:**
  - `pipeline`: `TriangleList`, `cull_mode: None` (doble cara), `Depth32Float` (coincide con `depth_buffer: 32` en `NativeOptions`).
  - `line_pipeline`: `LineList` con `ALPHA_BLENDING` y `depth_write_enabled: false`.
  - Buffers de GPU (`GpuMesh`, `GpuLines` para `grid` y `subdivision`, `Uniforms` con `view_proj`, `eye`, `light_dir`) y método `set_meshes` para reemplazar mallas en caliente.
- **`OrbitCamera` y proyección de etiquetas:**
  - Control orbital mediante `yaw`, `pitch` (acotado entre `-1.5` y `1.5`), `distance` (entre `0.5` y `50.0`) y `target` (`Vec3::ZERO`).
  - Proyección en perspectiva (`45°`, `near = 0.1`, `far = 100.0`) expuesta mediante `view_proj(aspect)`.
  - `project_world_to_screen` y `paint_axis_labels`: proyectan unidades enteras (`-5..=5`, excluyendo `0`) y letras `X`, `Y`, `Z` en los semiejes positivos sobre el `Painter` recortado al viewport 3D.
- **`RenderMethod`:**
  - Enum con tres variantes (`Cfk`, `DualContouring`, `Raymarching`) mostrado mediante botones de radio en la UI.
- **`ImplicitApp` (`eframe::App`):**
  - Panel lateral izquierdo (`"controls"`): campo de texto `f(x, y, z) = 0` (por defecto `"x^2 + y^2 + z^2 - 1"`), botón `"Renderizar"`, checkboxes (`show_surface`, `show_grid`, `show_axis_numbers`, `show_subdivision`), selector de método de renderizado (`RenderMethod`), texto de estado y ayuda de controles.
  - Panel central 3D: integra `Viewport3dCallback` (`egui_wgpu::CallbackTrait`, controla dibujo de superficie, grilla y subdivisión espacial), captura arrastre primario (rotar) y rueda del ratón (zoom), y superpone las etiquetas de los ejes cuando `show_axis_numbers` está activo.
  - Pruebas unitarias en `tests` de `main.rs` verificando proyección 3D → 2D (centro y puntos detrás de cámara) y variantes de `RenderMethod`.
  - *Pendiente:* `ImplicitApp::render()` actualmente regenera la escena de ejemplo (esfera + cubo intersectados) e informa el método seleccionado, quedando pendiente la ejecución real de parser/motores.

## 4. Qué falta por implementar (según `HojadeRuta.md`)

1. **Hito 2:** módulo `parser.rs` (interpretar `f(x, y, z)` y calcular valor escalar + gradiente $\nabla f$ vía diferenciación automática con números duales) con pruebas unitarias.
2. **Hito 3:** octree adaptativo / aritmética de intervalos / extracción de malla (CFK / Dual Contouring / Surface Nets).
3. **Hito 4:** conectar el botón `"Renderizar"` a la generación real de malla (y posteriormente alternancia con GPU Raymarching).
