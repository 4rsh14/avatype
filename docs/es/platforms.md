# Notas de plataforma y limitaciones

La evidencia de pruebas está etiquetada: compilado / unitario / integración / emulador / físico. Una plataforma solo es «compatible» con evidencia al nivel afirmado.

## Linux (x86_64 probado; ARM64 mediante CI)

- Aplicación de escritorio: Tauri 2 + WebKitGTK. Dependencias de compilación (Debian/Ubuntu): `libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev`. Arch: `webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg alsa-lib xdotool`.
- X11: el atajo global (Alt+Space) y la escritura sintética funcionan.
- Wayland (Hyprland/KDE/GNOME): los compositores controlan los atajos globales y la entrada sintética. Vincula un atajo del compositor a `avatype-desktop --toggle` (la instancia única lo reenvía a la aplicación en ejecución). La inserción de texto puede recurrir a portapapeles + pegar; algunos compositores restringen incluso eso — la transcripción permanece visible en la aplicación y el historial para copia manual. Es un límite de plataforma, documentado en lugar de eludido.
- Modelos: `~/.local/share/avatype/models/`.

## Windows (x86_64 mediante CI; ARM64 planeado)

- Atajo global, bandeja, escritura sintética con respaldo de portapapeles.
- Modelos: `%LOCALAPPDATA%\AvaType\models\`.
- Bundles MSI + NSIS desde CI; sin firmar hasta que se configure la firma.

## macOS (Apple Silicon + Intel mediante CI)

- Atajo global, bandeja en la barra de menús. La escritura sintética requiere permiso de Accesibilidad; sin él, se usa el respaldo de portapapeles.
- El permiso de micrófono se solicita en el primer dictado.
- Modelos: `~/Library/Application Support/AvaType/models/`.
- DMG desde CI; notarización solo con secretos de firma configurados.

## Android (ARM64 principal; armv7 + x86_64 incluidos)

- Aplicación Kotlin nativa + IME real (`InputMethodService`) seleccionable en Ajustes → Idiomas y entrada → Teclado en pantalla.
- Se requiere permiso de micrófono; modelo almacenado en almacenamiento privado de la aplicación.
- APK de depuración, APK de release y AAB desde CI. Firma de release solo con secretos de keystore; sin publicación en Play Store sin autorización explícita.

## iOS / iPadOS (ARM64)

- Las extensiones de teclado **no tienen acceso al micrófono** (regla de Apple). AvaType no elude esto: graba en la aplicación contenedora, transcribe en el dispositivo, y la extensión de teclado inserta el texto desde el App Group compartido. Respaldo de copiar/compartir incluido.
- El teclado necesita «Permitir acceso completo» para la entrega mediante App Group.
- Builds de simulador sin firmar en CI; IPA firmado solo con secretos de firma. Sin publicación en App Store sin autorización explícita.

_Esta traducción es una traducción inicial/automática; las mejoras son bienvenidas._
