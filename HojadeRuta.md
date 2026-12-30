# Hoja de Ruta

Para evitar que el uso de agentes falle en la generación de toda la aplicación de una vez, la estrategia será avanzar en hitos pequeños y compilables

## Lista de Hitos a cumplir

1. Hito 1: La Ventana, la UI y la Cámara Orbital. **[COMPLETADO - incluye Hitos 1.1 a 1.7]**
   - Objetivo: Que compile una ventana con eframe + wgpu mostrando una esfera o un cubo de prueba, un campo de texto en egui para escribir la fórmula y controles de ratón para rotar y hacer zoom in / zoom out.
   - Base implementada: ventana `eframe + wgpu`, escena de prueba (esfera o tetraedro seleccionables), grilla XYZ, cámara orbital y tests unitarios en `gsima2/src/shapes/mod.rs`.
   - Ampliación Hito 1.1 (implementada en `gsima2/src/main.rs`):
     - Checkbox `"Mostrar gráfica de la función"` para mostrar/ocultar las mallas de escena en `Viewport3dCallback`.
     - Checkbox `"Mostrar números en ejes XYZ"` que proyecta las subdivisiones numéricas, el `0` en el origen y letras `X`, `Y`, `Z` en los semiejes positivos mediante `project_world_to_screen` / `paint_axis_labels`.
     - Botones de radio para elegir el método de renderizado (`CFK (Malla 90s)`, `Dual Contouring (Malla adaptativa)`, `Raymarching GPU`); en Hito 1 actúa como selector de estado en UI, quedando pendiente su ejecución algorítmica real para los Hitos 3 y 4.
     - Checkbox `"Mostrar líneas de subdivisión del espacio"` para mostrar/ocultar la subdivisión 3D del método activo alineada a las etiquetas de los ejes (`[-2*step, 2*step]^3`), que en el Hito 3 se conectará a las celdas reales del octree adaptativo.
   - Ampliación Hito 1.2 **[COMPLETADO]**: Al acercarse (zoom in) dentro de rango `[-1..1]`, `AxisScale` divide el espacio diádicamente en 2 (`[-1.0, -0.5, 0, 0.5, 1.0]`, luego `[-0.5..0.5]` con paso `0.25`, `[-0.25..0.25]` con paso `0.125`, etc.), y al alejarse (zoom out) más allá de `[-5..5]` duplica el espacio (`[-10..10]`, `[-20..20]`, etc.), actualizando sincronizadamente las etiquetas, la grilla XYZ (con `Uniforms.grid_fade`) y las líneas de subdivisión espacial (`solid_line_pipeline`).
   - Ampliación Hito 1.3 **[COMPLETADO]**: La subdivisión espacial de CFK (`methods/cfk.rs`) genera una cubicación de `4×4×4` celdas alineadas exactamente al paso `step` de los ejes en ámbar y dibuja en cian/celeste las diagonales de caras y diagonales principales `(0,0,0)→(1,1,1)` que particionan cada cubo en 6 tetraedros (simplexos CFK); además la escena de ejemplo queda solo con la esfera para facilitar la lectura visual.
   - Ampliación Hito 1.4 **[COMPLETADO]**: Agregado checkbox `"Mostrar simplexos (tetraedros)"` indentado bajo el botón de radio `CFK (Malla 90s)` (`show_cfk_simplices`), habilitado únicamente cuando el método de renderizado activo es CFK.
   - Ampliación Hito 1.5 **[COMPLETADO]**: Separados los métodos de renderizado en `gsima2/src/methods/`:
     - `methods/mod.rs`: enum `RenderMethod`, dispatch común de `spatial_subdivision` y helper `push_wire_box`.
     - `methods/cfk.rs`: todo lo asociado a CFK (cubicación `4×4×4` y simplexos).
     - `methods/dual_contouring.rs`: subdivisión espacial adaptativa por octree recursivo (profundidad 1..3 refinando sobre la superficie activa `Sphere` o `Tetrahedron` de radio 1.0 con marcadores de vértices duales potenciales en las hojas).
     - `methods/raymarching.rs`: volumen delimitador del dominio de evaluación para GPU Raymarching.
   - Ampliación Hito 1.6 **[COMPLETADO]**: Agregado `gsima2/src/shapes/tetrahedron.rs` (`tetrahedron(radius)` y normales `TETRA_FACE_NORMALS`), enum `TestPrimitive` (`Sphere` / `Tetrahedron`) en `shapes/mod.rs`, selector `"Figura de prueba"` en la UI y evaluación adaptativa por aritmética de intervalos en `dual_contouring.rs` (`box_intersects_sphere` / `box_intersects_tetrahedron`) para validar que el octree envuelve correctamente la figura seleccionada.
   - Ampliación Hito 1.7 **[COMPLETADO]**: Agregado módulo `gsima2/src/history.rs` (`FunctionHistory`) y dropdown `"Historial (N)"` junto al botón `"Renderizar"`. Carga al iniciar desde `<HOME/USERPROFILE>/.gsima/history` (una fórmula por línea, orden MRU sin duplicados) y guarda automáticamente cada fórmula graficada exitosamente (`tri_count > 0`); seleccionar un elemento del dropdown lo carga y renderiza de inmediato.

2. Hito 2: El Parser y el Evaluador de f(x,y,z). **[COMPLETADO - incluye Ampliación 2.1]**
   - Objetivo: Crear un módulo aislado (parser.rs) con pruebas unitarias (cargo test) que reciba un String como "x^2 + y^2 + z^2 - 1" y devuelva el valor escalar y el gradiente ∇ f (usando diferenciación automática con números duales).
   - Implementado en `gsima2/src/parser.rs`: `Dual3`, `Expr::parse`, `Expr::eval`, `Expr::eval_dual`, soporte de multiplicación implícita, precedencia estándar, ecuaciones `izq = der`, funciones trigonométricas/hiperbólicas/CSG (`sin`, `cos`, `tan`, `sqrt`, `abs`, `exp`, `ln`, `log`, `min`, `max`, `pow`, etc.), validación en `ImplicitApp::render` y 7 pruebas unitarias.
   - Ampliación 2.1 **[COMPLETADO]**: Habilitado el selector de `"Escena"` (`Esfera`, `Tetraedro`, `Fórmula f=0`); al pulsar `"Renderizar"`, presionar Enter o elegir `"Fórmula f=0"`, `methods::cfk::extract_mesh(&expr, bound, 32)` extrae la malla de la función ingresada con normales analíticas `Dual3` reemplazando las figuras de prueba, mientras el octree de `dual_contouring.rs` también envuelve la fórmula mediante `SubdivisionTarget::Formula`.

3. Hito 3: El Octree Adaptativo y Extracción de Malla. **[PENDIENTE]**
   - Objetivo: Implementar la subdivisión espacial en CPU (paralelizada con rayon) usando aritmética de intervalos o evaluación adaptativa para descartar regiones vacías, generando los vértices, normales e índices de triángulos (con Dual Contouring o Surface Nets).
  
4. Hito 4: Conexión Dinámica a GPU.
   - Objetivo: Conectar el botón "Graficar" de la UI para que regenere los buffers de vértices en wgpu en tiempo real cada vez que modifiques la ecuación o cambies la profundidad del octree.
