# Política de iconos de Ficha

Todos los iconos de la aplicación, incluidos los de ventana, navegación, acciones, estados e identidad, deben proceder directamente de imágenes PNG. Esta regla se aplica a los iconos actuales y futuros.

- Cada imagen debe llamarse exactamente `icon5.png`. Guarda el icono principal en `proyecto/assets/icons/icon5.png` y los demás en carpetas descriptivas como `proyecto/assets/icons/close/icon5.png`. Usa transparencia cuando corresponda.
- Incluye los archivos originales en el ejecutable con `include_bytes!` y usa el cargador de `proyecto/src/icons.rs`.
- Evita emojis, caracteres Unicode usados como iconos, fuentes de iconos, SVG y dibujos generados por código en la interfaz. Si falta un recurso, añade el PNG antes de incorporar el icono.
- Mantén las etiquetas de texto y los nombres accesibles en español. Los títulos, números, fondos y muestras de color son elementos de interfaz independientes de los iconos.
- Verifica que todos los PNG se decodifiquen correctamente y que los controles conserven sus acciones.

