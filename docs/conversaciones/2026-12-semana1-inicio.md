# Resumen de definiciones — Semana 1 (inicio previo a Antigravity en este repo)

Este registro consolida las definiciones creadas durante la primera semana del proyecto (antes de centralizar el flujo de trabajo en VS Code con Antigravity dentro de este repositorio), reconstruidas a partir de `README.md`, `HojadeRuta.md`, `Glosario.md` y el código inicial en `gsima2/`.

## 1. Objetivo del proyecto
- Retomar la tesis de pregrado de los años 90 (**"Gráfica de superficies implícitas con mallas adaptativas"**), originalmente implementada en C++ y OpenGL usando triangulación **Coxeter-Freudenthal-Kuhn (CFK)**.
- Actualizarla con tecnología moderna para evaluar e interpretar expresiones matemáticas arbitrarias $f(x, y, z) = 0$, visualizarlas en 3D con zoom in / zoom out y rotación orbital, y comparar el enfoque de mallas adaptativas (CFK / Dual Contouring / octrees con aritmética de intervalos) con **GPU Raymarching**.

## 2. Acuerdos técnicos iniciales
- **Lenguaje y gráficos:** Rust + `eframe`/`egui` + `wgpu` (carpeta `gsima2/`, paquete `implicit-viewer`).
- **Estrategia de construcción:** Avanzar en 4 hitos compilables definidos en [HojadeRuta.md](../../HojadeRuta.md).
- **Intérprete matemático:** Evaluar tanto $f(x,y,z)$ como su gradiente $\nabla f$ mediante diferenciación automática (números duales) en un módulo aislado con pruebas unitarias (`cargo test`).

## 3. Estado del código heredado de la semana 1
- El **Hito 1** quedó implementado como base funcional en `gsima2/src/`:
  - Ventana nativa `eframe` con backend `wgpu` y buffer de profundidad de 32 bits.
  - Cámara orbital con rotación (arrastre clic izquierdo) y zoom exponencial (rueda del ratón).
  - Renderizador 3D en WGSL con iluminación Blinn-Phong de doble cara y grilla XYZ con atenuación por distancia.
  - Panel lateral con campo para ingresar la expresión, botón `"Renderizar"` y toggle de grilla, mostrando actualmente una escena de prueba (esfera UV y cubo intersectados en el origen) con tests unitarios en `gsima2/src/shapes/mod.rs`.
