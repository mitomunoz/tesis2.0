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
    ├── main.rs                # App egui, cámara orbital, pipelines wgpu y shaders WGSL
    ├── history.rs             # Persistencia de fórmulas en <profile>/.gsima/history
    ├── mesh.rs                # Tipos Vertex, CpuMesh, LineVertex, CpuLines
    ├── parser.rs              # Lexer, AST, evaluador f(x,y,z) y autodiff Dual3
    ├── methods/
    │   ├── mod.rs             # Enum RenderMethod, dispatch de subdivisión y push_wire_box
    │   ├── cfk.rs             # Cubicación 4×4×4 y simplexos (6 tetraedros) de CFK
    │   ├── dual_contouring.rs # Octree adaptativo recursivo y marcadores de vértices duales
    │   └── raymarching.rs     # Dominio delimitador para GPU Raymarching
    └── shapes/
        ├── mod.rs             # Enum TestPrimitive, re-exportaciones y tests unitarios
        ├── cube.rs            # Generador de cubo de prueba
        ├── sphere.rs          # Generador de esfera UV de prueba
        ├── tetrahedron.rs     # Generador de tetraedro regular de prueba
        └── grid.rs            # Generador de grilla XYZ
```

## 3. Componentes implementados

### `src/history.rs`
- `FunctionHistory` y `default_history_path()`: carga y guarda hasta 50 fórmulas únicas en `<HOME o USERPROFILE>/.gsima/history` en orden MRU (más reciente primero).
- `history::tests`: 2 pruebas unitarias verificando carga con archivo inexistente, deduplicación, orden MRU, tope de capacidad y recarga desde disco.

### `src/mesh.rs`
- `Vertex` (`position`, `normal`, `color` `[f32; 3]`) + `VERTEX_ATTRS` y `CpuMesh` (`vertices`, `indices`, `.with_color(...)`).
- `LineVertex` (`position` `[f32; 3]`, `color` `[f32; 4]`) + `LINE_VERTEX_ATTRS` y `CpuLines`.

### `src/parser.rs`
- `Dual3`: número dual multivariable `(val, grad: [f64; 3])` con aritmética exacta para suma, resta, producto, cociente, potencias constantes/variables y funciones trigonométricas, hiperbólicas, logarítmicas y CSG (`min`, `max`).
- `Expr` y `ParseError`: parser recursivo descendente con multiplicación implícita, normalización de ecuaciones `izq = der`, y métodos `Expr::parse`, `Expr::eval(x, y, z)` y `Expr::eval_dual(x, y, z)`.
- `parser::tests`: 7 pruebas unitarias verificando evaluación escalar y gradiente exacto, multiplicación implícita, precedencia unaria/potencias, funciones trascendentes vs. diferencias finitas, ecuaciones `=` y manejo de errores sintácticos.

### `src/shapes/`
- `TestPrimitive`: enum (`Sphere`, `Tetrahedron`) para alternar la figura de prueba en la UI y en la envolvente de Dual Contouring.
- `uv_sphere(radius, stacks, slices)`: malla de esfera de prueba.
- `tetrahedron(radius)` y `TETRA_FACE_NORMALS`: tetraedro regular centrado en el origen (12 vértices, 12 índices) con sombreado plano y normales unitarias salientes.
- `cube(size)`: malla de cubo de prueba (24 vértices, 36 índices; conservada para pruebas).
- `xyz_grid(half_extent, major_step)`: grilla de referencia espacial en líneas (con líneas menores a `major_step * 0.5` y marcas en Y cada `major_step`).
- `shapes::tests`: verifica índices válidos, intersección esfera-cubo en el origen, propiedades métricas/normales del tetraedro y cantidad par de vértices en `xyz_grid`.

### `src/methods/`
- `mod.rs`: define `RenderMethod` (`Cfk`, `DualContouring`, `Raymarching`), `SubdivisionTarget` (`Primitive` | `Formula`), despacha `spatial_subdivision(...)` y provee `push_wire_box` (con test unitario de variantes).
- `cfk.rs`: genera la cubicación `4×4×4` en ámbar y simplexos CFK en cian/celeste (`spatial_subdivision`), y extrae mallas triangulares de `Expr` con normales exactas `Dual3` (`extract_mesh`, 3 tests unitarios).
- `dual_contouring.rs`: construye un octree recursivo adaptativo (`OctreeCell`, `collect_octree_cells`) hasta profundidad 3 refinando las celdas que intersectan la primitiva activa (`box_intersects_sphere` / `box_intersects_tetrahedron`) o la fórmula ingresada (`box_intersects_formula`), marcando centros de hojas refinadas (4 tests unitarios).
- `raymarching.rs`: dibuja la caja delimitadora de 12 aristas del dominio (con test unitario).

### `src/main.rs`
- **Shader WGSL embebido (`SHADER`):**
  - `vs_main` / `fs_main`: iluminación Blinn-Phong con una luz direccional fija e inversión automática de normal si apunta hacia atrás (`dot(n, v) < 0.0`) para renderizar superficies abiertas por ambas caras.
  - `vs_line` / `fs_line`: dibujo de la grilla con desvanecimiento suave por distancia parametrizado mediante `u.grid_fade` (`smoothstep(u.grid_fade.x, u.grid_fade.y, dist)`).
  - `fs_line_solid`: fragment shader sin atenuación radial para las líneas de subdivisión espacial (`solid_line_pipeline`).
- **`Renderer3d`:**
  - `pipeline`: `TriangleList`, `cull_mode: None` (doble cara), `Depth32Float` (coincide con `depth_buffer: 32` en `NativeOptions`).
  - `line_pipeline` y `solid_line_pipeline`: `LineList` con `ALPHA_BLENDING` y `depth_write_enabled: false` (creados vía `create_line_pipeline`).
  - Buffers de GPU (`GpuMesh`, `GpuLines` para `grid` y `subdivision`, `Uniforms` con `view_proj`, `eye`, `light_dir`, `grid_fade`) y métodos `set_meshes`, `set_grid` y `set_subdivision` para actualizar geometría en caliente.
- **`OrbitCamera`, `AxisScale` y proyección de etiquetas:**
  - Control orbital mediante `yaw`, `pitch` (acotado entre `-1.5` y `1.5`), `distance` (acotado entre `0.02` y `500.0`) y `target` (`Vec3::ZERO`).
  - Proyección en perspectiva (`45°`, `near` y `far` adaptativos según `distance`) expuesta mediante `view_proj(aspect)`.
  - `AxisScale::from_camera_distance` y `format_axis_value`: calculan escala base `[-5..5]` (`subdivision_half = 2`), subdivisión diádica en zoom-in (`[-1..1]`, `[-0.5..0.5]`, `[-0.25..0.25]`, ... con `subdivision_half = extent`) y duplicación en zoom-out (`[-10..10]` / `4`, `[-20..20]` / `8`, ...).
  - `project_world_to_screen` y `paint_axis_labels`: proyectan el `0` en el origen, las subdivisiones adaptativas y letras `X`, `Y`, `Z` en los semiejes positivos sobre el `Painter` recortado al viewport 3D.
- **`ImplicitApp` (`eframe::App`):**
  - Panel lateral izquierdo (`"controls"`): campo de texto `f(x, y, z) = 0` (por defecto `"x^2 + y^2 + z^2 - 1"`), botón `"Renderizar"` (también activable con `Enter`), dropdown `"Historial (N)"` (`egui::ComboBox`) con las fórmulas guardadas, selector de `"Escena"` (`SceneSource`: `Esfera`, `Tetraedro` o `Fórmula f=0`), checkboxes (`show_surface`, `show_grid`, `show_axis_numbers`, `show_subdivision`), indicador de escala actual de ejes y subdivisión, selector de método de renderizado (`methods::RenderMethod`) con checkbox indentado `show_cfk_simplices` habilitado únicamente cuando el método es `CFK`, texto de estado y ayuda de controles.
  - Panel central 3D: integra `Viewport3dCallback` (`egui_wgpu::CallbackTrait`, controla dibujo de superficie, grilla y subdivisión espacial), captura arrastre primario (rotar) y rueda del ratón (zoom), actualiza la grilla y la subdivisión en GPU cuando cambia `AxisScale`, el método activo, la fuente de escena (`SceneSource` / `formula_version`) o `show_cfk_simplices`, y superpone las etiquetas de los ejes cuando `show_axis_numbers` está activo.
  - Pruebas unitarias en `tests` de `main.rs` verificando proyección 3D → 2D (centro y puntos detrás de cámara), `AxisScale` (zoom in/out) y `format_axis_value`.
  - *Pendiente:* `ImplicitApp::render()` ya genera mallas reales vía CFK (`methods::cfk::extract_mesh`) sobre el dominio `[-subdivision_half, subdivision_half]^3`; queda pendiente implementar el motor adaptativo paralelo con aritmética de intervalos / Dual Contouring (Hito 3) y el modo GPU Raymarching / regeneración reactiva al cambiar dominio o profundidad (Hito 4).

## 4. Qué falta por implementar (según `HojadeRuta.md`)

1. **Hito 3:** octree adaptativo paralelizado (`rayon`), aritmética de intervalos sobre el AST de `parser.rs` y extracción Dual Contouring (QEF) / Surface Nets.
2. **Hito 4:** regeneración dinámica por método activo (CFK adaptativo, Dual Contouring, GPU Raymarching) y controles de profundidad.
