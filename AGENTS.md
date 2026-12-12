# AGENTS.md — Instrucciones del proyecto

Este repositorio contiene el proyecto **Gráfica de superficies implícitas con mallas adaptativas** (`gsima2`), una reimplementación moderna en **Rust + wgpu + egui (`eframe`)** de una tesis de los años 90, comparando extracción de mallas adaptativas (CFK / Dual Contouring / Octrees con aritmética de intervalos) frente a renderizado directo en GPU (Raymarching).

## 1. Documentación obligatoria de contexto

Antes de proponer cambios de arquitectura o implementar nuevos hitos, lee estos archivos:

- [README.md](./README.md): motivación, estado del arte y stack tecnológico.
- [HojadeRuta.md](./HojadeRuta.md): hitos incrementales y estado actual del avance.
- [Glosario.md](./Glosario.md): definiciones clave del dominio (ej. octree).
- [docs/arquitectura.md](./docs/arquitectura.md): estado real del código en `gsima2/` y módulos existentes.
- [docs/decisiones.md](./docs/decisiones.md): registro de definiciones técnicas y acuerdos tomados en conversaciones previas.

## 2. Estructura y comandos del proyecto

El código Rust vive en `gsima2/` (paquete `implicit-viewer`):

```bash
cd gsima2
cargo test
cargo check
cargo run --package implicit-viewer --bin implicit-viewer
```

- **Stack actual:** Rust 2021, `eframe 0.29` (feature `wgpu`, usando `eframe::wgpu`), `glam 0.29`, `bytemuck 1`.
- **Regla de dependencias:** no declarar `wgpu` por separado en `Cargo.toml`; usar siempre `eframe::wgpu` para evitar desajustes de versión.

## 3. Convenciones de trabajo

- **Idioma:** responder, documentar y comentar código/UI en **español**.
- **Desarrollo incremental:** avanzar estrictamente por hitos pequeños y compilables según `HojadeRuta.md`, sin intentar generar toda la aplicación de una sola vez.
- **Pruebas:** todo módulo nuevo (por ejemplo `parser`, diferenciación automática o subdivisión espacial) debe incluir pruebas unitarias ejecutables con `cargo test`.
- **Memoria viva del proyecto:** las conversaciones de IA son locales a cada máquina; toda definición técnica o cambio de rumbo debe quedar reflejado en `docs/` y `HojadeRuta.md` para que cualquier colaborador tenga el mismo contexto.

## 4. Protocolo obligatorio con Git (antes de cada `pull` y cada `push`)

### Antes de cada `git pull` (al iniciar sesión o sincronizar con tu compañero)
1. **Verificar estado local:** ejecuta `git status` para asegurarte de no tener cambios sin guardar que generen conflictos innecesarios (si los hay, haz `commit` o `stash` antes).
2. **Sincronizar cambios:** ejecuta `git pull --rebase` (o `git pull` si prefieres merge).
3. **Leer el contexto actualizado:** revisa si cambiaron `HojadeRuta.md`, `docs/decisiones.md` o `docs/arquitectura.md` (por ejemplo con `git diff HEAD@{1} -- HojadeRuta.md docs/`) para enterarte de lo que definió o avanzó tu compañero.
4. **Validar entorno local:** ejecuta `cd gsima2 && cargo test` para confirmar que el proyecto compila y las pruebas pasan en tu máquina tras bajar los cambios.

### Antes de cada `git push` (al cerrar sesión o terminar un avance)
1. **Verificar código y pruebas:** ejecuta `cd gsima2 && cargo test` y `cargo check` (y prueba la app con `cargo run --package implicit-viewer --bin implicit-viewer` si hubo cambios de UI o shader). No subas código que no compile.
2. **Actualizar la memoria del proyecto (en el mismo commit o antes del push):**
   - Actualiza [HojadeRuta.md](./HojadeRuta.md) reflejando qué quedó completado, en progreso o pendiente.
   - Agrega cualquier nueva definición técnica o cambio de diseño en [docs/decisiones.md](./docs/decisiones.md).
   - Actualiza [docs/arquitectura.md](./docs/arquitectura.md) si se agregaron módulos, crates o cambios en el pipeline gráfico.
3. **Revisar el diff:** ejecuta `git status` y `git diff` para comprobar que no se suban archivos temporales ni cambios accidentales.
4. **Commit y sincronización previa al push:** crea commits claros con código + documentación actualizada, ejecuta `git pull --rebase` por si tu compañero subió cambios mientras trabajabas (si hubo rebase, vuelve a correr `cargo test`), y finalmente ejecuta `git push`.
