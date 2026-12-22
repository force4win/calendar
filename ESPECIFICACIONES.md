# Especificaciones técnicas y de usabilidad de Ficha

Este documento resume el producto y las decisiones exploradas hasta ahora. Sirve como contexto para otra IA que tenga que mantener, corregir o ampliar el proyecto.

## 1. Identidad del producto

- Nombre visible de la aplicación: **Ficha**.
- Tipo de producto: agenda diaria de escritorio.
- Plataforma principal: Windows.
- Idioma de la interfaz: español.
- Tecnología principal: Rust 2024, `eframe` 0.29, `egui`, `chrono`, `serde`, `serde_json` y `directories`.
- El proyecto raíz contiene dos crates independientes.

```text
calendar/
├── biblioteca/    # Motor de animación reutilizable
└── proyecto/      # Aplicación de agenda llamada Ficha
```

## 2. Objetivo funcional

Ficha permite consultar un mes, seleccionar una fecha y organizar las actividades de ese día por hora. El calendario mensual es la pantalla principal. La selección de una fecha abre una vista diaria mediante una transición elástica inspirada en Compiz.

La aplicación debe conservar una apariencia de escritorio cuidada, responder a las acciones habituales de una ventana de Windows y mantener los datos después de cerrarse.

## 3. Flujo de inicio

1. La aplicación abre una ventana transparente, sin decoración nativa, centrada en la pantalla.
2. El tamaño inicial es de 1000 × 680 puntos, con un mínimo de 944 × 624.
3. La barra superior propia contiene el título, el panel de física, el selector de temas y los controles de minimizar, maximizar/restaurar y cerrar.
4. La vista inicial es el calendario mensual del día local actual.
5. El tema elegido anteriormente se carga desde el archivo de preferencias. Si no existe, se usa `Medianoche`.
6. Las actividades se cargan desde el JSON local. Un JSON ausente se interpreta como una agenda vacía.

## 4. Calendario mensual

La vista mensual debe mostrar todos los días de la cuadrícula del mes con separación visible entre tarjetas. Cada tarjeta contiene:

- número del día,
- indicador del día actual,
- color y hora de las actividades,
- comienzo del título de cada actividad,
- contador `+N más` cuando la tarjeta no tiene espacio suficiente.

Las flechas cambian de mes. El botón **Hoy** vuelve al mes actual. Los días fuera del mes se muestran atenuados y permanecen seleccionables para facilitar la navegación.

La cuadrícula debe mantener bordes y contraste suficientes en todos los temas. La apariencia de una tarjeta nunca debe mezclarse visualmente con la tarjeta vecina.

## 5. Vista diaria

Al hacer clic sobre una tarjeta, la tarjeta se expande hasta ocupar el área principal mediante `biblioteca::Window`.

La vista diaria divide las horas en dos columnas:

- izquierda: 00:00 a 11:59,
- derecha: 12:00 a 23:59.

Cada fila horaria puede contener varias actividades apiladas. Hacer clic en una hora rellena el campo de hora del formulario. La vista debe permitir desplazamiento vertical cuando existen más filas de las que caben.

Los controles disponibles son:

- **Añadir** para crear una actividad,
- **Guardar** para confirmar una edición,
- **Editar** para cargar una actividad en el formulario,
- **Eliminar** y después **Borrar** para confirmar la eliminación,
- casilla PNG para alternar completada o pendiente,
- **Volver al mes** y `Esc` para cerrar la vista diaria.

## 6. Modelo de actividad

La estructura persistida es:

```rust
struct Event {
    date: String,
    time: String,
    title: String,
    done: bool,
    color: Option<u8>,
}
```

Reglas de validación:

- `date` usa el formato ISO `YYYY-MM-DD`.
- `time` usa formato de 24 horas `HH:MM`.
- `title` no puede estar vacío y admite hasta 160 caracteres desde la interfaz.
- `done` indica si la actividad está completada.
- `color` selecciona uno de los seis colores de actividad. Es opcional para mantener compatibilidad con JSON antiguos.
- Los eventos se ordenan por fecha y hora antes de guardarse.

## 7. Temas visuales

El selector ofrece ocho temas:

| Tema | Características |
| --- | --- |
| Medianoche | Azul oscuro y acentos menta. Es el valor inicial. |
| Papel | Fondo marfil, tinta oscura y bordes finos. |
| Aurora | Degradados violeta y turquesa, con superficies amplias. |
| Matcha | Verdes suaves y esquinas redondeadas. |
| Pop | Amarillo, violeta, bordes fuertes y sombras. |
| Kids | Colores pastel y formas redondeadas. |
| Frutiger Aero | Cielo azul, paisaje verde, burbujas y reflejos. |
| Matrix | Fondo casi negro, verde neón, tipografía monoespaciada y lluvia de caracteres. |

Comportamiento del selector:

- pasar el cursor muestra una previsualización temporal,
- hacer clic guarda el tema,
- pulsar `Esc` cancela la previsualización,
- la preferencia se guarda junto a los datos de la agenda con extensión `.theme`.

Cada tema controla fondo, paneles, texto, texto secundario, acento, radios de esquina, bordes y colores de actividad. La cuadrícula del calendario debe conservar contraste suficiente independientemente del tema.

## 8. Animaciones y ventana

### Motor `biblioteca`

`biblioteca/src/lib.rs` expone:

