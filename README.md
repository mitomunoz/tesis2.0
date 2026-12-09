# Gráfica de superficies implicitas con mallas adaptativas

En la decada del 90' hice mi tesis de pregrado de Computer Science en un tema
llamado **"Grafica de superficies Impicitas con mallas adaptativas"**.

Por aquellos años tanto el desarrollo de interpretes de expresiones matemáticas como la
computación grafica en 3D estaban poco desarrolladas y obviamente era la época del "invierno de la IA".

Hoy quisiera retomar ese tema, sólo por curiosidad y satisfacción personal. Pero me gustaria actualizarlo.

Busca en fuentes de carácter científico sobre el tema y busca además cuales serían los lenguajes de
programación apropiados para desarrollar nuevamente un software (como lo hice en esos años en C++ y OpelGL)
que permita interpretar y evaluar cualquier expresion matemática en x,y,z y graficarla en pantalla
junto con poder interactuar con ella haciendo zoom in y zoon out.

## Para compilar el proyecto

```bash
cd mallas_adapativas_2
cargo run --package implicit-viewer --bin implicit-viewer
```