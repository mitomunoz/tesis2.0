# Gráfica de superficies implicitas con mallas adaptativas

En la decada del 90', junto a mi compadre Willy, hicimos nuestra tesis de pregrado de Computer Science en un tema
llamado **"Grafica de superficies Impicitas con mallas adaptativas"**.

Por aquellos años tanto el desarrollo de interpretes de expresiones matemáticas como la
computación grafica en 3D estaban poco desarrolladas y obviamente era la época del "invierno de la IA".

Hoy quisiera retomar ese tema, sólo por curiosidad y satisfacción personal. Pero me gustaria actualizarlo.

Para ello inicié una conversación con la IA con el siguiente PROMPT:

>Busca en fuentes de carácter científico sobre el tema y busca además cuales serían los lenguajes de programación apropiados para desarrollar nuevamente un software (como lo hice en esos años en C++ y OpelGL) que permita interpretar y evaluar cualquier expresion matemática en x,y,z y graficarla en pantalla junto con poder interactuar con ella haciendo zoom in y zoon out.

Y esto es lo que me respondió:

> He tomado nota de tu experiencia desarrollando este proyecto en los 90 en C++ y OpenGL. Hoy el paradigma ha cambiado radicalmente: pasamos de calcular mallas lentas en CPU a evaluar millones de puntos en paralelo en la GPU.

## El estado del arte científico: De los años 90 a hoy

En los años 90, el estándar era Marching Cubes (Lorensen & Cline, 1987) sobre grillas uniformes u octrees básicos en CPU, lo que sufría de problemas topológicos (ambigüedades) y suavizado excesivo de bordes afilados.

Desde entonces, la literatura científica ha evolucionado en tres grandes líneas:

- Contorneado Dual (Dual Contouring y Dual Marching Cubes): Introducido por Ju et al. (2002), revolucionó la extracción de mallas adaptativas sobre [octrees](./Glosario.md#octree). A diferencia de Marching Cubes (que coloca vértices en las aristas de las celdas), el Dual Contouring coloca vértices dentro de las celdas minimizando una Función de Error Cuadrático (QEF) basada en los gradientes $\nabla f$. Esto permite preservar esquinas y bordes afilados con muchos menos polígonos. Referencias:
  - [Neural Dual Contouring](https://www.cs.jhu.edu/~misha/ReadingSeminar/Papers/Chen22.pdf)
  - [Dual Contouring Algotithm](https://www.youtube.com/watch?v=CE1wpnPUroE&t=449s)
  
- Topología Garantizada con Aritmética de Intervalos (Interval & Affine Arithmetic): Autores como Luiz Henrique de Figueiredo (IMPA) y Snyder publicaron trabajos fundamentales sobre el uso de aritmética de intervalos para subdividir octrees de forma adaptativa. Esto garantiza matemáticamente que ninguna componente desconectada o agujero pequeño de la superficie $f(x,y,z)=0$ se pierda al hacer zoom. Referencias:
  - [Marching Neurons:
Accurate Surface Extraction for Neural Implicit Shapes](https://phermosilla.github.io/assets/projects/neurons/static/files/marching_neurons_high_res.pdf)
  - [Robust adaptive meshes for implicit surfaces](https://lhf.impa.br/ftp/papers/sib2006a.pdf)
  
- Renderizado Directo sin Mallas (Sphere Tracing / GPU Raymarching) y Campos Neuronales: Con el poder de las GPU modernas, muchas aplicaciones ya no generan triángulos para visualizar superficies implícitas. Usan Raymarching acelerado por aritmética de intervalos o Signed Distance Fields (SDF) en shaders, logrando resolución infinita al hacer zoom in. Paralelamente, en los últimos años surgieron métodos como Neural Dual Contouring (Chen et al., 2022) y Marching Neurons (2025), que aplican redes neuronales y análisis de rangos para extraer mallas de superficies implícitas complejas. Referencias:
  - [Marching Neurons: Accurate Surface Extraction for Neural Implicit Shapes](https://arxiv.org/html/2509.21007v1)
  
## Para compilar el proyecto

```bash
cd gsima2
cargo run --package implicit-viewer --bin implicit-viewer
```
