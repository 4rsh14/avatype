# Privacidad

¿A dónde va tu voz? **A ninguna parte.**

- El reconocimiento se ejecuta completamente en tu dispositivo (TinyASR, CPU).
- La única actividad de red por defecto es la descarga única del modelo (36,6 MB para fa/en) desde Hugging Face, verificada con SHA-256. Después de eso, AvaType funciona completamente sin conexión.
- Sin cuenta, sin nube, sin clave de API, sin suscripción, sin telemetría, sin analítica, sin anuncios.
- Las grabaciones se mantienen en memoria durante el dictado y **no** se persisten por defecto.
- Los ajustes, el diccionario personalizado y el historial de transcripción son archivos JSON locales que puedes inspeccionar y eliminar. El historial se puede desactivar y borrar en la aplicación.
- Los permisos se solicitan solo para lo que hacen: micrófono para dictar, accesibilidad (macOS) para insertar texto, acceso completo (teclado iOS) para la entrega de texto mediante App Group.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
