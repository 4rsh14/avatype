#!/usr/bin/env python3
"""Generate KeyboardLayouts73.kt: a typeable layout for every
voice-supported language (73 codes in models/manifest.json).

Layouts are data, grouped by script family, audited against
the standard / most-used national layout for each language
(0.5.8 amendment; per-language basis and simplifications are
documented in docs/en/keyboard-design.md):

- Latin: real national rows where they differ from QWERTY
  (German/Czech/Slovak/Croatian/Bosnian/Slovenian/Hungarian
  QWERTZ, French AZERTY, Turkish Q, Azerbaijani, Spanish ñ,
  Portuguese ç, Scandinavian å/æ/ø/ö/ä, Estonian, Icelandic,
  Uzbek oʻ/gʻ keys); QWERTY + long-press diacritics where
  that IS the standard (Polish programmers, Lithuanian,
  Latvian, Romanian, Albanian, Turkmen, Vietnamese Telex,
  Dutch, Italian, ...).
- Cyrillic/Arabic-script/Hebrew/Greek/Armenian/Georgian:
  standard national arrangements, with letters that live on
  the physical shift layer as long-press variants (Georgian
  თ შ ჩ ძ ჟ ღ ჭ, Macedonian ѓ ќ ж ш, Serbian ђ ж ш,
  Bulgarian щ ю, Urdu/Kurdish shifted letters, Greek tonos).
  Kazakh and Bashkir get their extra letters as a fourth
  row instead of cramming them into the bottom row.
- Hindi/Marathi: InScript (base|shifted token pairs).
  Other Indic scripts: alphabet grid + a dependent-sign
  (matra/virama) row, so real words can be composed.
- Thai/Khmer/Lao/Burmese: consonant grid + vowel-sign and
  tone/mark rows (not Kedmanee etc., documented).
- Amharic: base-order fidel grid (vowel orders are a
  documented simplification). Japanese: gojūon kana grid
  with dakuten/small-kana long-press (no flick/romaji
  conversion). Korean: standard dubeolsik with shifted
  tense consonants. Chinese/Cantonese: Latin
  (pinyin/jyutping) — no candidate engine, documented.

Row strings are space-separated keys in VISUAL left-to-right
order (physical key positions). RTL-script rows are NOT
mirrored: ض is the leftmost Persian key, as on a physical
keyboard and in Gboard. A token may carry a shifted form
as "base|shifted" (InScript, Korean tense jamo).

Regenerate: python3 scripts/generate-keyboard-layouts.py
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "apps/android/app/src/main/java/app/avatype/KeyboardLayouts73.kt"

# Latin-script languages: long-press diacritics per base letter.
# Letters that are base keys in LATIN_ROWS below are not
# repeated here. Long-press commits the FIRST variant only
# (no popup chooser yet), so order matters.
LATIN = {
    "af": {"a": "áàäâ", "e": "éèêë", "i": "íîï", "o": "óôö", "u": "úûü", "y": "ý"},
    "az": {"g": "ğ"},
    "bs": {"c": "čć", "d": "đ", "s": "š", "z": "ž"},
    "cs": {"a": "á", "c": "č", "d": "ď", "e": "éě", "i": "í", "n": "ň", "o": "ó", "r": "ř", "s": "š", "t": "ť", "u": "úů", "y": "ý", "z": "ž"},
    "da": {},
    "de": {"s": "ß"},
    "en": {},
    "es": {"a": "á", "e": "é", "i": "í", "o": "ó", "u": "úü"},
    "et": {"o": "õ", "s": "š", "z": "ž"},
    "fi": {},
    "fr": {"a": "àâ", "e": "éèêë", "i": "îï", "o": "ô", "u": "ùûü", "c": "ç", "y": "ÿ"},
    "hr": {"c": "čć", "d": "đ", "s": "š", "z": "ž"},
    "hu": {"i": "í", "o": "óöő", "u": "úüű"},
    "id": {},
    "is": {"a": "á", "e": "é", "i": "í", "o": "óö", "t": "þ", "u": "ú", "y": "ý"},
    "it": {"a": "à", "e": "èé", "i": "ì", "o": "ò", "u": "ù"},
    "lt": {"a": "ą", "c": "č", "e": "ęė", "i": "į", "s": "š", "u": "ųū", "z": "ž"},
    "lv": {"a": "ā", "c": "č", "e": "ē", "g": "ģ", "i": "ī", "k": "ķ", "l": "ļ", "n": "ņ", "s": "š", "u": "ū", "z": "ž"},
    "ms": {},
    "nl": {"e": "éë", "i": "ï", "o": "ö", "u": "ü"},
    "no": {"e": "é"},
    "pl": {"a": "ą", "c": "ć", "e": "ę", "l": "ł", "n": "ń", "o": "ó", "s": "ś", "z": "źż"},
    "pt": {"a": "áàâã", "e": "éê", "i": "í", "o": "óôõ", "u": "ú"},
    "ro": {"a": "ăâ", "i": "î", "s": "ș", "t": "ț"},
    "sk": {"a": "áä", "c": "č", "d": "ď", "e": "é", "i": "í", "l": "ľĺ", "n": "ň", "o": "óô", "r": "ŕ", "s": "š", "t": "ť", "u": "ú", "y": "ý", "z": "ž"},
    "sl": {"c": "č", "s": "š", "z": "ž"},
    "sq": {"c": "ç", "e": "ë"},
    "sv": {"e": "é"},
    "tk": {"a": "ä", "c": "ç", "z": "ž", "n": "ň", "o": "ö", "s": "ş", "u": "ü", "y": "ý"},
    "tr": {"u": "ü"},
    "uz": {},
    "vi": {"a": "àáảãạăằắẳẵặâầấẩẫậ", "e": "èéẻẽẹêềếểễệ", "i": "ìíỉĩị", "o": "òóỏõọôồốổỗộơờớởỡợ", "u": "ùúủũụưừứửữự", "y": "ỳýỷỹỵ", "d": "đ"},
    "zh": {},
    "yue": {},
}

_QWERTY = ["q w e r t y u i o p", "a s d f g h j k l", "z x c v b n m"]
_QWERTZ = ["q w e r t z u i o p", "a s d f g h j k l", "y x c v b n m"]

# National Latin rows where the standard is not plain QWERTY.
# Codes absent here use QWERTY (see module docstring).
LATIN_ROWS = {
    "az": ["q w e r t y u i o p ö", "a s d f g h j k l ı ə",
           "z x c v b n m ç ş"],
    "bs": _QWERTZ,
    "cs": _QWERTZ,
    "da": ["q w e r t y u i o p å", "a s d f g h j k l æ ø",
           "z x c v b n m"],
    "de": ["q w e r t z u i o p ü", "a s d f g h j k l ö ä",
           "y x c v b n m"],
    "es": ["q w e r t y u i o p", "a s d f g h j k l ñ",
           "z x c v b n m"],
    "et": ["q w e r t y u i o p ü", "a s d f g h j k l ö ä",
           "z x c v b n m"],
    "fi": ["q w e r t y u i o p å", "a s d f g h j k l ö ä",
           "z x c v b n m"],
    "fr": ["a z e r t y u i o p", "q s d f g h j k l m",
           "w x c v b n"],
    "hr": _QWERTZ,
    "hu": ["q w e r t z u i o p ő", "a s d f g h j k l é á",
           "y x c v b n m"],
    "is": ["q w e r t y u i o p ð", "a s d f g h j k l æ",
           "z x c v b n m"],
    "no": ["q w e r t y u i o p å", "a s d f g h j k l æ ø",
           "z x c v b n m"],
    "pt": ["q w e r t y u i o p", "a s d f g h j k l ç",
           "z x c v b n m"],
    "sk": _QWERTZ,
    "sl": _QWERTZ,
    "sv": ["q w e r t y u i o p å", "a s d f g h j k l ö ä",
           "z x c v b n m"],
    "tr": ["q w e r t y u ı o p ğ", "a s d f g h j k l ş i",
           "z x c v b n m ö ç"],
    "uz": ["q w e r t y u i o p oʻ", "a s d f g h j k l gʻ",
           "z x c v b n m"],
}

# Non-Latin letter rows (space-separated keys per row, visual
# left-to-right; "base|shifted" where shift is not uppercase).
ROWS = {
    # Arabic standard (physical/Gboard order, ض leftmost).
    "ar": ["ض ص ث ق ف غ ع ه خ ح ج د", "ش س ي ب ل ا ت ن م ك ط",
           "ئ ء ؤ ر لا ى ة و ز ظ"],
    # Urdu phonetic (CRULP/Gboard order); the shifted-layer
    # letters are long-press variants (see SCRIPT_VARIANTS).
    "ur": ["ق و ع ر ت ے ء ی ہ پ", "ا س د ف گ ح ج ک ل",
           "ز ش چ ط ب ن م"],
    # Kurdish Sorani phonetic order; خ ع غ ڵ long-press.
    "ku": ["ق و ە ر ت ی ئ ح ۆ پ", "ا س د ف گ ه ژ ک ل ێ",
           "ز ش چ ڕ ب ن م ڤ"],
    "he": ["ק ר א ט ו ן ם פ", "ש ד ג כ ע י ח ל ך ף",
           "ז ס ב ה נ מ צ ת ץ"],
    # Greek standard; tonos forms are long-press variants.
    "el": ["ς ε ρ τ υ θ ι ο π", "α σ δ φ γ η ξ κ λ",
           "ζ χ ψ ω β ν μ"],
    # Armenian Eastern phonetic, incl. the number-row letters.
    "hy": ["է թ փ ձ ջ ր չ ճ ժ", "ք ո ե ռ տ ը ւ ի օ պ",
           "ա ս դ ֆ գ հ յ կ լ", "զ ղ ց վ բ ն մ"],
    # Georgian QWERTY-phonetic; თ შ ჩ ძ ჟ ღ ჭ long-press.
    "ka": ["ქ წ ე რ ტ ყ უ ი ო პ", "ა ს დ ფ გ ჰ ჯ კ ლ",
           "ზ ხ ც ვ ბ ნ მ"],
    "ru": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э",
           "я ч с м и т ь б ю"],
    "uk": ["й ц у к е н г ш щ з х ї", "ф і в а п р о л д ж є",
           "я ч с м и т ь б ю ґ"],
    "be": ["й ц у к е н г ш ў з х ъ", "ф ы в а п р о л д ж э",
           "я ч с м і т ь б ю"],
    # Bulgarian BDS; щ/ю long-press (ш/я).
    "bg": ["я в е р т ъ у и о п", "а с д ф г х й к л",
           "з ь ц ж б н м ч ш"],
    # Macedonian; ѓ ќ ж ш long-press.
    "mk": ["љ њ е р т ѕ у и о п", "а с д ф г х ј к л ч",
           "з џ ц в б н м"],
    # Serbian Cyrillic; ђ ж ш long-press.
    "sr": ["љ њ е р т з у и о п", "а с д ф г х ј к л ч ћ",
           "џ ц в б н м"],
    # Kazakh: extra letters as their own row over ЙЦУКЕН —
    # the old layout replaced the top row with them and lost
    # й ц у к е н г ш з х entirely.
    "kk": ["ә і ң ғ ү ұ қ ө һ", "й ц у к е н г ш щ з х",
           "ф ы в а п р о л д ж э", "я ч с м и т ь б ю"],
    "ky": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э",
           "я ч с м и т ь б ю ң ү ө"],
    # Tajik; ъ long-press on ҷ (its physical position).
    "tg": ["й қ у к е н г ш ҳ з х ҷ", "ф ё в а п р о л д ж э",
           "я ч с м и т ӯ б ю ғ ӣ"],
    "tt": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э ә ө",
           "я ч с м и т ь б ю җ ң һ"],
    # Bashkir: extra letters as their own row (the old bottom
    # row crammed 15 keys across).
    "ba": ["ғ ҙ ҡ ң ө ҫ ү һ ә", "й ц у к е н г ш щ з х ъ",
           "ф ы в а п р о л д ж э", "я ч с м и т ь б ю"],
    "mn": ["й ц у к е н г ш ү з х ъ", "ф ы в а п р о л д ж э ө",
           "я ч с м и т ь б ю"],
    # Hindi/Marathi InScript: base|shifted pairs.
    "hi": ["ौ|औ ै|ऐ ा|आ ी|ई ू|ऊ ब|भ ह|ङ ग|घ द|ध ज|झ ड|ढ ़|ञ",
           "ो|ओ े|ए ्|अ ि|इ ु|उ प|फ र|ऱ क|ख त|थ च|छ ट|ठ",
           "ॅ|ऎ ं|ः म|ण न|ऩ व ल|ळ स|श य"],
    "mr": ["ौ|औ ै|ऐ ा|आ ी|ई ू|ऊ ब|भ ह|ङ ग|घ द|ध ज|झ ड|ढ ़|ञ",
           "ो|ओ े|ए ्|अ ि|इ ु|उ प|फ र|ऱ क|ख त|थ च|छ ट|ठ",
           "ॅ|ऎ ं|ः म|ण न|ऩ व ल|ळ स|श य"],
    # Other Indic: alphabet grid + dependent-sign row
    # (anusvara, visarga, matras, virama, chandrabindu).
    "bn": ["অ আ ই ঈ উ ঊ ঋ এ ঐ ও ঔ", "ক খ গ ঘ ঙ চ ছ জ ঝ ঞ",
           "ট ঠ ড ঢ ণ ত থ দ ধ ন", "প ফ ব ভ ম য র ল শ ষ স হ",
           "ং া ি ী ু ূ ে ৈ ো ৌ ্"],
    "as": ["অ আ ই ঈ উ ঊ ঋ এ ঐ ও ঔ", "ক খ গ ঘ ঙ চ ছ জ ঝ ঞ",
           "ট ঠ ড ঢ ণ ত থ দ ধ ন", "প ফ ব ভ ম য ৰ ল শ ষ স হ",
           "ং া ি ী ু ূ ে ৈ ো ৌ ্"],
    "pa": ["ਅ ਆ ਇ ਈ ਉ ਊ ਏ ਐ ਓ ਔ", "ਕ ਖ ਗ ਘ ਙ ਚ ਛ ਜ ਝ ਞ",
           "ਟ ਠ ਡ ਢ ਣ ਤ ਥ ਦ ਧ ਨ", "ਪ ਫ ਬ ਭ ਮ ਯ ਰ ਲ ਵ ਸ ਹ",
           "ਂ ਾ ਿ ੀ ੁ ੂ ੇ ੈ ੋ ੌ ੍ ੱ"],
    "gu": ["અ આ ઇ ઈ ઉ ઊ ઋ એ ઐ ઓ ઔ", "ક ખ ગ ઘ ઙ ચ છ જ ઝ ઞ",
           "ટ ઠ ડ ઢ ણ ત થ દ ધ ન", "પ ફ બ ભ મ ય ર લ વ શ ષ સ હ",
           "ં ા િ ી ુ ૂ ે ૈ ો ૌ ્"],
    "or": ["ଅ ଆ ଇ ଈ ଉ ଊ ଋ ଏ ଐ ଓ ଔ", "କ ଖ ଗ ଘ ଙ ଚ ଛ ଜ ଝ ଞ",
           "ଟ ଠ ଡ ଢ ଣ ତ ଥ ଦ ଧ ନ", "ପ ଫ ବ ଭ ମ ଯ ର ଲ ଶ ଷ ସ ହ",
           "ଂ ା ି ୀ ୁ ୂ େ ୈ ୋ ୌ ୍"],
    "si": ["අ ආ ඇ ඈ ඉ ඊ උ ඌ එ ඒ ඓ ඔ ඕ", "ක ඛ ග ඝ ඞ ච ඡ ජ ඣ ඤ",
           "ට ඨ ඩ ඪ ණ ත ථ ද ධ න", "ප ඵ බ භ ම ය ර ල ව ශ ෂ ස හ",
           "ං ා ැ ෑ ි ී ු", "ූ ේ ෛ ො ෝ ෞ ්"],
    "ta": ["அ ஆ இ ஈ உ ஊ எ ஏ ஐ ஒ ஓ", "க ங ச ஞ ட ண த ந ப ம",
           "ய ர ல வ ழ ள ற ன ஜ ஷ ஸ ஹ",
           "ா ி ீ ு ூ ெ ே ை ொ ோ ௌ ்"],
    "te": ["అ ఆ ఇ ఈ ఉ ఊ ఋ ఎ ఏ ఐ ఒ ఓ", "క ఖ గ ఘ ఙ చ ఛ జ ఝ ఞ",
           "ట ఠ డ ఢ ణ త థ ద ధ న", "ప ఫ బ భ మ య ర ల వ శ ష స హ",
           "ం ా ి ీ ు ూ ే ై ో ౌ ్"],
    "kn": ["ಅ ಆ ಇ ಈ ಉ ಊ ಋ ಎ ಏ ಐ ಒ ಓ", "ಕ ಖ ಗ ಘ ಙ ಚ ಛ ಜ ಝ ಞ",
           "ಟ ಠ ಡ ಢ ಣ ತ ಥ ದ ಧ ನ", "ಪ ಫ ಬ ಭ ಮ ಯ ರ ಲ ವ ಶ ಷ ಸ ಹ",
           "ಂ ಾ ಿ ೀ ು ೂ ೇ ೈ ೋ ೌ ್"],
    "ml": ["അ ആ ഇ ഈ ഉ ഊ ഋ എ ഏ ഐ ഒ ഓ", "ക ഖ ഗ ഘ ങ ച ഛ ജ ഝ ഞ",
           "ട ഠ ഡ ഢ ണ ത ഥ ദ ധ ന", "പ ഫ ബ ഭ മ യ ര ല വ ശ ഷ സ ഹ ള",
           "ം ാ ി ീ ു ൂ േ ൈ ോ ൌ ്"],
    # Amharic base-order fidel grid (vowel orders: documented
    # simplification, no per-consonant order keys yet).
    "am": ["ሀ ለ ሐ መ ሠ ረ ሰ ሸ ቀ በ ተ ቸ", "ኀ ነ ኘ አ ከ ኸ ወ ዐ ዘ ዠ የ ደ ጀ",
           "ገ ጠ ጨ ጰ ጸ ፀ ፈ ፐ"],
    # Khmer/Lao/Thai/Burmese: consonant grid + vowel signs
    # (and Thai tone marks) so words can be composed.
    "km": ["ក ខ គ ឃ ង ច ឆ ជ ឈ ញ", "ដ ឋ ឌ ឍ ណ ត ថ ទ ធ ន",
           "ប ផ ព ភ ម យ រ ល វ ស ហ ឡ អ",
           "ា ិ ី ឹ ឺ ុ ូ ួ", "ើ ឿ ៀ េ ែ ៃ ោ ៅ ំ ះ ៈ ្"],
    "lo": ["ກ ຂ ຄ ງ ຈ ສ ຊ ຍ ດ ຕ", "ຖ ທ ນ ບ ປ ຜ ຝ ພ ຟ ມ",
           "ຢ ຣ ລ ວ ຫ ອ ຮ",
           "ະ ັ າ ິ ີ ຶ ື ຸ ູ", "ເ ແ ໂ ໃ ໄ ່ ້ ໊ ໋"],
    "th": ["ก ข ค ฆ ง จ ฉ ช ซ ฌ", "ญ ฎ ฏ ฐ ฑ ฒ ณ ด ต ถ",
           "ท ธ น บ ป ผ ฝ พ ฟ ภ", "ม ย ร ล ว ศ ษ ส ห ฬ อ ฮ",
           "ะ า ิ ี ึ ื ุ", "ู เ แ โ ใ ไ ำ",
           "่ ้ ๊ ๋ ็ ์ ๆ ฯ"],
    "my": ["က ခ ဂ ဃ င စ ဆ ဇ ဈ ဉ", "ဋ ဌ ဍ ဎ ဏ တ ထ ဒ ဓ န",
           "ပ ဖ ဗ ဘ မ ယ ရ လ ဝ သ ဟ ဠ အ",
           "ာ ိ ီ ု ူ ေ ဲ", "ံ ့ း ် ျ ြ ွ ှ"],
    # Japanese gojūon grid; dakuten/small kana long-press.
    "ja": ["わ ら や ま は な た さ か あ", "を り み ひ に ち し き い",
           "ん る ゆ む ふ ぬ つ す く う", "れ め へ ね て せ け え",
           "ろ よ も ほ の と そ こ お"],
    # Korean dubeolsik; shifted tense consonants ㅃㅉㄸㄲㅆ, ㅒㅖ.
    "ko": ["ㅂ|ㅃ ㅈ|ㅉ ㄷ|ㄸ ㄱ|ㄲ ㅅ|ㅆ ㅛ ㅕ ㅑ ㅐ|ㅒ ㅔ|ㅖ",
           "ㅁ ㄴ ㅇ ㄹ ㅎ ㅗ ㅓ ㅏ ㅣ", "ㅋ ㅌ ㅊ ㅍ ㅠ ㅜ ㅡ"],
}

# Long-press variants for script layouts (first variant is
# what long-press commits; see LATIN note).
SCRIPT_VARIANTS = {
    "ar": {"ا": "أإآ"},
    "ur": {"ع": "غ", "ت": "ٹ", "س": "ص", "ش": "ث", "د": "ڈ",
           "ح": "خ", "ط": "ظ", "ز": "ض", "ر": "ڑ", "ن": "ں",
           "ا": "آ", "و": "ؤ", "ی": "ئ", "ہ": "ھ"},
    "ku": {"ح": "خ", "ئ": "ع", "گ": "غ", "ل": "ڵ"},
    "el": {"α": "ά", "ε": "έ", "η": "ή", "ι": "ί", "ο": "ό",
           "υ": "ύ", "ω": "ώ"},
    "ka": {"ტ": "თ", "ს": "შ", "ც": "ჩ", "ზ": "ძ", "ჯ": "ჟ",
           "გ": "ღ", "წ": "ჭ"},
    "bg": {"ш": "щ", "я": "ю"},
    "mk": {"г": "ѓ", "к": "ќ", "з": "ж", "с": "ш"},
    "sr": {"д": "ђ", "з": "ж", "с": "ш"},
    "tg": {"ҷ": "ъ"},
    "hi": {"स": "ष"},
    "mr": {"स": "ष"},
    "ja": {"か": "が", "さ": "ざ", "た": "だ", "は": "ば",
           "つ": "っ", "や": "ゃ", "ゆ": "ゅ", "よ": "ょ",
           "あ": "ぁ", "い": "ぃ", "う": "ぅ", "え": "ぇ",
           "お": "ぉ"},
}

RTL = {"ar", "fa", "ur", "ku", "he"}


def kotlin_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def kotlin_map_of_maps(name, data, doc):
    lines = [f"    /** {doc} */",
             f"    private val {name}: Map<String, Map<String, String>> = mapOf("]
    for code, variants in sorted(data.items()):
        inner = ", ".join(
            f"{kotlin_str(k)} to {kotlin_str(v)}"
            for k, v in sorted(variants.items())
        )
        lines.append(f"        {kotlin_str(code)} to mapOf({inner}),")
    lines.append("    )")
    return lines


def kotlin_map_of_rows(name, data, doc):
    lines = [f"    /** {doc} */",
             f"    private val {name}: Map<String, List<String>> = mapOf("]
    for code, rows in sorted(data.items()):
        inner = ", ".join(kotlin_str(r) for r in rows)
        lines.append(f"        {kotlin_str(code)} to listOf({inner}),")
    lines.append("    )")
    return lines


def main():
    lines = [
        "package app.avatype",
        "",
        "/**",
        " * Generated by scripts/generate-keyboard-layouts.py — do",
        " * not edit by hand. A typeable layout for every one of",
        " * the 73 voice-supported languages, audited against the",
        " * standard / most-used national layout per language",
        " * (0.5.8): national Latin rows (QWERTZ, AZERTY, Turkish",
        " * Q, Scandinavian, ...), standard Cyrillic/Arabic-",
        " * script/Hebrew/Greek/Armenian/Georgian arrangements,",
        " * Hindi/Marathi InScript, Indic/SE-Asian grids with",
        " * dependent-sign rows, kana grid, Korean dubeolsik,",
        " * Latin (pinyin/jyutping) for Chinese/Cantonese — no",
        " * candidate engine exists. Per-language basis and",
        " * simplifications: docs/en/keyboard-design.md. Persian",
        " * and English keep hand-tuned layouts in",
        " * [KeyboardLayouts]. Rows are VISUAL left-to-right",
        " * (physical key positions); RTL scripts are not",
        " * mirrored — ض is the leftmost Persian/Arabic key.",
        " */",
        "object KeyboardLayouts73 {",
    ]
    lines += kotlin_map_of_maps(
        "latinVariants", LATIN, "Long-press variants, Latin script.")
    lines.append("")
    lines += kotlin_map_of_rows(
        "latinRows", LATIN_ROWS,
        "National Latin rows where not plain QWERTY.")
    lines.append("")
    lines += kotlin_map_of_rows(
        "scriptRows", ROWS,
        "Letter rows for non-Latin scripts, space-separated.")
    lines.append("")
    lines += kotlin_map_of_maps(
        "scriptVariants", SCRIPT_VARIANTS,
        "Long-press variants, non-Latin scripts.")
    lines += [
        "",
        "    fun isRtl(code: String): Boolean = code in RTL_CODES",
        "",
        "    private val RTL_CODES = setOf("
        + ", ".join(kotlin_str(c) for c in sorted(RTL)) + ")",
        "",
        "    /** True when [code] has a layout here (all 73 do). */",
        "    fun supports(code: String): Boolean =",
        "        code == \"fa\" || code == \"en\" ||",
        "            code in latinVariants || code in scriptRows",
        "",
        "    /**",
        "     * One script key. An explicit shifted form in the data",
        "     * (\"base|shifted\": InScript, Korean tense jamo) wins;",
        "     * otherwise cased scripts (Cyrillic, Greek, Armenian,",
        "     * Georgian Mtavruli) shift to their Unicode uppercase",
        "     * and caseless scripts keep no shifted form, so shift",
        "     * leaves them unchanged (0.5.8 uppercase fix).",
        "     */",
        "    private fun scriptKey(",
        "        token: String,",
        "        variant: String?,",
        "    ): KeyDef {",
        "        val parts = token.split(\"|\")",
        "        val label = parts[0]",
        "        val shifted = parts.getOrNull(1)",
        "            ?: label.uppercase().takeIf { it != label }",
        "        return KeyDef(",
        "            label = label,",
        "            shiftedLabel = shifted,",
        "            shiftedOutput = shifted,",
        "            longPressOutput = variant,",
        "        )",
        "    }",
        "",
        "    /**",
        "     * Rows for [code], or null for fa/en (hand-tuned in",
        "     * [KeyboardLayouts]). Bottom row is added by the view",
        "     * so space/language/enter stay identical everywhere.",
        "     */",
        "    fun letterRows(code: String): List<List<KeyDef>>? {",
        "        scriptRows[code]?.let { rows ->",
        "            val variants = scriptVariants[code].orEmpty()",
        "            return rows.map { row ->",
        "                row.split(\" \").filter { it.isNotEmpty() }",
        "                    .map { token ->",
        "                        scriptKey(",
        "                            token,",
        "                            variants[token.substringBefore(\"|\")],",
        "                        )",
        "                    }",
        "            }",
        "        }",
        "        val variants = latinVariants[code] ?: return null",
        "        val rows = latinRows[code] ?: listOf(",
        "            \"q w e r t y u i o p\",",
        "            \"a s d f g h j k l\",",
        "            \"z x c v b n m\",",
        "        )",
        "        return rows.map { row ->",
        "            row.split(\" \").filter { it.isNotEmpty() }",
        "                .map { token ->",
        "                    // Turkish/Azerbaijani dotted capital İ:",
        "                    // Unicode default uppercase of i is I,",
        "                    // which is the capital of ı, not of i.",
        "                    val shifted = if (",
        "                        token == \"i\" &&",
        "                        (code == \"tr\" || code == \"az\")",
        "                    ) {",
        "                        \"İ\"",
        "                    } else {",
        "                        token.uppercase()",
        "                    }",
        "                    KeyDef(",
        "                        label = token,",
        "                        shiftedLabel = shifted,",
        "                        shiftedOutput = shifted,",
        "                        longPressOutput = variants[token],",
        "                    )",
        "                }",
        "        }",
        "    }",
        "}",
        "",
    ]
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT} latin={len(LATIN)} script={len(ROWS)}")


if __name__ == "__main__":
    main()
