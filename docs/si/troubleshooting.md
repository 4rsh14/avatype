# දෝෂ නිරාකරණය

**Model download fail වේ**
Connection check කර retry කරන්න — downloads නැවතුණු තැන සිට resume වන අතර checksum-verified. Proxy එකක් පිටුපස, `HTTPS_PROXY` set කරන්න. Offline alternative: `.gz` files `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` වෙතින් වෙනත් machine එකකට copy කර locally install කරන්න; `models/manifest.json` හි checksums match විය යුතුය.

**`avatype doctor` MISSING යැයි කියයි**
`avatype download-model` run කරන්න. එය print කරන model directory එක files තිබිය යුතු තැනයි (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Linux හි Hotkey කිසිවක් නොකරයි**
ඔබ බොහෝවිට Wayland හි සිටී. compositor shortcut එකක් `avatype-desktop --toggle` ට බඳින්න. X11 හි, වෙනත් කිසිවක් Alt+Space own නොකරන බව check කරන්න.

**Text insert නොවේ**
සමහර apps/compositors synthetic input block කරයි. AvaType clipboard + paste වෙත fallback කරයි; එයද blocked නම්, app window එකෙන් හෝ history එකෙන් copy කරන්න. macOS හි, Accessibility permission grant කරන්න.

**Auto mode හි වැරදි භාෂාව**
ඉතා short clips identify කිරීම අපහසුය. full sentence එකක් කියන්න, හෝ فارسی / English explicitly pick කරන්න.

**Android keyboard appear නොවේ**
Settings → Languages & input → On-screen keyboard හි AvaType enable කරන්න, ඉන්පසු globe key එකෙන් keyboards switch කරන්න. Model download වීමට පළමුව AvaType app එක වරක් open කරන්න.

**iOS keyboard එකට record කළ නොහැක**
නිවැරදියි — Apple keyboard extensions වලට microphone use කිරීමට allow නොකරයි. AvaType app එකේ record කරන්න, ඉන්පසු keyboard එකෙන් insert කරන්න. Handoff work කිරීමට "Allow Full Access" enable කරන්න.

_මෙම පරිවර්තනය මූලික/යන්ත්‍ර පරිවර්තනයකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
