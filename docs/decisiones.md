# Registro de Decisiones de Diseño (ADRs)

Aquí se registran las definiciones técnicas y acuerdos relevantes tomados en conversaciones del equipo con asistentes de IA, para que no se pierdan entre sesiones ni entre máquinas.

---

## DEC-001: Stack tecnológico Rust + wgpu + egui (`eframe`)
- **Fecha:** Semana 1 (inicio del proyecto).
- **Contexto:** Se busca reimplementar una tesis de los años 90 originalmente hecha en C++ y OpenGL para graficar superficies implícitas $f(x,y,z)=0$ con interacción 3D.
- **Decisión:** Usar **Rust + `wgpu` + `eframe`/`egui`**.
- **Motivo:** Seguridad de memoria, rendimiento nativo comparable a C++, acceso directo a shaders modernos (WGSL / Compute Shaders) y posibilidad futura de compilar a WebAssembly.

## DEC-002: Usar `eframe::wgpu` en lugar de declarar `wgpu` aparte
- **Fecha:** Semana 1 (`gsima2/Cargo.toml`).
- **Decisión:** Habilitar la feature `"wgpu"` en `eframe = "0.29"` y consumir `eframe::wgpu` y `eframe::egui_wgpu` en todo el código.
- **Motivo:** `eframe 0.29` usa internamente `wgpu 22`; re-exportarlo evita incompatibilidades de versiones entre crates.

## DEC-003: Desarrollo incremental por hitos pequeños y compilables
- **Fecha:** Semana 1 (`HojadeRuta.md`).
- **Decisión:** Dividir el avance en hitos acotados (1: ventana/cámara, 2: parser/autodiff, 3: octree/malla, 4: conexión dinámica GPU), verificando compilación y pruebas en cada paso.
- **Motivo:** Evitar que los agentes de IA fallen al intentar generar toda la aplicación de una sola vez.

## DEC-004: Paralelo entre extracción de malla (CFK / Dual Contouring) y GPU Raymarching
- **Fecha:** Semana 1 (`README.md`).
- **Decisión:** Mantener el enfoque clásico/adaptativo (triangulación Coxeter-Freudenthal-Kuhn usada en la tesis de los 90, junto con técnicas modernas como Dual Contouring y aritmética de intervalos sobre octrees) y compararlo con renderizado directo por GPU Raymarching, permitiendo alternar entre modos.
- **Motivo:** Contrastar el estado del arte de los años 90 frente a las capacidades actuales de GPU.

## DEC-005: Gradientes exactos con diferenciación automática (números duales)
- **Fecha:** Semana 1 (`README.md`, `HojadeRuta.md`).
- **Decisión:** Calcular $\nabla f = (\frac{\partial f}{\partial x}, \frac{\partial f}{\partial y}, \frac{\partial f}{\partial z})$ usando diferenciación automática directa con números duales en el evaluador.
- **Motivo:** Evitar errores numéricos de aproximación por diferencias finitas y obtener normales exactas para iluminación y algoritmos como Dual Contouring.

## DEC-006: Memoria viva del proyecto versionada en Git
- **Fecha:** 2026-12-12.
- **Contexto:** Los chats de Antigravity se almacenan localmente por usuario/máquina; al colaborar entre dos personas desde distintas computadoras, el historial conversacional no viaja automáticamente con el código.
- **Decisión:** Centralizar reglas en `AGENTS.md`, el estado del código en `docs/arquitectura.md`, las decisiones en `docs/decisiones.md`, los hitos en `HojadeRuta.md` y el protocolo de cierre de sesión en `.agents/skills/cierre-sesion/SKILL.md`.
- **Motivo:** Garantizar que cualquier colaborador (y su instancia de Antigravity tras `git pull`) tenga contexto completo e inmediato.

## DEC-007: Tres métodos seleccionables en la UI (CFK, Dual Contouring y Raymarching GPU)
- **Fecha:** 2026-12-12.
- **Contexto:** Al ampliar la UI del Hito 1 se necesita un selector con botones de radio para alternar entre el enfoque histórico de la tesis y los enfoques modernos.
- **Decisión:** El selector ofrecerá tres opciones explícitas:
  1. `CFK (Malla 90s)` — triangulación Coxeter-Freudenthal-Kuhn (por defecto como línea base histórica).
  2. `Dual Contouring (Malla adaptativa)` — extracción adaptativa sobre octree con gradientes.
  3. `Raymarching GPU` — renderizado directo sin malla en shader.
