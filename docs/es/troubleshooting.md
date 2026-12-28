# Solución de problemas

**La descarga del modelo falla**
Comprueba la conexión y reinténtalo: las descargas se reanudan donde se detuvieron y se verifican con suma de comprobación. Tras un proxy, define `HTTPS_PROXY`. Alternativa sin conexión: copia los archivos `.gz` desde `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` a otra máquina e instálalos localmente; las sumas de comprobación en `models/manifest.json` deben coincidir.

**`avatype doctor` dice MISSING**
Ejecuta `avatype download-model`. El directorio de modelos que imprime es donde deben vivir los archivos (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**El atajo no hace nada en Linux**
Probablemente estás en Wayland. Vincula un atajo del compositor a `avatype-desktop --toggle`. En X11, comprueba que nada más posee Alt+Space.

**El texto no se inserta**
Algunas aplicaciones/compositores bloquean la entrada sintética. AvaType recurre a portapapeles + pegar; si eso también está bloqueado, copia desde la ventana de la aplicación o el historial. En macOS, concede permiso de Accesibilidad.

**Idioma incorrecto en modo automático**
Los clips muy cortos son difíciles de identificar. Pronuncia una oración completa, o elige explícitamente فارسی / English.

**El teclado de Android no aparece**
Activa AvaType en Ajustes → Idiomas y entrada → Teclado en pantalla, luego cambia de teclado con la tecla de globo. Abre primero la aplicación AvaType una vez para que el modelo se descargue.

**El teclado de iOS no puede grabar**
Correcto: Apple no permite que las extensiones de teclado usen el micrófono. Graba en la aplicación AvaType, luego inserta desde el teclado. Activa «Permitir acceso completo» para que la entrega funcione.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
