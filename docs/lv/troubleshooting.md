# Problēmu novēršana

**Modeļa lejupielāde neizdodas**
Pārbaudiet savienojumu un mēģiniet vēlreiz — lejupielādes atsākas no
vietas, kur apstājās, un tiek pārbaudītas ar kontrolsummu. Aiz
starpniekservera iestatiet `HTTPS_PROXY`. Bezsaistes alternatīva:
nokopējiet `.gz` failus no
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` citā
datorā un instalējiet tos vietēji; kontrolsummām failā
`models/manifest.json` jāsakrīt.

**`avatype doctor` saka MISSING**
Palaidiet `avatype download-model`. Tā izdrukātais modeļu katalogs ir
vieta, kur failiem jāatrodas (`en-fa.tzf`, `silero_vad.onnx`,
`tinylid.bin`, `tinypar.tpar`).

**Īsinājumtaustiņš Linux vidē neko nedara**
Jūs, visticamāk, esat Wayland vidē. Piesaistiet kompozitora
īsinājumtaustiņu komandai `avatype-desktop --toggle`. X11 vidē
pārbaudiet, vai nekas cits nepieder Alt+Space.

**Teksts netiek ievietots**
Dažas lietotnes/kompozitori bloķē sintētisko ievadi. AvaType
atgriežas pie starpliktuves + ielīmēšanas; ja arī tas ir bloķēts,
kopējiet no lietotnes loga vai vēstures. macOS vidē piešķiriet
Accessibility atļauju.

**Nepareiza valoda auto režīmā**
Ļoti īsus klipus ir grūti identificēt. Runājiet pilnu teikumu vai
skaidri izvēlieties فارسی / English.

**Android tastatūra neparādās**
Iespējojiet AvaType sadaļā Settings → Languages & input → On-screen
keyboard, pēc tam pārslēdziet tastatūras ar globusa taustiņu. Vispirms
vienreiz atveriet AvaType lietotni, lai modelis lejupielādētos.

**iOS tastatūra nevar ierakstīt**
Pareizi — Apple neļauj tastatūras paplašinājumiem izmantot mikrofonu.
Ierakstiet AvaType lietotnē, pēc tam ievietojiet no tastatūras.
Iespējojiet “Allow Full Access”, lai nodošana darbotos.

_Šis ir sākotnējs mašīntulkojums, un tā uzlabojumi ir ļoti gaidīti._
