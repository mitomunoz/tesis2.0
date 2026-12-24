# Hoja de Ruta

Para evitar que el uso de agentes falle en la generación de toda la aplicación de una vez, la estrategia será avanzar en hitos pequeños y compilables

## Lista de Hitos a cumplir

1. Hito 1: La Ventana, la UI y la Cámara Orbital. **[COMPLETADO - incluye Hitos 1.1 y 1.2]**
   - Objetivo: Que compile una ventana con eframe + wgpu mostrando una esfera o un cubo de prueba, un campo de texto en egui para escribir la fórmula y controles de ratón para rotar y hacer zoom in / zoom out.
   - Base implementada: ventana `eframe + wgpu`, escena de prueba (esfera + cubo intersectados), grilla XYZ, cámara orbital y tests unitarios en `gsima2/src/shapes/mod.rs`.
   - Ampliación Hito 1.1 (implementada en `gsima2/src/main.rs` y `gsima2/src/shapes/subdivision.rs`):
     - Checkbox `"Mostrar gráfica de la función"` para mostrar/ocultar las mallas de escena en `Viewport3dCallback`.
     - Checkbox `"Mostrar números en ejes XYZ"` que proyecta las subdivisiones numéricas, el `0` en el origen y letras `X`, `Y`, `Z` en los semiejes positivos mediante `project_world_to_screen` / `paint_axis_labels`.
     - Botones de radio para elegir el método de renderizado (`CFK (Malla 90s)`, `Dual Contouring (Malla adaptativa)`, `Raymarching GPU`); en Hito 1 actúa como selector de estado en UI, quedando pendiente su ejecución algorítmica real para los Hitos 3 y 4.
     - Checkbox `"Mostrar líneas de subdivisión del espacio"` para mostrar/ocultar la vista previa 3D de 8 octantes (`spatial_subdivision` sincronizada con la escala diádica de `AxisScale`: `[-2, 2]^3` en escala base, `[-1, 1]^3`, `[-0.5, 0.5]^3`, `[-0.25, 0.25]^3`, ... en zoom-in y `[-4, 4]^3`, `[-8, 8]^3`, ... en zoom-out), que en el Hito 3 se conectará a las celdas reales del octree adaptativo.
   - Ampliación Hito 1.2 **[COMPLETADO]**: Al acercarse (zoom in) dentro de rango `[-1..1]`, `AxisScale` divide el espacio diádicamente en 2 (`[-1.0, -0.5, 0, 0.5, 1.0]`, luego `[-0.5..0.5]` con paso `0.25`, `[-0.25..0.25]` con paso `0.125`, etc.), y al alejarse (zoom out) más allá de `[-5..5]` duplica el espacio (`[-10..10]`, `[-20..20]`, etc.), actualizando sincronizadamente las etiquetas, la grilla XYZ (con `Uniforms.grid_fade`) y las líneas de subdivisión espacial (`solid_line_pipeline`).

2. Hito 2: El Parser y el Evaluador de f(x,y,z). **[PENDIENTE]**
   - Objetivo: Crear un módulo aislado (parser.rs) con pruebas unitarias (cargo test) que reciba un String como "x^2 + y^2 + z^2 - 1" y devuelva el valor escalar y el gradiente ∇ f (usando diferenciación automática con números duales).
  
3. Hito 3: El Octree Adaptativo y Extracción de Malla.
   - Objetivo: Implementar la subdivisión espacial en CPU (paralelizada con rayon) usando aritmética de intervalos o evaluación adaptativa para descartar regiones vacías, generando los vértices, normales e índices de triángulos (con Dual Contouring o Surface Nets).
  
4. Hito 4: Conexión Dinámica a GPU.
   - Objetivo: Conectar el botón "Graficar" de la UI para que regenere los buffers de vértices en wgpu en tiempo real cada vez que modifiques la ecuación o cambies la profundidad del octree.
