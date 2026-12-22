# Ficha

Ficha es una agenda diaria de escritorio escrita en Rust. Permite consultar un calendario mensual, abrir cualquier fecha en una vista por horas y crear, editar, completar o eliminar actividades. La interfaz está en español y está diseñada principalmente para Windows.

La agenda abre en una ventana centrada de 1000 × 680 en el mes actual. El círculo de color identifica la fecha de hoy. Las tarjetas muestran la hora y el comienzo del título. El contador **+N más** indica cuántas actividades adicionales tiene la fecha.

## Requisitos

Necesitas Windows 10 u 11, Rust estable con Cargo y Git disponible en el `PATH`. Instala Rust mediante [rustup](https://rustup.rs/) y comprueba la instalación con:

```powershell
rustc --version
cargo --version
git --version
```

La primera compilación necesita acceso a Internet para descargar las dependencias de crates.io y la dependencia Git `biblioteca`.

## Ejecutar

Desde la raíz de este proyecto, ejecuta:

```powershell
cargo run
```

También puedes usar el script incluido:

```powershell
.\build_run.bat
```

El script compila en modo debug y, si la compilación termina correctamente, inicia Ficha. La ventana se abre centrada con un tamaño inicial de 1000 × 680 puntos y un tamaño mínimo de 944 × 624.

Para generar una versión optimizada:

```powershell
cargo build --release
```

El ejecutable queda en `target\release\agenda.exe`. El script equivalente es `.\release.bat`.

## Recordatorios de actividades

Al crear o editar una actividad, elige su **Recordatorio**. Las actividades nuevas proponen **1 min antes**. También puedes elegir **Al comenzar**, **Sin aviso** u **Hora específica**. Esta última acepta una hora local del mismo día en formato de 24 horas, hasta el inicio de la actividad. Las actividades de versiones anteriores conservan el aviso al comenzar.

Los avisos se apilan en la esquina inferior derecha del escritorio principal, por encima de la barra de tareas, incluso con Ficha minimizada. **Snooze** pospone el aviso un minuto y **Voy** confirma que lo viste. La actividad sigue pendiente hasta que la marques como completada.

## Temas

Pulsa **Temas** en la barra superior desde la vista mensual o diaria. Pasa el cursor sobre una opción para probarla. Haz clic para guardar la selección o pulsa **Esc** para cancelar la vista previa.

| Tema | Apariencia |
| --- | --- |
| Medianoche | Fondo azul oscuro y detalles menta. Es el tema inicial. |
| Papel | Marfil, tinta oscura y líneas finas. |
| Aurora | Degradados violeta y turquesa con tarjetas translúcidas. |
| Matcha | Verdes suaves y esquinas redondeadas. |
| Pop | Amarillo, violeta, bordes gruesos y sombras marcadas. |
| Kids | Tarjetas de colores pastel y formas redondeadas. |
| Frutiger Aero | Cielo azul, colinas verdes, burbujas y reflejos. |
| Matrix | Fondo negro, números verdes en movimiento y fechas monoespaciadas. |

Ficha guarda la selección en `agenda.theme` junto a `agenda.json`. Los temas ajustan la intensidad de los colores de las actividades sin alterar los datos de las citas.

## Configuración general

Abre el engranaje de la barra superior. En **Carpeta de copia** puedes indicar una carpeta y pulsar **Exportar** o **Importar**. El archivo portátil se llama `ficha-config.json` e incluye el tema, la física, los festivos y la preferencia de inicio automático. La ubicación predeterminada es `%LOCALAPPDATA%\Brisa\Agenda\data\ficha-config.json`. La exportación sustituye cualquier copia anterior en esa carpeta.

Abre **Configuración** en la barra superior. En **Días festivos** puedes añadir fechas en formato `AAAA-MM-DD` o quitar las que ya guardaste. El calendario mensual las identifica con la etiqueta **Festivo**.

En Windows, activa **Iniciar Ficha al entrar en Windows** para abrir la agenda cuando inicies sesión con tu cuenta. Si mueves el ejecutable, desactiva y vuelve a activar esta opción desde su nueva ubicación.

En **Física de Compiz** puedes ajustar el movimiento de la ventana y de la transición entre el mes y el día. Los cambios se aplican al instante.

| Control | Efecto |
| --- | --- |
| Rapidez | Velocidad con la que la superficie llega a su sitio. |
| Amortiguación | Un valor bajo rebota más. Desde 1 no rebota. |
| Elasticidad | Cuánto se estira la ventana al arrastrarla. |

**Probar movimiento** sacude la ventana y **Restablecer** recupera los valores iniciales. Ficha guarda los ajustes en `agenda.physics` junto a `agenda.json`.

## Del mes al día

1. Usa las flechas para cambiar de mes. Pulsa **Hoy** para volver al mes actual.
2. Pulsa cualquier casilla para expandirla con Ficha. La columna izquierda abarca de 00:00 a 11:59 y la derecha, de 12:00 a 23:59. Las citas que coinciden en una hora se apilan. Desplázate hacia abajo cuando haya más filas de las que caben en la ventana.
3. Pulsa una hora para rellenar el formulario o escríbela en formato de 24 horas, por ejemplo `14:30`. Escribe un título de hasta 160 caracteres, elige uno de los seis colores y pulsa **Añadir**.
4. Marca la casilla de una actividad para actualizar el progreso. Usa **Editar** para cambiar la hora, el título o el color y pulsa **Guardar**. Para eliminar una actividad, pulsa **Eliminar** y luego **Borrar**.
5. Las flechas de la vista diaria cambian de día. Pulsa **Volver al mes** o **Esc** para volver al calendario. Guarda los cambios antes de navegar para conservarlos.

Las citas anteriores reciben un color calculado a partir del título. Puedes cambiarlo al editarlas.

## Ventana principal

La agenda usa la integración de Ficha con egui. La barra, el calendario y las actividades se deforman juntos. Windows gestiona la posición y el estado de la ventana.

| Acción | Control |
| --- | --- |
| Mover | Arrastra la barra superior con la ventana en tamaño normal. Suelta para ver el rebote. |
| Redimensionar | Arrastra un borde o una esquina. |
| Maximizar o restaurar | Haz doble clic en la barra superior o usa el botón cuadrado. |
| Minimizar | Pulsa **Minimizar** para ocultar Ficha en la bandeja de Windows. Haz clic en su icono junto al reloj para volver a abrirla. |
| Cerrar | Pulsa **Cerrar** o usa Alt+F4. |

Si Windows agrupa los iconos de la bandeja, abre **Mostrar iconos ocultos** junto al reloj para encontrar Ficha.

## Datos y copias de seguridad

La aplicación guarda los cambios confirmados en un archivo JSON local. En Windows puedes localizarlo desde PowerShell con este comando.

```powershell
Join-Path $env:LOCALAPPDATA 'Brisa\Agenda\data\agenda.json'
```

Ficha conserva la carpeta original para seguir leyendo las actividades guardadas antes del cambio de nombre. El archivo se crea al guardar el primer cambio. Contiene la fecha, hora, título y estado de cada actividad en texto legible. La agenda funciona sin sincronización en la nube.

Para hacer una copia, cierra la aplicación y copia `agenda.json` a una ubicación privada. Para restaurarla, cierra la aplicación, conserva una copia del archivo actual y coloca el respaldo en la ruta original.

## Estructura del proyecto

```text
calendar/
├── Cargo.toml          # Dependencias y configuración del crate
├── Cargo.lock          # Versiones exactas resueltas por Cargo
├── src/
│   ├── main.rs         # Inicio de eframe y estado global
│   ├── calendar.rs     # Calendario mensual y vista diaria
│   ├── view.rs         # Ventana, barra superior y composición visual
│   ├── theme.rs        # Temas y persistencia de preferencias
│   ├── physics.rs      # Ajustes del movimiento de la ventana
│   ├── data.rs         # Modelo Event y almacenamiento JSON
│   ├── icons.rs        # Carga de iconos PNG
│   └── tests.rs        # Pruebas de interacción
├── assets/icons/       # Recursos PNG, todos llamados icon5.png
├── build_run.bat       # Compila en debug y ejecuta
└── release.bat         # Compila en release
```

La biblioteca `biblioteca` no está dentro de este checkout: Cargo la descarga desde `https://github.com/force4win/simucompizlib` según la entrada de `Cargo.toml`.

## Desarrollo

- [main.rs](src/main.rs) inicializa la aplicación y gestiona el guardado.
- [calendar.rs](src/calendar.rs) dibuja el mes, la agenda por horas y las transiciones.
- [view.rs](src/view.rs) dibuja el panel y conecta sus controles con Ficha.
- [physics.rs](src/physics.rs) muestra el panel de física y guarda sus ajustes.
- [data.rs](src/data.rs) valida las actividades y gestiona el archivo JSON.
- [tests.rs](src/tests.rs) prueba la navegación y simula interacciones con la interfaz.

Ejecuta `cargo test` desde esta carpeta. Las pruebas de almacenamiento usan archivos temporales independientes de tu agenda.

Antes de enviar cambios, ejecuta:

```powershell
cargo fmt -- --check
cargo test
cargo build --release
```

Si necesitas ver la salida de las pruebas:

```powershell
cargo test -- --nocapture
```

## Solución de problemas

### Cargo no puede descargar `biblioteca`

Comprueba la conexión a Internet y que Git esté disponible en el `PATH`. Vuelve a ejecutar `cargo build`; Cargo reutilizará las dependencias descargadas.

### La agenda no conserva los cambios

Cierra Ficha y verifica que el usuario tenga permisos de escritura en `%LOCALAPPDATA%\Brisa\Agenda\data`. Si la interfaz muestra un error al guardar, corrige los permisos o revisa si el disco está lleno.

### Una agenda antigua no muestra sus actividades

Comprueba que el respaldo esté en `%LOCALAPPDATA%\Brisa\Agenda\data\agenda.json`, que sea JSON válido y que la aplicación estuviera cerrada al reemplazarlo.

### La ventana aparece con un tamaño o posición inesperados

Usa maximizar/restaurar y vuelve a abrir Ficha. La posición inicial depende de Windows y de la configuración de varias pantallas.

## Política de contribuciones

Los cambios deben conservar la interfaz en español, la compatibilidad con los datos existentes, las pruebas automatizadas y la política de iconos PNG. No introduzcas emojis, fuentes de iconos, SVG ni dibujos generados por código para reemplazar los recursos de `assets/icons/`.



## Política de iconos

Todos los iconos de la agenda proceden directamente de [imágenes PNG](assets/icons/). Cada imagen se llama `icon5.png`. El [icono principal](assets/icons/icon5.png) queda en la raíz de esa carpeta y cada control tiene una subcarpeta propia, por ejemplo [Cerrar](assets/icons/close/icon5.png). El [cargador de iconos](src/icons.rs) los incluye en el ejecutable. Al añadir un control, sigue la [política del proyecto](../AGENTS.md) y agrega su PNG a la prueba de decodificación.