- **Motivo:** Permitir comparar en una misma interfaz el método clásico de los años 90, la extracción moderna de mallas adaptativas y el renderizado directo por GPU. En el Hito 1 solo actualiza el estado de la UI; la implementación de cada motor se conectará en Hitos 3 y 4.

## DEC-008: Etiquetas numéricas enteras en ejes XYZ mediante proyección 3D → 2D en `egui`
- **Fecha:** 2026-12-12.
- **Contexto:** Se requiere mostrar u ocultar las subdivisiones numéricas de los ejes X, Y, Z dentro del viewport 3D.
- **Decisión:** Mostrar únicamente unidades enteras (`-5` a `5`, excluyendo el `0`) más las letras `X`, `Y`, `Z` en los extremos positivos de cada eje, proyectando sus coordenadas del mundo 3D al rectángulo del viewport mediante la matriz `view_proj` y dibujándolas con `egui::Painter` recortado al viewport.
- **Motivo / Alternativas descartadas:** Se descartó generar geometría 3D de fuentes vectoriales o atlas de texturas en `wgpu` en esta etapa para mantener el renderizador simple y garantizar texto nítido independiente del zoom.

## DEC-009: Vista previa de subdivisión espacial en 8 octantes para Hito 1
- **Fecha:** 2026-12-12 (actualizado 2026-12-24).
- **Contexto:** Se agregó en `HojadeRuta.md` un control para mostrar/ocultar líneas de subdivisión del espacio 3D antes de implementar el octree adaptativo del Hito 3, y posteriormente se pidió sincronizarlo con la escala diádica del Hito 1.2.
- **Decisión:** Dibujar en Hito 1 una caja delimitadora subdividida en 8 octantes (27 segmentos: aristas externas más marcadas y subdivisiones internas más tenues) mediante `shapes::spatial_subdivision` usando un pipeline sin atenuación radial (`solid_line_pipeline` / `fs_line_solid`) para que sus esquinas nunca desaparezcan, escalada por `AxisScale.subdivision_half` (`2.0` en escala base, `1.0 / 0.5 / 0.25 / ...` en zoom-in, `4.0 / 8.0 / ...` en zoom-out).
- **Motivo:** Dar una referencia visual continua y diádicamente alineada con los ejes del particionado espacial que luego será reemplazada por las celdas adaptativas reales del octree en el Hito 3.

## DEC-010: Escala diádica adaptativa de ejes, grilla y subdivisión por nivel de zoom (Hito 1.2)
- **Fecha:** 2026-12-24.
- **Contexto:** Al hacer zoom in profundo o zoom out lejano, las etiquetas fijas `[-5..5]`, la caja fija de subdivisión y el desvanecimiento fijo `3.5..6.0` del shader dejaban al usuario sin referencias métricas del espacio visible.
- **Decisión:**
  - Calcular `visible_half = distance * tan(22.5°)` desde la cámara (`fov = 45°`):
    - Si `1.0 < visible_half <= 5.0`: escala base `[-5..5]` con paso `1` y caja de subdivisión `[-2..2]^3`.
    - Si `visible_half <= 1.0`: subdivisión diádica en potencias de 2 (`extent = 2^k` con `k <= 0`, `step = extent / 2`, `subdivision_half = extent`), mostrando `[-1.0, -0.5, 0, 0.5, 1.0]`, luego `[-0.5, -0.25, 0, 0.25, 0.5]`, `[-0.25, -0.125, 0, 0.125, 0.25]`, etc.
    - Si `visible_half > 5.0`: duplicación sucesiva (`[-10..10]` paso `2` y `subdivision_half = 4`, `[-20..20]` paso `4` y `subdivision_half = 8`, etc.).
  - Ampliar el rango de zoom de la cámara a `[0.02, 500.0]` con planos `near`/`far` adaptativos.
  - Regenerar la grilla `xyz_grid` y la subdivisión `spatial_subdivision` únicamente cuando cambia el nivel de escala y parametrizar `grid_fade` en `Uniforms` para que `fs_line` acompañe la escala actual.
- **Motivo:** Mantener coherencia visual entre grilla, caja de subdivisión en 8 octantes, etiquetas numéricas (incluido el `0` en el origen) y profundidad de cámara sin realocar buffers GPU en cada frame.

