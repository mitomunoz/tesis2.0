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

---

### Plantilla para nuevas decisiones

```markdown
## DEC-XXX: Título breve de la decisión
- **Fecha:** YYYY-MM-DD.
- **Contexto:** Qué problema o duda surgió.
- **Decisión:** Qué se acordó hacer.
- **Motivo / Alternativas descartadas:** Por qué se eligió esta opción.
```