- `Rect`, rectángulo en coordenadas del renderizador,
- `Mode`, con `Normal`, `Maximized` y `Minimized`,
- `Window`, superficie con 16 puntos de control y resortes amortiguados.

Operaciones principales:

- `drag(dx, dy, grip)` durante el arrastre,
- `release()` al soltar,
- `animate_to(mode)` para cambiar de estado,
- `shake(strength)` como impulso interno reutilizable,
- `layout(screen, dock)` al cambiar el área disponible,
- `tick(seconds)` para avanzar la simulación,
- `sample(u, v)` para obtener posiciones deformadas de una cuadrícula,
- `set_physics(physics)` para ajustar rapidez, amortiguación y elasticidad.

### Integración nativa

`biblioteca::native::Chrome` conecta el motor con una ventana egui.

- La ventana usa transparencia y decoración propia.
- La barra superior permite arrastrar la ventana.
- Los bordes y las esquinas permiten redimensionar.
- Maximizar y restaurar delegan el estado nativo a Windows.
- Minimizar y cerrar ejecutan una contracción visual antes de enviar la orden nativa.
- `finish` transforma los vértices de la capa dibujada durante la animación.
- `grid` crea las mallas subdivididas de los fondos deformables.
- `physics_panel` dibuja los controles de física. Ficha los abre con el botón **Física** y guarda los valores en `agenda.physics`. Los valores por defecto conservan el movimiento original.
- `with_close_confirmation` permite confirmar o cancelar el cierre. Ficha no lo activa.

La ventana nativa continúa siendo rectangular para el sistema operativo. La deformación se representa en el contenido transparente de la aplicación.

## 9. Iconos

Todos los iconos deben proceder de imágenes PNG. Cada archivo debe llamarse exactamente `icon5.png`.

```text
proyecto/assets/icons/icon5.png
proyecto/assets/icons/close/icon5.png
proyecto/assets/icons/maximize/icon5.png
proyecto/assets/icons/minimize/icon5.png
proyecto/assets/icons/restore/icon5.png
proyecto/assets/icons/previous/icon5.png
proyecto/assets/icons/next/icon5.png
proyecto/assets/icons/pending/icon5.png
proyecto/assets/icons/done/icon5.png
```

Los archivos se incorporan al ejecutable con `include_bytes!` desde `proyecto/src/icons.rs`. No se deben introducir emojis, caracteres Unicode como iconos, fuentes de iconos, SVG ni dibujos generados por código para reemplazar estos recursos.

## 10. Persistencia

La ruta compatible con las versiones anteriores es:

```text
%LOCALAPPDATA%\Brisa\Agenda\data\agenda.json
```

El archivo `agenda.theme` se guarda en la misma carpeta. El nombre de la carpeta sigue siendo `Brisa\Agenda` para no perder las agendas creadas antes del cambio de nombre visible a Ficha.

La escritura usa un archivo temporal y después lo renombra para reducir el riesgo de dejar un JSON incompleto. Los archivos pueden copiarse para crear una copia de seguridad cuando la aplicación está cerrada.

## 11. Estructura de código

| Archivo | Responsabilidad |
| --- | --- |
| `proyecto/src/main.rs` | Inicialización de eframe, estado global, ruta de datos y formulario auxiliar. |
| `proyecto/src/view.rs` | Barra de título, controles de ventana, fondo y composición de la vista. |
| `proyecto/src/calendar.rs` | Cuadrícula mensual, vista por horas, creación y edición de actividades. |
| `proyecto/src/theme.rs` | Paletas, selector, persistencia de preferencias, decoración y contraste. |
| `proyecto/src/physics.rs` | Panel de física y persistencia de sus ajustes. |
| `proyecto/src/data.rs` | Modelo `Event`, validación, carga y guardado JSON. |
| `proyecto/src/icons.rs` | Carga de PNG, texturas y accesibilidad de los botones con iconos. |
| `biblioteca/src/lib.rs` | Simulación física independiente del framework de interfaz. |
| `biblioteca/src/native.rs` | Integración opcional de la superficie con egui y la ventana del sistema. |

## 12. Comandos de desarrollo

Desde la raíz:

```powershell
cargo test --manifest-path biblioteca/Cargo.toml --all-features --all-targets --locked
cargo test --manifest-path proyecto/Cargo.toml --locked
cargo run --manifest-path proyecto/Cargo.toml --locked
cargo run --manifest-path biblioteca/Cargo.toml --example demo --locked
```

Scripts de Windows:

```powershell
.\check.bat --no-pause
.\build_run.bat --no-pause
.\release.bat --no-pause
```

## 13. Criterios de aceptación

Una modificación de Ficha se considera completa cuando:

1. conserva la carga de JSON antiguos,
2. mantiene la separación visible de las tarjetas del calendario,
3. conserva el comportamiento de selección, edición, completado y eliminación,
4. respeta el selector de temas y su persistencia,
5. usa PNG `icon5.png` para cualquier icono nuevo,
6. mantiene las transiciones de ventana y el cierre correcto,
7. pasa las pruebas de ambos crates,
8. actualiza `README.md` o la guía específica cuando cambie la interacción.

## 14. Documentación relacionada

- [README general](README.md)
- [Guía de la aplicación](proyecto/README.md)
- [Guía de la biblioteca](biblioteca/README.md)
- [Política de iconos](AGENTS.md)
