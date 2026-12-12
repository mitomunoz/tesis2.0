---
name: cierre-sesion
description: >-
  Checklist para cerrar una sesión de trabajo o preparar un git push en este proyecto:
  ejecuta pruebas de Cargo, actualiza HojadeRuta.md, docs/decisiones.md y
  docs/arquitectura.md con los acuerdos de la conversación, y verifica el estado de Git.
  Úsala cuando el usuario pida cerrar la sesión, resumir acuerdos para su compañero o
  preparar el repositorio antes de hacer push o pull.
---

# Cierre de sesión y sincronización del proyecto

Esta skill asegura que todo lo avanzado y conversado quede registrado en el repositorio Git antes de compartir cambios con el equipo.

## Pasos obligatorios antes de `git push`

1. **Verificar compilación y pruebas en `gsima2/`:**
   - Ejecuta `cargo test` y `cargo check` dentro de `gsima2/`.
   - Si hay fallos, repórtalos o corrígelos antes de recomendar el `push`.

2. **Actualizar la hoja de ruta ([HojadeRuta.md](../../../HojadeRuta.md)):**
   - Marca como completados o en progreso los hitos avanzados durante la sesión.
   - Anota brevemente qué quedó pendiente para la siguiente sesión.

3. **Registrar definiciones en [docs/decisiones.md](../../../docs/decisiones.md):**
   - Añade una nueva entrada `DEC-XXX` por cada decisión técnica, matemática o de diseño acordada en la conversación actual.
   - Si no hubo decisiones nuevas de diseño, indícalo sin inventar entradas.

4. **Actualizar [docs/arquitectura.md](../../../docs/arquitectura.md):**
   - Si se agregaron archivos, módulos, dependencias en `Cargo.toml` o cambios en shaders/pipelines, actualiza `docs/arquitectura.md` para reflejar el estado real del código.

5. **Opcional — Archivar resumen conversacional:**
   - Si la sesión tuvo definiciones extensas o exploración conceptual relevante, crea un resumen breve en `docs/conversaciones/YYYY-MM-DD-<tema>.md`.

6. **Validar Git:**
   - Ejecuta `git status` y `git diff --stat` para confirmar que los cambios de código y documentación estén limpios.
   - Recuerda al usuario el flujo antes de subir: `git add`, `git commit`, `git pull --rebase` (re-ejecutando `cargo test` si hubo rebase) y `git push`.
