# Keyboard design and language coverage (0.5.7)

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

## Layout honesty

Latin/Cyrillic/Arabic-script/Hebrew/Greek/Armenian/Georgian
languages get standard letter arrangements with long-press
variants. Indic, Ethiopic and SE-Asian scripts get alphabet
grids (independent vowels + consonants); combining signs
beyond the grid are not yet covered. Japanese is a kana
grid, Korean a jamo grid. Chinese and Cantonese use a Latin
(pinyin/jyutping) layout — there is **no candidate/
composition engine**, so Han characters cannot be typed yet;
dictation in zh/yue works normally. Suggestion wordlists
exist for Persian and English only.

## Coverage table

| Code | Language | Native | Voice | Keyboard layout | App UI strings | RTL |
|---|---|---|---|---|---|---|
| af | Afrikaans | Afrikaans | yes | Latin + long-press diacritics | English fallback | no |
| am | Amharic | አማርኛ | yes | alphabet grid | English fallback | no |
| ar | Arabic | العربية | yes | standard letter arrangement | full | yes |
| as | Assamese | অসমীয়া | yes | alphabet grid | English fallback | no |
| az | Azerbaijani | Azərbaycan | yes | Latin + long-press diacritics | English fallback | no |
| ba | Bashkir | Башҡорт | yes | standard letter arrangement | English fallback | no |
| be | Belarusian | Беларуская | yes | standard letter arrangement | English fallback | no |
| bg | Bulgarian | Български | yes | standard letter arrangement | English fallback | no |
| bn | Bengali | বাংলা | yes | alphabet grid | English fallback | no |
| bs | Bosnian | Bosanski | yes | Latin + long-press diacritics | English fallback | no |
| cs | Czech | Čeština | yes | Latin + long-press diacritics | English fallback | no |
| da | Danish | Dansk | yes | Latin + long-press diacritics | English fallback | no |
| de | German | Deutsch | yes | Latin + long-press diacritics | English fallback | no |
| el | Greek | Ελληνικά | yes | standard letter arrangement | English fallback | no |
| en | English | English | yes | hand-tuned standard | full | no |
| es | Spanish | Español | yes | Latin + long-press diacritics | English fallback | no |
| et | Estonian | Eesti | yes | Latin + long-press diacritics | English fallback | no |
| fa | Persian | فارسی | yes | hand-tuned standard | full | yes |
| fi | Finnish | Suomi | yes | Latin + long-press diacritics | English fallback | no |
| fr | French | Français | yes | Latin + long-press diacritics | English fallback | no |
| gu | Gujarati | ગુજરાતી | yes | alphabet grid | English fallback | no |
| he | Hebrew | עברית | yes | standard letter arrangement | English fallback | yes |
| hi | Hindi | हिन्दी | yes | alphabet grid | English fallback | no |
| hr | Croatian | Hrvatski | yes | Latin + long-press diacritics | English fallback | no |
| hu | Hungarian | Magyar | yes | Latin + long-press diacritics | English fallback | no |
| hy | Armenian | Հայերեն | yes | standard letter arrangement | English fallback | no |
| id | Indonesian | Bahasa Indonesia | yes | Latin + long-press diacritics | English fallback | no |
| is | Icelandic | Íslenska | yes | Latin + long-press diacritics | English fallback | no |
| it | Italian | Italiano | yes | Latin + long-press diacritics | English fallback | no |
| ja | Japanese | 日本語 | yes | kana grid | English fallback | no |
| ka | Georgian | ქართული | yes | standard letter arrangement | English fallback | no |
| kk | Kazakh | Қазақша | yes | standard letter arrangement | English fallback | no |
| km | Khmer | ខ្មែរ | yes | alphabet grid | English fallback | no |
| kn | Kannada | ಕನ್ನಡ | yes | alphabet grid | English fallback | no |
| ko | Korean | 한국어 | yes | jamo grid | English fallback | no |
| ku | Kurdish | کوردی | yes | standard letter arrangement | English fallback | yes |
| ky | Kyrgyz | Кыргызча | yes | standard letter arrangement | English fallback | no |
| lo | Lao | ລາວ | yes | alphabet grid | English fallback | no |
| lt | Lithuanian | Lietuvių | yes | Latin + long-press diacritics | English fallback | no |
| lv | Latvian | Latviešu | yes | Latin + long-press diacritics | English fallback | no |
| mk | Macedonian | Македонски | yes | standard letter arrangement | English fallback | no |
| ml | Malayalam | മലയാളം | yes | alphabet grid | English fallback | no |
| mn | Mongolian | Монгол | yes | standard letter arrangement | English fallback | no |
| mr | Marathi | मराठी | yes | alphabet grid | English fallback | no |
| ms | Malay | Bahasa Melayu | yes | Latin + long-press diacritics | English fallback | no |
| my | Burmese | မြန်မာ | yes | alphabet grid | English fallback | no |
| nl | Dutch | Nederlands | yes | Latin + long-press diacritics | English fallback | no |
| no | Norwegian | Norsk | yes | Latin + long-press diacritics | English fallback | no |
| or | Odia | ଓଡ଼ିଆ | yes | alphabet grid | English fallback | no |
| pa | Punjabi | ਪੰਜਾਬੀ | yes | alphabet grid | English fallback | no |
| pl | Polish | Polski | yes | Latin + long-press diacritics | English fallback | no |
| pt | Portuguese | Português | yes | Latin + long-press diacritics | English fallback | no |
| ro | Romanian | Română | yes | Latin + long-press diacritics | English fallback | no |
| ru | Russian | Русский | yes | standard letter arrangement | English fallback | no |
| si | Sinhala | සිංහල | yes | alphabet grid | English fallback | no |
| sk | Slovak | Slovenčina | yes | Latin + long-press diacritics | English fallback | no |
| sl | Slovenian | Slovenščina | yes | Latin + long-press diacritics | English fallback | no |
| sq | Albanian | Shqip | yes | Latin + long-press diacritics | English fallback | no |
| sr | Serbian | Српски | yes | standard letter arrangement | English fallback | no |
| sv | Swedish | Svenska | yes | Latin + long-press diacritics | English fallback | no |
| ta | Tamil | தமிழ் | yes | alphabet grid | English fallback | no |
| te | Telugu | తెలుగు | yes | alphabet grid | English fallback | no |
| tg | Tajik | Тоҷикӣ | yes | standard letter arrangement | English fallback | no |
| th | Thai | ไทย | yes | alphabet grid | English fallback | no |
| tk | Turkmen | Türkmen | yes | Latin + long-press diacritics | English fallback | no |
| tr | Turkish | Türkçe | yes | Latin + long-press diacritics | English fallback | no |
| tt | Tatar | Татарча | yes | standard letter arrangement | English fallback | no |
| uk | Ukrainian | Українська | yes | standard letter arrangement | English fallback | no |
| ur | Urdu | اردو | yes | standard letter arrangement | English fallback | yes |
| uz | Uzbek | Oʻzbek | yes | Latin + long-press diacritics | English fallback | no |
| vi | Vietnamese | Tiếng Việt | yes | Latin + long-press diacritics | English fallback | no |
| yue | Cantonese | 粵語 | yes | Latin (pinyin/jyutping), no candidate engine | English fallback | no |
| zh | Chinese | 中文 | yes | Latin (pinyin/jyutping), no candidate engine | English fallback | no |
