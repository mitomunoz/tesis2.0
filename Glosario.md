# Glosario de términos

## Octree

Un #octree (o árbol octal) es una estructura de datos en forma de árbol donde cada nodo interno tiene exactamente ocho hijos, usada para dividir un espacio 3D de forma recursiva en ocho subregiones o "octantes".

Cómo funciona

- Raíz y subdivisión: Se parte de un cubo (o caja delimitadora) que engloba el espacio o los objetos. Al dividirlo por la mitad en los ejes X, Y y Z a la vez, se obtienen 8 subcubos más pequeños.
- Recursividad: Si una subregión necesita más detalle (por ejemplo, contiene demasiados puntos o toca una superficie), se vuelve a dividir en otros 8 subcubos; las zonas vacías no hace falta seguir partiéndolas.
- Relación con quadtree: Es el equivalente tridimensional de un quadtree (que divide un plano 2D en 4 cuadrantes).

Usos principales

- Gráficos 3D y videojuegos: Acelera la detección de colisiones, el raycasting, el descarte de geometría fuera de cámara/ocluida y la representación de volúmenes o mallas adaptativas.
- Nubes de puntos y robótica (LiDAR): Permite organizar millones de puntos en 3D y buscar vecinos cercanos o regiones ocupadas de forma rápida.
- Simulación y mallado: Ayuda a concentrar resolución en zonas de interés (como bordes o superficies) sin gastar memoria en espacios vacíos.

Referencias:

- https://es.wikipedia.org/wiki/%C3%81rbol_octal
  