## DEC-011: Cubicación 4×4×4 alineada a ejes y visualización de simplexos CFK (Hito 1.3)
- **Fecha:** 2026-12-27.
- **Contexto:** Se pidió alinear la subdivisión espacial con las subdivisiones de los ejes coordenados, distinguir visualmente los simplexos (tetraedros) del modo **CFK** frente a la cubicación y simplificar la escena de prueba a solo la esfera.
- **Decisión:**
  - Usar un sub-cubo centrado `[-2*step, 2*step]^3` dividido por `step` (`4×4×4 = 64` celdas cúbicas), de modo que sus líneas coincidan siempre con las etiquetas `{-2*step, -step, 0, +step, +2*step}` en todos los niveles de zoom.
  - Dibujar la cubicación en **ámbar** (`75` segmentos) y, únicamente cuando esté activo `RenderMethod::Cfk`, dibujar en **cian/celeste** las diagonales de caras deduplicadas (`240` segmentos) y las diagonales principales `(0,0,0)→(1,1,1)` (`64` segmentos) correspondientes a la triangulación de 6 tetraedros de Coxeter-Freudenthal-Kuhn.
  - Dejar únicamente la esfera unitaria en `build_scene_meshes()` (manteniendo `shapes/cube.rs` para pruebas unitarias).
- **Motivo:** Evitar saturación visual de un volumen `10×10×10` completo, mostrar con claridad la diferencia geométrica entre celdas cúbicas y simplexos CFK, y evitar que un cubo sólido tape la estructura espacial.

## DEC-012: Modularización de métodos de renderizado en `src/methods/` y octree base de Dual Contouring (Hitos 1.4 y 1.5)
- **Fecha:** 2026-12-27.
- **Contexto:** Al iniciar el trabajo hacia Dual Contouring y agregar el control específico de simplexos bajo CFK, mantener toda la lógica espacial en `shapes/subdivision.rs` y `main.rs` mezclaba conceptos de distintos algoritmos.
- **Decisión:**
  - Mover todo lo relacionado con métodos de renderizado a `gsima2/src/methods/`:
    - `mod.rs`: `RenderMethod`, dispatcher `spatial_subdivision(...)` y `push_wire_box`.
    - `cfk.rs`: cubicación uniforme y simplexos CFK (controlados en la UI por el checkbox `"Mostrar simplexos (tetraedros)"` habilitado solo cuando está activo `RenderMethod::Cfk`).
    - `dual_contouring.rs`: octree recursivo adaptativo (`OctreeCell`, `collect_octree_cells`) con profundidad `1..=3` que refina las celdas que intersectan la superficie activa (`Sphere` o `Tetrahedron` de radio `1.0`) y dibuja marcadores en el centro de las hojas refinadas como adelanto de los vértices duales QEF.
    - `raymarching.rs`: caja delimitadora del dominio de raymarching.
- **Motivo:** Dejar separadas las implementaciones de cada método desde el Hito 1 para que los Hitos 3 y 4 agreguen la extracción de malla y shaders sin acoplar CFK, Dual Contouring y Raymarching.

## DEC-013: Selector de primitivas (Esfera / Tetraedro) y validación por aritmética de intervalos en el octree (Hito 1.6)
- **Fecha:** 2026-12-28.
- **Contexto:** Para validar visualmente que el octree de Dual Contouring envuelve distintas geometrías y no solo una esfera fija, se necesitaba alternar entre dos primitivas: esfera y tetraedro regular.
- **Decisión:**
  - Implementar `tetrahedron(radius)` en `gsima2/src/shapes/tetrahedron.rs` (4 caras triangulares con normales salientes `TETRA_FACE_NORMALS` y vértices a radio `1.0`) y `TestPrimitive` (`Sphere`, `Tetrahedron`) en `shapes/mod.rs`.
  - Evaluar la intersección del octree con el tetraedro mediante aritmética de intervalos sobre los 4 semiespacios `max_k(n_k · p - R/3) = 0` combinada con descarte rápido por esfera circunscrita (`min_dist_sq <= R^2`) para eliminar falsos positivos en esquinas lejanas.
- **Motivo:** Validar con geometría plana y aristas agudas el refinamiento adaptativo del octree usando el mismo principio de aritmética de intervalos que se generalizará en los Hitos 2 y 3.

