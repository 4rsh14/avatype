# Keyboard design and language coverage (0.5.8)

AvaType is not a Persian-only product. Persian is a strength —
offline Persian dictation and a dedicated ZWNJ key — not the
boundary: all **73 voice-supported languages** (38 packs; the
manifest count is 73 language codes, verified against
`models/manifest.json`) are typeable on the Android keyboard,
and the app UI is complete in English, Persian and Arabic
with a documented English fallback for the other 70.

## What changed in 0.5.7

The pre-0.5.7 keyboard stacked an oversized Speak bar and an
open-app button above cramped twelve-across Persian rows —
nearly twice the height of a mature keyboard. Now:

- Voice is a mic button in the toolbar strip, always visible
  (also beside suggestions), with a dictation-language chip.
  Setup problems show as one slim notice banner.
- While recording, a compact voice panel (state, live
  preview, pause/cancel/finish) replaces the key rows.
- Persian: eleven keys per letter row (چ on the third row),
  optically centred glyphs, dedicated نیم‌فاصله key.
- Geometry is responsive (`KeyboardGeometry`): derived from
  width, orientation and the user's height scale; about
  262 dp total on a typical 392 dp phone, shorter in
  landscape. No fixed pixel dimensions.
- Toolbar actions (clipboard/emoji/cursor/settings) are
  configurable in Settings; voice always stays. Optional
  key haptics.
- Globe tap cycles enabled keyboard languages; long-press
  opens the picker with all 73. Typing language and
  dictation language are independent.

## Layout audit in 0.5.8

Every layout was checked against the standard / most-used
national arrangement for its language. Key rows are physical
positions and always render left-to-right — including
Persian, Arabic, Urdu, Kurdish and Hebrew. Before 0.5.8 the
RTL container mirrored those rows, so Persian appeared to
start چ ح خ ه ع from the left; the data was in standard
order, the rendering was reversed. Persian now matches
ISIRI/Gboard exactly: ض ص ث ق ف غ ع ه خ ح ج / ش س ی ب ل ا ت ن
م ک گ / ظ ط ژ ز ر ذ د پ و چ, all 32 letters as base keys
(ژ is its own key, not shifted ز), no shift key, آ/ؤ/ئ and
vowel marks on long-press.

Latin layouts use real national rows where the standard is
not QWERTY (German/Czech/Slovak/Croatian/Bosnian/Slovenian/
Hungarian QWERTZ, French AZERTY, Turkish Q with ı/ğ/ş/ö/ç
keys and i→İ, Azerbaijani, Spanish ñ, Portuguese ç,
Danish/Norwegian å/æ/ø, Swedish/Finnish å/ö/ä, Estonian,
Icelandic ð/æ, Uzbek oʻ/gʻ). Where QWERTY + long-press
diacritics IS the standard (Polish programmers, Lithuanian,
Latvian, Romanian, Albanian, Turkmen, Vietnamese, Dutch,
Italian), it stays and the table says so.

## Layout honesty

Cyrillic/Arabic-script/Hebrew/Greek/Armenian/Georgian
languages get standard national arrangements; letters that
live on the physical shift layer are long-press variants
(Georgian თშჩძჟღჭ, Macedonian ѓќжш, Serbian ђжш, Bulgarian
щю, Urdu/Kurdish shifted letters, Greek tonos). Kazakh and
Bashkir extra letters get their own row over ЙЦУКЕН (the
old Kazakh layout had replaced the top row with them and
lost й ц у к е н г ш з х; Urdu/Kurdish rows had duplicate
keys and missing letters — all fixed). Hindi/Marathi use
InScript with its shift layer. Other Indic scripts and
Thai/Khmer/Lao/Burmese use alphabet grids plus
dependent-sign rows so real words can be composed; these
are not InScript/Kedmanee. Amharic is a base-order fidel
grid — vowel orders are not yet covered. Japanese is a
gojūon kana grid with dakuten/small-kana long-press (no
flick or romaji conversion), Korean is standard dubeolsik
with shifted tense jamo. Chinese and Cantonese use a Latin
(pinyin/jyutping) layout — there is **no candidate/
composition engine**, so Han characters cannot be typed yet;
dictation in zh/yue works normally. Long-press commits the
first variant only (no popup chooser yet). Suggestion
wordlists exist for Persian and English only.

