# সমস্যা সমাধান

**Model download fail হয়**
Connection check কৰক আৰু retry কৰক — downloads য'ত ৰৈছিল তাৰ পৰা resume হয় আৰু checksum-verified। Proxy ৰ পিছত, `HTTPS_PROXY` set কৰক। Offline alternative: `.gz` files `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` ৰ পৰা আন machine লৈ copy কৰক আৰু locally install কৰক; `models/manifest.json` ত checksums match হ'ব লাগে।

**`avatype doctor` এ MISSING কয়**
`avatype download-model` run কৰক। ই print কৰা model directory টো হৈছে য'ত files থাকিব লাগে (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`)।

**Linux ত Hotkey এ একো নকৰে**
আপুনি সম্ভৱতঃ Wayland ত আছে। এটা compositor shortcut `avatype-desktop --toggle` ৰ সৈতে বান্ধক। X11 ত, check কৰক আন একোৱে Alt+Space own নকৰে।

**Text insert নহয়**
কিছুমান apps/compositors এ synthetic input block কৰে। AvaType clipboard + paste লৈ fallback কৰে; যদি সেইটোও blocked, app window বা history ৰ পৰা copy কৰক। macOS ত, Accessibility permission grant কৰক।

**Auto mode ত ভুল ভাষা**
বহুত short clips identify কৰা কঠিন। এটা full sentence কওক, বা فارسی / English explicitly pick কৰক।

**Android keyboard appear নহয়**
Settings → Languages & input → On-screen keyboard ত AvaType enable কৰক, তাৰ পিছত globe key ৰ সৈতে keyboards switch কৰক। Model download হ'বলৈ প্ৰথমে AvaType app এবাৰ open কৰক।

**iOS keyboard এ record কৰিব নোৱাৰে**
ঠিক — Apple এ keyboard extensions ক microphone use কৰিবলৈ allow নকৰে। AvaType app ত record কৰক, তাৰ পিছত keyboard ৰ পৰা insert কৰক। Handoff work কৰিবলৈ "Allow Full Access" enable কৰক।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