## DEC-014: Parser recursivo descendente con diferenciación automática `Dual3` en `f64` (Hito 2)
- **Fecha:** 2026-12-29.
- **Contexto:** El Hito 2 requiere interpretar expresiones matemáticas `f(x, y, z)` en un módulo aislado (`parser.rs`) que calcule simultáneamente el valor escalar y el gradiente exacto $\nabla f$.
- **Decisión:**
  - Implementar un lexer y parser recursivo descendente propio sin dependencias externas en `gsima2/src/parser.rs` (`Expr::parse`, `ParseError` con posición, `Dual3`).
  - Evaluar en `f64` para mantener precisión numérica en derivadas parciales y conversiones futuras.
  - Soportar multiplicación implícita (`2x`, `2(x+1)`, `x y`), exponentes asociativos a la derecha con precedencia superior al menos unario (`-x^2` = `-(x^2)` y `x^-2` = `x^(-2)`), ecuaciones `izq = der` (normalizadas a `izq - der`), constantes (`pi`, `tau`, `e`) y funciones (`sin`/`sen`, `cos`, `tan`, `sqrt`, `abs`, `exp`, `ln`, `log`, `sinh`, `cosh`, `tanh`, `asin`, `acos`, `atan`, `pow`, `min`, `max`).
  - Manejar exponentes constantes en `Dual3::pow` directamente con `powi`/`powf` en lugar de `exp(v * ln(u))` para evitar `NaN` en bases negativas o nulas (como `x^2` en `x <= 0`).
  - Conectar `Expr::parse` al botón `"Renderizar"` de `ImplicitApp` para validar la expresión.
- **Motivo:** Evitar cajas negras o dependencias pesadas, garantizar gradientes exactos sin diferencias finitas y dejar el AST (`Node`) listo para evaluar aritmética de intervalos en el Hito 3.

## DEC-015: Reemplazo de primitivas de prueba por malla extraída desde `Expr` (Ampliación 2.1)
- **Fecha:** 2026-12-29.
- **Contexto:** Se pidió reemplazar la esfera y el tetraedro de prueba por la evaluación real de la función ingresada en el campo de texto antes de completar el octree adaptativo paralelo (Hito 3) y el motor Dual Contouring/Raymarching (Hito 4).
- **Decisión:**
  - Introducir `SceneSource` (`Primitive(TestPrimitive)` | `Formula`) en `ImplicitApp` para conservar las primitivas de validación de grillas y habilitar el reemplazo inmediato al pulsar `"Renderizar"`, presionar `Enter` o seleccionar `"Fórmula f=0"`.
  - Implementar `methods::cfk::extract_mesh(expr, half_extent, resolution)` (triangulación de 6 tetraedros CFK por celda sobre `[-subdivision_half, subdivision_half]^3` a resolución `32³`) usando `expr.eval(...)` para obtener posiciones interpoladas y normales exactas `Dual3`, descartando celdas con valores no finitos (`NaN`/`inf`) y orientando el devanado de triángulos con el gradiente.
  - Agregar `SubdivisionTarget` (`Primitive` | `Formula`) en `methods/mod.rs` y `box_intersects_formula` en `dual_contouring.rs` (muestreo `3×3×3` preliminar) para que el octree envuelva también cualquier fórmula ingresada mientras llega la aritmética de intervalos del Hito 3.
- **Motivo:** Permitir visualizar superficies implícitas arbitrarias desde hoy usando el pipeline CFK y el parser con `Dual3`, sin adelantar prematuramente las dependencias (`rayon`) ni la complejidad QEF del Hito 3.

## DEC-016: Historial persistente de fórmulas en `<profile>/.gsima/history` (Hito 1.7)
- **Fecha:** 2026-12-30.
- **Contexto:** Se requiere recordar entre sesiones las fórmulas `f(x, y, z) = 0` ingresadas por el usuario y seleccionarlas rápidamente desde un dropdown en la UI.
- **Decisión:**
  - Implementar `FunctionHistory` en `gsima2/src/history.rs` sin dependencias externas (`std::fs`), guardando texto plano UTF-8 con una fórmula por línea en `<HOME o USERPROFILE>/.gsima/history` (tope de 50 entradas, orden MRU sin duplicados).
  - Registrar una entrada únicamente cuando `Expr::parse` tiene éxito **y** la extracción genera una superficie no vacía (`tri_count > 0`) para no contaminar el historial con fórmulas inválidas o vacías.
  - Mostrar un `egui::ComboBox` junto al botón `"Renderizar"` que carga y renderiza automáticamente la fórmula elegida.
- **Motivo:** Mantener cero dependencias nuevas, compatibilidad macOS/Linux/Windows y aislamiento de archivos locales de usuario fuera del repositorio Git.

---

### Plantilla para nuevas decisiones

```markdown
## DEC-XXX: Título breve de la decisión
- **Fecha:** YYYY-MM-DD.
- **Contexto:** Qué problema o duda surgió.
- **Decisión:** Qué se acordó hacer.
- **Motivo / Alternativas descartadas:** Por qué se eligió esta opción.
```
