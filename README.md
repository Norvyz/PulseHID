# PulsoHID 0.4
Panel nativo para mouse en Windows, hecho en Rust y Win32. No requiere navegador, WebView2 ni software del fabricante para los ajustes de Windows.

1. Pulsa **+ Buscar mouse**. Solo aparecen las interfaces que Windows identifica como mouse, aunque haya otros periféricos conectados.
2. Haz clic derecho para renombrar u ocultar una tarjeta. **Ocultos** permite restaurarla; no se modifica ni desinstala el dispositivo en Windows.
3. Abre una tarjeta para ajustar velocidad del puntero, intervalo de doble clic y líneas por movimiento de rueda vertical. Escribe `Pantalla` para desplazar una pantalla por paso o `0` para desactivar ese desplazamiento.
4. Escribe un nombre y pulsa **Guardar perfil**. **Cargar perfil** rellena los campos; solo **Aplicar a Windows** modifica el sistema. Guardar un nombre ya existente actualiza ese perfil.

## Alcance
- **Aplicar a Windows** cambia los ajustes de la cuenta de Windows para todos los mouse. No cambia el DPI físico, la distancia de despegue del sensor ni el firmware. Los perfiles no se activan automáticamente.
- Bluetooth se muestra cuando se identifica. Windows suele enumerar como USB tanto el cable como el receptor de 2,4 GHz; no se adivina cuál.
- La batería se comprueba con el porcentaje que Windows asocia al dispositivo y, en Bluetooth LE, con el servicio estándar cuando está accesible. Un fabricante puede leer un porcentaje propio que no está disponible para PulsoHID. Un dato ausente se muestra como no disponible, no 0%.
- RGB está disponible únicamente cuando Windows expone Iluminación dinámica para el dispositivo.
- Nombres y tarjetas ocultas se guardan en `%LOCALAPPDATA%\PulsoHID\dispositivos.json`; perfiles en `perfiles.json` en la misma carpeta.

## Abrir y compilar
En Visual Studio, **Archivo → Abrir → Carpeta** y selecciona la carpeta que contiene `Cargo.toml`. Con la cadena de herramientas Rust instalada, ejecuta `cargo run --locked` desde esa carpeta para correr el código actual. El ejecutable de `dist` sirve para probar la versión compilada sin instalar.

`cargo test --locked` ejecuta las pruebas de inventario, diseño y persistencia. El binario Windows con `--verificar` comprueba creación de ventana, detección y apertura de una tarjeta sin aplicar ajustes.

## Cambios 0.5
Recuerda los mouse encontrados (`conocidos.json`), diseño estilo Windows 11, modelos de mouse y batería por colores.