## Coverage table

| Code | Language | Native | Voice | Keyboard layout | App UI strings | RTL |
|---|---|---|---|---|---|---|
| af | Afrikaans | Afrikaans | yes | QWERTY + long-press diacritics | English fallback | no |
| am | Amharic | አማርኛ | yes | fidel grid, base order only (vowel orders not yet) | English fallback | no |
| ar | Arabic | العربية | yes | Arabic standard, ض leftmost (not mirrored) | full | yes |
| as | Assamese | অসমীয়া | yes | alphabet grid + dependent-sign row | English fallback | no |
| az | Azerbaijani | Azərbaycan | yes | Azerbaijani rows (ö/ı/ə/ç/ş keys, ğ long-press, i→İ) | English fallback | no |
| ba | Bashkir | Башҡорт | yes | ЙЦУКЕН + Bashkir extra-letter row | English fallback | no |
| be | Belarusian | Беларуская | yes | Belarusian ЙЦУКЕН (ў/і) | English fallback | no |
| bg | Bulgarian | Български | yes | Bulgarian BDS, щ/ю long-press | English fallback | no |
| bn | Bengali | বাংলা | yes | alphabet grid + dependent-sign row | English fallback | no |
| bs | Bosnian | Bosanski | yes | QWERTZ + long-press čćđšž | English fallback | no |
| cs | Czech | Čeština | yes | QWERTZ + long-press diacritics | English fallback | no |
| da | Danish | Dansk | yes | Danish rows (å/æ/ø keys) | English fallback | no |
| de | German | Deutsch | yes | QWERTZ, ü/ö/ä keys, ß long-press | English fallback | no |
| el | Greek | Ελληνικά | yes | Greek standard, tonos long-press | English fallback | no |
| en | English | English | yes | QWERTY hand-tuned | full | no |
| es | Spanish | Español | yes | Spanish rows, ñ key, accents long-press | English fallback | no |
| et | Estonian | Eesti | yes | Estonian rows (ü/ö/ä keys, õ long-press) | English fallback | no |
| fa | Persian | فارسی | yes | ISIRI/Gboard Persian hand-tuned, ض leftmost, ژ own key, no shift | full | yes |
| fi | Finnish | Suomi | yes | Finnish rows (å/ö/ä keys) | English fallback | no |
| fr | French | Français | yes | AZERTY, accents/ç long-press | English fallback | no |
| gu | Gujarati | ગુજરાતી | yes | alphabet grid + dependent-sign row | English fallback | no |
| he | Hebrew | עברית | yes | Hebrew standard, not mirrored | English fallback | yes |
| hi | Hindi | हिन्दी | yes | InScript (shift layer incl. independent vowels) | English fallback | no |
| hr | Croatian | Hrvatski | yes | QWERTZ + long-press čćđšž | English fallback | no |
| hu | Hungarian | Magyar | yes | QWERTZ, ő/é/á keys, other accents long-press | English fallback | no |
| hy | Armenian | Հայերեն | yes | Armenian Eastern phonetic incl. number-row letters | English fallback | no |
| id | Indonesian | Bahasa Indonesia | yes | QWERTY | English fallback | no |
| is | Icelandic | Íslenska | yes | Icelandic rows (ð/æ keys, þ long-press) | English fallback | no |
| it | Italian | Italiano | yes | QWERTY + long-press accents | English fallback | no |
| ja | Japanese | 日本語 | yes | gojūon kana grid, dakuten/small kana long-press (no flick) | English fallback | no |
| ka | Georgian | ქართული | yes | Georgian phonetic, თშჩძჟღჭ long-press | English fallback | no |
| kk | Kazakh | Қазақша | yes | ЙЦУКЕН + Kazakh extra-letter row | English fallback | no |
| km | Khmer | ខ្មែរ | yes | consonant grid + vowel-sign rows | English fallback | no |
| kn | Kannada | ಕನ್ನಡ | yes | alphabet grid + dependent-sign row | English fallback | no |
| ko | Korean | 한국어 | yes | dubeolsik, shifted tense jamo ㅃㅉㄸㄲㅆ | English fallback | no |
| ku | Kurdish | کوردی | yes | Sorani phonetic, خ/ع/غ/ڵ long-press, not mirrored | English fallback | yes |
| ky | Kyrgyz | Кыргызча | yes | ЙЦУКЕН + ң/ү/ө | English fallback | no |
| lo | Lao | ລາວ | yes | consonant grid + vowel/tone-sign rows | English fallback | no |
| lt | Lithuanian | Lietuvių | yes | QWERTY + long-press diacritics (standard) | English fallback | no |
| lv | Latvian | Latviešu | yes | QWERTY + long-press diacritics (standard) | English fallback | no |
| mk | Macedonian | Македонски | yes | Macedonian standard, ѓ/ќ/ж/ш long-press | English fallback | no |
| ml | Malayalam | മലയാളം | yes | alphabet grid + dependent-sign row | English fallback | no |
| mn | Mongolian | Монгол | yes | Mongolian Cyrillic (ү/ө) | English fallback | no |
| mr | Marathi | मराठी | yes | InScript (shift layer, ळ on shift-ल) | English fallback | no |
| ms | Malay | Bahasa Melayu | yes | QWERTY | English fallback | no |
| my | Burmese | မြန်မာ | yes | consonant grid + vowel/medial-sign rows | English fallback | no |
| nl | Dutch | Nederlands | yes | QWERTY + long-press diacritics | English fallback | no |
| no | Norwegian | Norsk | yes | Norwegian rows (å/æ/ø keys) | English fallback | no |
| or | Odia | ଓଡ଼ିଆ | yes | alphabet grid + dependent-sign row | English fallback | no |
| pa | Punjabi | ਪੰਜਾਬੀ | yes | alphabet grid + dependent-sign row | English fallback | no |
| pl | Polish | Polski | yes | QWERTY + long-press diacritics (Polish programmers standard) | English fallback | no |
| pt | Portuguese | Português | yes | Portuguese rows, ç key, accents long-press | English fallback | no |
| ro | Romanian | Română | yes | QWERTY + long-press ăâîșț | English fallback | no |
| ru | Russian | Русский | yes | ЙЦУКЕН | English fallback | no |
| si | Sinhala | සිංහල | yes | alphabet grid + dependent-sign rows | English fallback | no |
| sk | Slovak | Slovenčina | yes | QWERTZ + long-press diacritics | English fallback | no |
| sl | Slovenian | Slovenščina | yes | QWERTZ + long-press čšž | English fallback | no |
| sq | Albanian | Shqip | yes | QWERTY + long-press ç/ë | English fallback | no |
| sr | Serbian | Српски | yes | Serbian Cyrillic, ђ/ж/ш long-press | English fallback | no |
| sv | Swedish | Svenska | yes | Swedish rows (å/ö/ä keys) | English fallback | no |
| ta | Tamil | தமிழ் | yes | alphabet grid + dependent-sign row | English fallback | no |
| te | Telugu | తెలుగు | yes | alphabet grid + dependent-sign row | English fallback | no |
| tg | Tajik | Тоҷикӣ | yes | Tajik standard, ъ long-press | English fallback | no |
| th | Thai | ไทย | yes | consonant grid + vowel/tone rows (not Kedmanee) | English fallback | no |
| tk | Turkmen | Türkmen | yes | QWERTY + long-press diacritics | English fallback | no |
| tr | Turkish | Türkçe | yes | Turkish Q (ı/ğ/ş/i/ö/ç keys, ü long-press, i→İ) | English fallback | no |
| tt | Tatar | Татарча | yes | ЙЦУКЕН + ә/ө/җ/ң/һ | English fallback | no |
| uk | Ukrainian | Українська | yes | Ukrainian ЙЦУКЕН (ї/і/є/ґ) | English fallback | no |
| ur | Urdu | اردو | yes | Urdu phonetic, shifted letters long-press, not mirrored | English fallback | yes |
| uz | Uzbek | Oʻzbek | yes | QWERTY + oʻ/gʻ keys | English fallback | no |
| vi | Vietnamese | Tiếng Việt | yes | QWERTY + long-press tone letters (Telex-style base) | English fallback | no |
| yue | Cantonese | 粵語 | yes | Latin (jyutping), no candidate engine | English fallback | no |
| zh | Chinese | 中文 | yes | Latin (pinyin), no candidate engine | English fallback | no |
