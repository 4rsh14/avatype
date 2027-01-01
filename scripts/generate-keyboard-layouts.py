#!/usr/bin/env python3
"""Generate KeyboardLayouts73.kt: a typeable layout for every
voice-supported language (73 codes in models/manifest.json).

Layouts are data, grouped by script family. Latin/Cyrillic/
Arabic-script languages get their standard letter arrangement
plus long-press variants; Indic/Ethiopic/SE-Asian scripts get
alphabet grids (vowels + consonants, combining signs on
long-press where listed); Japanese gets kana, Korean jamo,
Chinese/Cantonese a Latin (pinyin/jyutping) layout — there is
no candidate/composition engine, and that limit is documented
in docs/en/keyboard-design.md rather than hidden.

Regenerate: python3 scripts/generate-keyboard-layouts.py
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "apps/android/app/src/main/java/app/avatype/KeyboardLayouts73.kt"

# Latin-script languages: long-press diacritics per base letter.
LATIN = {
    "af": {"a": "áàäâ", "e": "éèêë", "i": "íîï", "o": "óôö", "u": "úûü", "y": "ý"},
    "az": {"a": "ə", "g": "ğ", "i": "ı", "o": "ö", "s": "ş", "u": "ü", "c": "ç"},
    "bs": {"c": "čć", "d": "đ", "s": "š", "z": "ž"},
    "cs": {"a": "á", "c": "č", "d": "ď", "e": "éě", "i": "í", "n": "ň", "o": "ó", "r": "ř", "s": "š", "t": "ť", "u": "úů", "y": "ý", "z": "ž"},
    "da": {"a": "æå", "o": "ø"},
    "de": {"a": "ä", "o": "ö", "u": "ü", "s": "ß"},
    "en": {},
    "es": {"a": "á", "e": "é", "i": "í", "o": "ó", "u": "úü", "n": "ñ"},
    "et": {"a": "ä", "o": "öõ", "u": "ü", "s": "š", "z": "ž"},
    "fi": {"a": "äå", "o": "ö"},
    "fr": {"a": "àâ", "e": "éèêë", "i": "îï", "o": "ô", "u": "ùûü", "c": "ç", "y": "ÿ"},
    "hr": {"c": "čć", "d": "đ", "s": "š", "z": "ž"},
    "hu": {"a": "á", "e": "é", "i": "í", "o": "óöő", "u": "úüű"},
    "id": {},
    "is": {"a": "áæ", "d": "ð", "e": "é", "i": "í", "o": "óö", "t": "þ", "u": "ú", "y": "ý"},
    "it": {"a": "à", "e": "èé", "i": "ì", "o": "ò", "u": "ù"},
    "lt": {"a": "ą", "c": "č", "e": "ęė", "i": "į", "s": "š", "u": "ųū", "z": "ž"},
    "lv": {"a": "ā", "c": "č", "e": "ē", "g": "ģ", "i": "ī", "k": "ķ", "l": "ļ", "n": "ņ", "s": "š", "u": "ū", "z": "ž"},
    "ms": {},
    "nl": {"e": "éë", "i": "ï", "o": "ö", "u": "ü"},
    "no": {"a": "æå", "o": "ø", "e": "é"},
    "pl": {"a": "ą", "c": "ć", "e": "ę", "l": "ł", "n": "ń", "o": "ó", "s": "ś", "z": "źż"},
    "pt": {"a": "áàâã", "e": "éê", "i": "í", "o": "óôõ", "u": "ú", "c": "ç"},
    "ro": {"a": "ăâ", "i": "î", "s": "ș", "t": "ț"},
    "sk": {"a": "áä", "c": "č", "d": "ď", "e": "é", "i": "í", "l": "ľĺ", "n": "ň", "o": "óô", "r": "ŕ", "s": "š", "t": "ť", "u": "ú", "y": "ý", "z": "ž"},
    "sl": {"c": "č", "s": "š", "z": "ž"},
    "sq": {"c": "ç", "e": "ë"},
    "sv": {"a": "äå", "o": "ö", "e": "é"},
    "tk": {"a": "ä", "c": "ç", "z": "ž", "n": "ň", "o": "ö", "s": "ş", "u": "ü", "y": "ý"},
    "tr": {"g": "ğ", "i": "ı", "o": "ö", "s": "ş", "u": "ü", "c": "ç"},
    "uz": {"o": "oʻ", "g": "gʻ"},
    "vi": {"a": "àáảãạăằắẳẵặâầấẩẫậ", "e": "èéẻẽẹêềếểễệ", "i": "ìíỉĩị", "o": "òóỏõọôồốổỗộơờớởỡợ", "u": "ùúủũụưừứửữự", "y": "ỳýỷỹỵ", "d": "đ"},
    "zh": {},
    "yue": {},
}

# Non-Latin letter rows (space-separated keys per row).
ROWS = {
    "ar": ["ض ص ث ق ف غ ع ه خ ح ج د", "ش س ي ب ل ا ت ن م ك ط", "ئ ء ؤ ر لا ى ة و ز ظ"],
    "ur": ["ق و ع ر ط ے ء ہ ح ج د", "ش س د ف گ ھ ج ک ل", "ز ش چ ط ژ ڑ د پ و ۃ"],
    "ku": ["ق و ع ە ر ط ێ ح ج د", "ش س د ف گ ه ج ک ل", "ز ش چ ط ژ ڕ د پ و ە"],
    "he": ["ק ר א ט ו ן ם פ", "ש ד ג כ ע י ח ל ך ף", "ז ס ב ה נ מ צ ת ץ"],
    "el": ["ς ε ρ τ υ θ ι ο π", "α σ δ φ γ η ξ κ λ", "ζ χ ψ ω β ν μ"],
    "hy": ["է թ փ ձ ջ ր չ ճ ժ", "ք ո ե ռ տ ը ւ ի օ պ", "ա ս դ ֆ գ հ յ կ լ", "զ ղ ց վ բ ն մ"],
    "ka": ["ქ წ ე რ ტ ყ უ ი ო პ", "ა ს დ ფ გ ჰ ჯ კ ლ", "ზ ხ ც ვ ბ ნ მ"],
    "ru": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э", "я ч с м и т ь б ю"],
    "uk": ["й ц у к е н г ш щ з х ї", "ф і в а п р о л д ж є", "я ч с м и т ь б ю ґ"],
    "be": ["й ц у к е н г ш ў з х ъ", "ф ы в а п р о л д ж э", "я ч с м і т ь б ю"],
    "bg": ["я в е р т ъ у и о п", "а с д ф г х й к л", "з ь ц ж б н м"],
    "mk": ["љ њ е р т ѕ у и о п", "а с д ф г х ј к л ч", "з џ ц в б н м"],
    "sr": ["љ њ е р т з у и о п", "а с д ф г х ј к л ч ћ", "џ ц в б н м"],
    "kk": ["ә і ң ғ ү ұ қ ө һ", "ф ы в а п р о л д ж э", "я ч с м и т ь б ю"],
    "ky": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э", "я ч с м и т ь б ю ң ү ө"],
    "tg": ["й қ у к е н г ш ҳ з х ҷ", "ф ҷ в а п р о л д ж э", "я ч с м и т ӯ б ю ғ ӣ"],
    "tt": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э ә ө", "я ч с м и т ь б ю җ ң һ"],
    "ba": ["й ц у к е н г ш щ з х ъ", "ф ы в а п р о л д ж э ғ ҙ", "я ч с м и т ь б ю ҡ ң ө ҫ ү һ ә"],
    "mn": ["й ц у к е н г ш ү з х ъ", "ф ы в а п р о л д ж э ө", "я ч с м и т ь б ю"],
    # Indic alphabet grids: independent vowels, then consonants.
    "hi": ["अ आ इ ई उ ऊ ऋ ए ऐ ओ औ", "क ख ग घ ङ च छ ज झ ञ", "ट ठ ड ढ ण त थ द ध न", "प फ ब भ म य र ल व श ष स ह"],
    "mr": ["अ आ इ ई उ ऊ ऋ ए ऐ ओ औ", "क ख ग घ ङ च छ ज झ ञ", "ट ठ ड ढ ण त थ द ध न", "प फ ब भ म य र ल व श ष स ह ळ"],
    "bn": ["অ আ ই ঈ উ ঊ ঋ এ ঐ ও ঔ", "ক খ গ ঘ ঙ চ ছ জ ঝ ঞ", "ট ঠ ড ঢ ণ ত থ দ ধ ন", "প ফ ব ভ ম য র ল শ ষ স হ"],
    "as": ["অ আ ই ঈ উ ঊ ঋ এ ঐ ও ঔ", "ক খ গ ঘ ঙ চ ছ জ ঝ ঞ", "ট ঠ ড ঢ ণ ত থ দ ধ ন", "প ফ ব ভ ম য ৰ ল শ ষ স হ"],
    "pa": ["ਅ ਆ ਇ ਈ ਉ ਊ ਏ ਐ ਓ ਔ", "ਕ ਖ ਗ ਘ ਙ ਚ ਛ ਜ ਝ ਞ", "ਟ ਠ ਡ ਢ ਣ ਤ ਥ ਦ ਧ ਨ", "ਪ ਫ ਬ ਭ ਮ ਯ ਰ ਲ ਵ ਸ ਹ"],
    "gu": ["અ આ ઇ ઈ ઉ ઊ ઋ એ ઐ ઓ ઔ", "ક ખ ગ ઘ ઙ ચ છ જ ઝ ઞ", "ટ ઠ ડ ઢ ણ ત થ દ ધ ન", "પ ફ બ ભ મ ય ર લ વ શ ષ સ હ"],
    "or": ["ଅ ଆ ଇ ଈ ଉ ଊ ଋ ଏ ଐ ଓ ଔ", "କ ଖ ଗ ଘ ଙ ଚ ଛ ଜ ଝ ଞ", "ଟ ଠ ଡ ଢ ଣ ତ ଥ ଦ ଧ ନ", "ପ ଫ ବ ଭ ମ ଯ ର ଲ ଶ ଷ ସ ହ"],
    "si": ["අ ආ ඇ ඈ ඉ ඊ උ ඌ එ ඒ ඓ ඔ ඕ", "ක ඛ ග ඝ ඞ ච ඡ ජ ඣ ඤ", "ට ඨ ඩ ඪ ණ ත ථ ද ධ න", "ප ඵ බ භ ම ය ර ල ව ශ ෂ ස හ"],
    "ta": ["அ ஆ இ ஈ உ ஊ எ ஏ ஐ ஒ ஓ", "க ங ச ஞ ட ண த ந ப ம", "ய ர ல வ ழ ள ற ன ஜ ஷ ஸ ஹ"],
    "te": ["అ ఆ ఇ ఈ ఉ ఊ ఋ ఎ ఏ ఐ ఒ ఓ", "క ఖ గ ఘ ఙ చ ఛ జ ఝ ఞ", "ట ఠ డ ఢ ణ త థ ద ధ న", "ప ఫ బ భ మ య ర ల వ శ ష స హ"],
    "kn": ["ಅ ಆ ಇ ಈ ಉ ಊ ಋ ಎ ಏ ಐ ಒ ಓ", "ಕ ಖ ಗ ಘ ಙ ಚ ಛ ಜ ಝ ಞ", "ಟ ಠ ಡ ಢ ಣ ತ ಥ ದ ಧ ನ", "ಪ ಫ ಬ ಭ ಮ ಯ ರ ಲ ವ ಶ ಷ ಸ ಹ"],
    "ml": ["അ ആ ഇ ഈ ഉ ഊ ഋ എ ഏ ഐ ഒ ഓ", "ക ഖ ഗ ഘ ങ ച ഛ ജ ഝ ഞ", "ട ഠ ഡ ഢ ണ ത ഥ ദ ധ ന", "പ ഫ ബ ഭ മ യ ര ല വ ശ ഷ സ ഹ ള"],
    "am": ["ሀ ለ ሐ መ ሠ ረ ሰ ሸ ቀ በ ተ ቸ", "ኀ ነ ኘ አ ከ ኸ ወ ዐ ዘ ዠ የ ደ ጀ", "ገ ጠ ጨ ጰ ጸ ፀ ፈ ፐ"],
    "km": ["ក ខ គ ឃ ង ច ឆ ជ ឈ ញ", "ដ ឋ ឌ ឍ ណ ត ថ ទ ធ ន", "ប ផ ព ភ ម យ រ ល វ ស ហ ឡ អ"],
    "lo": ["ກ ຂ ຄ ງ ຈ ສ ຊ ຍ ດ ຕ", "ຖ ທ ນ ບ ປ ຜ ຝ ພ ຟ ມ", "ຢ ຣ ລ ວ ຫ ອ ຮ"],
    "th": ["ก ข ค ฆ ง จ ฉ ช ซ ฌ", "ญ ฎ ฏ ฐ ฑ ฒ ณ ด ต ถ", "ท ธ น บ ป ผ ฝ พ ฟ ภ", "ม ย ร ล ว ศ ษ ส ห ฬ อ ฮ"],
    "my": ["က ခ ဂ ဃ င စ ဆ ဇ ဈ ဉ", "ဋ ဌ ဍ ဎ ဏ တ ထ ဒ ဓ န", "ပ ဖ ဗ ဘ မ ယ ရ လ ဝ သ ဟ ဠ အ"],
    "ja": ["わ ら や ま は な た さ か あ", "を り み ひ に ち し き い", "ん る ゆ む ふ ぬ つ す く う", "れ め へ ね て せ け え", "ろ よ も ほ の と そ こ お"],
    "ko": ["ㅂ ㅈ ㄷ ㄱ ㅅ ㅛ ㅕ ㅑ ㅐ ㅔ", "ㅁ ㄴ ㅇ ㄹ ㅎ ㅗ ㅓ ㅏ ㅣ", "ㅋ ㅌ ㅊ ㅍ ㅠ ㅜ ㅡ"],
}

RTL = {"ar", "fa", "ur", "ku", "he"}


def kotlin_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    lines = [
        "package app.avatype",
        "",
        "/**",
        " * Generated by scripts/generate-keyboard-layouts.py — do",
        " * not edit by hand. A typeable layout for every one of",
        " * the 73 voice-supported languages: standard letter",
        " * arrangements for Latin/Cyrillic/Arabic-script/Hebrew/",
        " * Greek/Armenian/Georgian, alphabet grids for Indic/",
        " * Ethiopic/SE-Asian scripts, kana for Japanese, jamo",
        " * for Korean, Latin (pinyin/jyutping) for Chinese/",
        " * Cantonese — no candidate engine exists, documented",
        " * in docs/en/keyboard-design.md. Persian and English",
        " * keep their hand-tuned layouts in [KeyboardLayouts].",
        " */",
        "object KeyboardLayouts73 {",
        "    /** Long-press variants for Latin-script languages. */",
        "    private val latinVariants: Map<String, Map<String, String>> = mapOf(",
    ]
    for code, variants in sorted(LATIN.items()):
        inner = ", ".join(
            f"{kotlin_str(k)} to {kotlin_str(v)}"
            for k, v in sorted(variants.items())
        )
        lines.append(f"        {kotlin_str(code)} to mapOf({inner}),")
    lines += [
        "    )",
        "",
        "    /** Letter rows for non-Latin scripts, space-separated. */",
        "    private val scriptRows: Map<String, List<String>> = mapOf(",
    ]
    for code, rows in sorted(ROWS.items()):
        inner = ", ".join(kotlin_str(r) for r in rows)
        lines.append(f"        {kotlin_str(code)} to listOf({inner}),")
    lines += [
        "    )",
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
        "     * One script key. Cased scripts (Cyrillic, Greek,",
        "     * Armenian, Georgian Mtavruli) get their uppercase",
        "     * form as the shifted label/output, derived from the",
        "     * Unicode case mapping; caseless scripts (Arabic,",
        "     * Indic, Hebrew, kana, ...) keep no shifted form,",
        "     * so shift leaves them unchanged. Without this the",
        "     * generated KeyDef(it) keys had no shifted form at",
        "     * all and shift produced no uppercase (0.5.8 fix).",
        "     */",
        "    private fun scriptKey(label: String): KeyDef {",
        "        val upper = label.uppercase()",
        "        return if (upper == label) {",
        "            KeyDef(label)",
        "        } else {",
        "            KeyDef(",
        "                label = label,",
        "                shiftedLabel = upper,",
        "                shiftedOutput = upper,",
        "            )",
        "        }",
        "    }",
        "",
        "    /**",
        "     * Rows for [code], or null for fa/en (hand-tuned in",
        "     * [KeyboardLayouts]). Bottom row is added by the view",
        "     * so space/language/enter stay identical everywhere.",
        "     */",
        "    fun letterRows(code: String): List<List<KeyDef>>? {",
        "        scriptRows[code]?.let { rows ->",
        "            return rows.map { row ->",
        "                row.split(\" \").filter { it.isNotEmpty() }",
        "                    .map { scriptKey(it) }",
        "            }",
        "        }",
        "        val variants = latinVariants[code] ?: return null",
        "        fun letters(row: String) = row.map { ch ->",
        "            val variant = variants[ch.toString()]",
        "            KeyDef(",
        "                label = ch.toString(),",
        "                shiftedLabel = ch.uppercaseChar().toString(),",
        "                shiftedOutput = ch.uppercaseChar().toString(),",
        "                longPressOutput = variant,",
        "            )",
        "        }",
        "        return listOf(",
        "            letters(\"qwertyuiop\"),",
        "            letters(\"asdfghjkl\"),",
        "            letters(\"zxcvbnm\"),",
        "        )",
        "    }",
        "}",
        "",
    ]
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT} latin={len(LATIN)} script={len(ROWS)}")


if __name__ == "__main__":
    main()
