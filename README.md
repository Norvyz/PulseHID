# PulseHID · Vista previa
Panel nativo para mouse en Windows, hecho en Rust y Win32. No requiere navegador, WebView2 ni software del fabricante para los ajustes de Windows.

1. Pulsa **+ Buscar mouse**. Solo aparecen las interfaces que Windows identifica como mouse, aunque haya otros periféricos conectados.
2. Haz clic derecho para renombrar u ocultar una tarjeta. **Ocultos** permite restaurarla; no se modifica ni desinstala el dispositivo en Windows.
3. Abre una tarjeta para ajustar velocidad del puntero, intervalo de doble clic y líneas por movimiento de rueda vertical. Escribe `Pantalla` para desplazar una pantalla por paso o `0` para desactivar ese desplazamiento.
4. Elige **Oficina, Precisión, Gaming, Multimedia** o **Lectura**. Puedes cambiar sus valores y pulsar **Actualizar perfil** sin crear otro nombre. **Aplicar a Windows** es una acción aparte.
5. En la tarjeta del mouse, **Cambiar modelo** alterna cuatro representaciones genéricas. **Girar modelo** y **Pausar giro** controlan una vista 3D local. PulseHID recuerda el modelo y si la vista quedó girando o en pausa para cada mouse. La forma no identifica ni modifica el hardware.

## Alcance
- **Aplicar a Windows** cambia los ajustes de la cuenta de Windows para todos los mouse. No cambia el DPI físico, la distancia de despegue del sensor ni el firmware. Los perfiles no se activan automáticamente.
- Bluetooth se muestra cuando se identifica. Windows suele enumerar como USB tanto el cable como el receptor de 2,4 GHz; no se adivina cuál.
- La batería se comprueba con el porcentaje que Windows asocia al dispositivo y, en Bluetooth LE, con el servicio estándar cuando está accesible. Un fabricante puede leer un porcentaje propio que no está disponible para PulsoHID. Un dato ausente se muestra como no disponible, no 0%.
- RGB está disponible únicamente cuando Windows expone Iluminación dinámica para el dispositivo.
- Nombres y tarjetas ocultas se guardan en `%LOCALAPPDATA%\PulsoHID\dispositivos.json`; los perfiles predefinidos editados se guardan aparte en `perfiles-fijos.json`. El archivo anterior `perfiles.json` no se modifica.

## Abrir y compilar
En Visual Studio, **Archivo → Abrir → Carpeta** y selecciona la carpeta que contiene `Cargo.toml`. Con la cadena de herramientas Rust instalada, ejecuta `cargo run --locked` desde esa carpeta para correr el código actual. El ejecutable de `dist` sirve para probar la versión compilada sin instalar.

`cargo test --locked` ejecuta las pruebas de inventario, diseño y persistencia. El binario Windows con `--verificar` comprueba creación de ventana, detección, apertura de una tarjeta, selección de perfil, rotación y límites de controles sin aplicar ajustes.

## Cambios 0.5
Recuerda los mouse encontrados (`conocidos.json`), diseño estilo Windows 11, modelos de mouse y batería por colores.
