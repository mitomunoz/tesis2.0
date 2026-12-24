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

---

### Plantilla para nuevas decisiones

```markdown
## DEC-XXX: Título breve de la decisión
- **Fecha:** YYYY-MM-DD.
- **Contexto:** Qué problema o duda surgió.
- **Decisión:** Qué se acordó hacer.
- **Motivo / Alternativas descartadas:** Por qué se eligió esta opción.
```
