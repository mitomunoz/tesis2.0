# Hoja de Ruta

Para evitar que el uso de agentes falle en la generación de toda la aplicación de una vez, la estrategia será avanzar en hitos pequeños y compilables

## Lista de Hitos a cumplir

1. Hito 1: La Ventana, la UI y la Cámara Orbital. **[COMPLETADO - base funcional con escena de prueba]**
   - Objetivo: Que compile una ventana con eframe + wgpu mostrando una esfera o un cubo de prueba, un campo de texto en egui para escribir la fórmula y controles de ratón para rotar y hacer zoom in / zoom out.
   - Estado actual: implementado en `gsima2/src/main.rs`, `gsima2/src/mesh.rs` y `gsima2/src/shapes/` (esfera + cubo intersectados, grilla XYZ con toggle, cámara orbital y tests unitarios en `shapes/mod.rs`).

2. Hito 2: El Parser y el Evaluador de f(x,y,z). **[PENDIENTE]**
   - Objetivo: Crear un módulo aislado (parser.rs) con pruebas unitarias (cargo test) que reciba un String como "x^2 + y^2 + z^2 - 1" y devuelva el valor escalar y el gradiente ∇ f (usando diferenciación automática con números duales).
  
3. Hito 3: El Octree Adaptativo y Extracción de Malla.
   - Objetivo: Implementar la subdivisión espacial en CPU (paralelizada con rayon) usando aritmética de intervalos o evaluación adaptativa para descartar regiones vacías, generando los vértices, normales e índices de triángulos (con Dual Contouring o Surface Nets).
  
4. Hito 4: Conexión Dinámica a GPU.
   - Objetivo: Conectar el botón "Graficar" de la UI para que regenere los buffers de vértices en wgpu en tiempo real cada vez que modifiques la ecuación o cambies la profundidad del octree.
