# آواتایپ برای ایجنت‌های هوش مصنوعی — آموزش راه‌اندازی MCP (0.5.0)

[English](README.md)

این آموزش طوری نوشته شده که **یک ایجنت هوش مصنوعی بتواند خودش
از اول تا آخر دنبالش کند** و سرور MCP آواتایپ را برای کاربرش
راه بیندازد؛ انسان هم می‌تواند همان قدم‌ها را دستی انجام دهد.
موضوع این صفحه خط **0.5.0** است، نسخهٔ منتشرشدهٔ فعلی
(**v0.5.0**، 2026-12-30). آرشیو agent متناسب با سیستم‌عامل را از
انتشارهای GitHub دانلود کنید، یا دقیقاً مثل پایین‌تر از سورس
بیلد کنید.

> **وضعیت صادقانه از همین اول.** ریلیز v0.5.0 در GitHub
> آرشیوهای قابل دانلود `AvaType-Agent-<version>-<os>-<arch>`
> برای هر سیستم‌عامل دارد (با پوشش SHA-256 در
> `SHA256SUMS.txt`)؛ بیلد از سورس در ادامه همچنان گزینهٔ
> پشتیبانی‌شده‌ای است.
> در 0.5.0 سرور MCP باینری مستقل **`avatype-agent`** می‌شود
> (MCP روی stdio + CLI، بدون رابط گرافیکی/دیمن/شنونده)؛ نام قدیمی
> **`avatype-mcp`** به‌صورت alias منسوخ با همان ابزارها کار
> می‌کند تا پیکربندی‌های فعلی نشکنند. مجموعهٔ مرجع کامل:
> [../fa/agent-integration/README.md](../fa/agent-integration/README.md)
> و [../fa/agent.md](../fa/agent.md). این آموزش انگلیسی و فارسی
> است؛ ۷۱ زبان دیگر README به‌روز و استاب صادقانهٔ
> agent-integration دارند.

## هر قطعه چیست

| قطعه | چیست |
|---|---|
| اپ دسکتاپ/اندروید/iOS آواتایپ | محصول تایپ صوتی که کاربر نهایی نصب می‌کند (ریلیز 0.5.0). برای MCP لازم نیست. |
| `avatype-agent` | باینری مستقل و اختیاری agent: MCP روی STDIO ‏(`avatype-agent mcp`) + CLI ‏(`transcribe`، ‏`models`، ‏`format`، ‏`registry`، ‏`doctor` و…) با خروجی `--json`. کلاینت MCP آن را پروسهٔ فرزند راه می‌اندازد؛ با خروج کلاینت خارج می‌شود. بدون دیمن، پورت و شنوندهٔ شبکه، پیش‌فرض خاموش. |
| `avatype-mcp` | باینری alias منسوخ (نام پیش از 0.5.0): اجرای خالی `avatype-mcp` همان ابزارهای MCP را عرضه می‌کند تا پیکربندی‌های فعلی کار کنند. |
| CLI ‏`avatype` | باینری همراه اختیاری از همان بیلد سورس: دانلود مدل، تشخیص `doctor`، رونویسی WAV/رسانه از ترمینال. |
| پک‌های مدل | مدل‌های گفتار TinyASR ‏(۳۸ پک، ۷۳ زبان) که یک بار از مانیفست پین‌شدهٔ آواتایپ با وریفای SHA-256 دانلود می‌شوند و بعد کاملاً آفلاین کار می‌کنند. |
| کلاینت MCP | دستیار هوش مصنوعی/ویرایشگری که کاربر همین حالا استفاده می‌کند (Claude Desktop، ‏Cursor، ‏VS Code، ‏Claude Code و…). `avatype-agent mcp` را راه می‌اندازد و ابزارهایش را صدا می‌زند. |

`avatype-agent` تعداد **۳۱ ابزار، ۶ منبع و ۵ پرامپت** عرضه می‌کند (0.5.2):
مدیریت مدل، بازرسی رسانه، رونویسی آفلاین، ساخت/ویرایش/خروجی/
مکس زیرنویس، کنترل jobها، به‌علاوهٔ ابزارهای 0.5.0 یعنی
`format_text` / ‏`detect_intent` (قالب‌بندی محلی آگاه از قصد) و
`language_availability` (رجیستری پک چندزبانه). مرجع کامل:
[../fa/mcp-tool-reference.md](../fa/mcp-tool-reference.md)؛
قواعد طراحی و امنیت: [../fa/mcp-integration.md](../fa/mcp-integration.md).

## پیش‌نیازها

- **Git** و **زنجیره‌ابزار Rust** (نسخهٔ پایدار؛ اگر
  `cargo --version` خطا داد از [rustup](https://rustup.rs) نصب
  کنید). بیلد یک‌باره است؛ باینری نهایی به Rust وابسته نیست.
- **فضای دیسک**: حدود ۱ تا ۲ گیگابایت آزاد برای بیلد سورس،
  به‌علاوهٔ پک مدل (پک پیش‌فرض انگلیسی+فارسی `en-fa` دانلودش
  36.6 مگابایت است).
- **اختیاری: FFmpeg/FFprobe نسخهٔ 4.4 یا بالاتر** (نصب سیستمی)
  برای *فایل‌های* صوتی/ویدیویی غیر از WAV. رونویسی WAV بدون آن
  هم کار می‌کند. آواتایپ FFmpeg را هرگز باندل یا خودکار نصب
  نمی‌کند. ایجنت باید **قبل از نصب پکیج سیستمی از کاربر اجازه
  بگیرد**.

بررسی کنید چه چیزهایی از قبل هست:

```sh
git --version
cargo --version
ffmpeg -version   # اختیاری؛ خط اول نسخه را نشان می‌دهد
ffprobe -version  # اختیاری
```

اگر FFmpeg نیست و کاربر پشتیبانی فایل رسانه می‌خواهد، دستورهای
معمول این‌ها هستند: `sudo pacman -S ffmpeg` ‏(Arch)،
`sudo apt install ffmpeg` ‏(Debian/Ubuntu)،
`sudo dnf install ffmpeg` ‏(Fedora)، `brew install ffmpeg`
‏(macOS/Homebrew)، `winget install Gyan.FFmpeg` یا
`choco install ffmpeg` ‏(Windows). مسیرهای غیراستاندارد را
می‌شود با متغیرهای محیطی `AVATYPE_FFMPEG=/absolute/path` و
`AVATYPE_FFPROBE=/absolute/path` مشخص کرد.

## قدم ۱ — کلون و بیلد

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-agent -p avatype-cli
```

دو باینری ساخته می‌شود (در ویندوز با پسوند `.exe`):

- لینوکس/macOS: ‏`target/release/avatype-agent` (اصلی)، ‏`target/release/avatype-mcp` (alias منسوخ) و `target/release/avatype`
- ویندوز: `target\release\avatype-agent.exe` و `target\release\avatype.exe`

**مسیر مطلق** `avatype-agent` را یادداشت کنید؛ پیکربندی کلاینت
پایین‌تر به آن نیاز دارد. مثلاً در لینوکس/macOS از داخل کلون:
`$PWD/target/release/avatype-agent`.

## قدم ۲ — وریفای باینری

```sh
./target/release/avatype-agent --version
# avatype-agent 0.5.0

./target/release/avatype-agent --help
```

`--help` تنها دو گزینه را مستند می‌کند: `--root <dir>` (قابل
تکرار؛ محدودهٔ فایل‌سیستم، بخش امنیت را ببینید) و
`--data-dir <dir>`. اجرای باینری بدون آرگومان سرور STDIO را
راه می‌اندازد و منتظر کلاینت MCP روی stdin می‌ماند — یک خط
`ready on stdio` روی **stderr** چاپ می‌کند و هیچ چیز روی stdout.
این رفتار درست است، نه هنگ؛ Ctrl-C یا بستن stdin تمامش می‌کند.
هرگز آن را داخل چیزی نپیچید که روی stdout چاپ می‌کند: stdout
جریان پروتکل MCP است و خروجی اضافه خرابش می‌کند.

تست دود اختیاری ولی توصیه‌شده — یک هندشیک واقعی MCP
‏(`initialize` ← `tools/list` ← خواندن منبع capabilities)،
بدون هیچ کلاینتی. در لینوکس/macOS:

```sh
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke-test","version":"0"}}}' \
 '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
 '{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"avatype://capabilities"}}' \
 | ./target/release/avatype-agent mcp --root "$PWD"
```

انتظار سه پاسخ JSON-RPC روی stdout داشته باشید: نتیجهٔ
`initialize` با نام سرور `avatype-agent`، نتیجهٔ `tools/list` با
۳۱ ابزار، و سند capabilities (فرمت‌ها، حضور FFmpeg، وضعیت
ارائه‌دهندهٔ ترجمه). تشخیص‌ها فقط روی stderr می‌آیند.

## قدم ۳ — نصب اولین پک مدل

رونویسی به یک پک مدل نصب‌شده نیاز دارد. دو راه معادل:

**الف. با CLI (ساده‌ترین راه، قبل از پیکربندی کلاینت):**

```sh
./target/release/avatype download-model en-fa   # انگلیسی + فارسی، 36.6 مگابایت
./target/release/avatype doctor                 # پوشه مدل، وضعیت هر فایل، پروب FFmpeg
./target/release/avatype languages              # هر ۷۳ زبان و پک‌هایشان
```

**ب. از طریق ابزارهای MCP**، وقتی کلاینت وصل شد: `list_models`
را صدا بزنید تا ۳۸ پک و وضعیت نصبشان را ببینید، بعد
`download_model` با `{"pack_id": "en-fa"}` — یک job ID برمی‌گرداند؛
`get_job_status` را تا پایان poll کنید، بعد با `verify_model` /
`get_model_status` سلامت را تأیید کنید.

در هر دو راه، دانلود فقط از مانیفست پین‌شدهٔ آواتایپ است،
قابل ادامه (resumable)، با وریفای SHA-256 و نصب اتمیک.
مدل‌ها در پوشهٔ دادهٔ کاربر زندگی می‌کنند:

- لینوکس: `~/.local/share/avatype/models`
- macOS: ‏`~/Library/Application Support/AvaType/models`
- ویندوز: `%LOCALAPPDATA%\AvaType\models`

رونوشت‌ها، زیرنویس‌ها، خروجی‌ها و متادیتای jobها کنارشان هستند
(`transcripts/`، ‏`subtitles/`، ‏`exports/`، ‏`tmp/` در پوشهٔ
دادهٔ والد). `AVATYPE_DATA_DIR` یا `--data-dir` پوشهٔ داده را
override می‌کند. بعد از دانلود مدل، رونویسی کاملاً آفلاین است.

## قدم ۴ — پیکربندی کلاینت MCP

هر کلاینت به همان دو چیز نیاز دارد: مسیر مطلق `avatype-agent` با زیرفرمان `mcp` و
یک یا چند پوشهٔ `--root` که ابزارها اجازهٔ دسترسی به آن‌ها را
دارند (مثلاً پوشهٔ رسانه‌های کاربر). اگر `--root` داده نشود،
محدوده پیش‌فرض پوشهٔ کاری فعلی سرور است، یا لیست مسیر
`AVATYPE_AGENT_ROOTS (قدیمی: AVATYPE_MCP_ROOTS)` ‏(`:` در لینوکس/macOS، ‏`;` در ویندوز).

مثال‌های پایین **شکل‌های استاندارد پیکربندی** هر کلاینت هستند؛
**روی همهٔ کلاینت‌های واقعی تست نشده‌اند** — اگر کلاینتی یکی را
رد کرد، مستندات فعلی MCP همان کلاینت را برای محل دقیق فایل و
نام کلیدها بررسی کنید. `/absolute/path/to/avatype-agent` و
`/path/to/media` را با مسیرهای واقعی جایگزین کنید. در ویندوز
مسیر `.exe` را بگذارید و بک‌اسلش‌ها را در JSON escape کنید
(`"C:\\Users\\you\\avatype\\target\\release\\avatype-agent.exe"`)،
یا از اسلش رو به جلو استفاده کنید.

**شکل عمومی `mcpServers`** (بیشتر کلاینت‌ها):

```json
{
  "mcpServers": {
    "avatype": {
      "command": "/absolute/path/to/avatype-agent",
      "args": ["mcp", "--root", "/path/to/media"]
    }
  }
}
```

**Claude Desktop** — همان شکل `mcpServers` در
`claude_desktop_config.json`
‏(macOS: ‏`~/Library/Application Support/Claude/claude_desktop_config.json`؛
ویندوز: `%APPDATA%\Claude\claude_desktop_config.json`)، بعد
Claude Desktop را ری‌استارت کنید.

**Cursor** — همان شکل `mcpServers` در `~/.cursor/mcp.json`
(سراسری) یا `.cursor/mcp.json` در پروژه، بعد Cursor را
ری‌استارت/ریلود کنید و در صفحهٔ تنظیمات MCP بررسی کنید
`avatype` وصل نشان داده شود.

**VS Code** — به کلید سطح بالای متفاوت (`servers`) و `type`
صریح توجه کنید، در `.vscode/mcp.json` فضای کاری (یا `mcp.json`
پروفایل کاربر):

```json
{
  "servers": {
    "avatype": {
      "type": "stdio",
      "command": "/absolute/path/to/avatype-agent",
      "args": ["mcp", "--root", "/path/to/media"]
    }
  }
}
```

**Claude Code** — یا با CLI:

```sh
claude mcp add avatype -- /absolute/path/to/avatype-agent mcp --root /path/to/media
```

یا فایل `.mcp.json` در ریشهٔ پروژه با همان شکل عمومی
`mcpServers` بالا.

برای خود آواتایپ هیچ API key یا حسابی لازم نیست. هرگز کلید
API ترجمه را در این پیکربندی یا آرگومان ابزارها نگذارید: ترجمه
پیش‌فرض خاموش است و اگر خواسته شود، کاربر در تنظیمات خود
آواتایپ پیکربندی‌اش می‌کند (ابزارهای MCP فقط *نام* متغیر محیطی
حاوی کلید را می‌پذیرند، به‌علاوهٔ تأیید صریح ترجمهٔ خارجی).

## پرامپت آماده برای ایجنت شما

کاربر می‌تواند این پرامپت را به ایجنتش بدهد و راه‌اندازی را
به او بسپارد:

```text
Set up AvaType's MCP server for me by following
https://github.com/4rsh14/avatype/blob/main/docs/agent-integration/README.md
(the agent tutorial; the agent binary builds from source until 0.5.0 publishes downloadable archives).

Rules:
- Check git/cargo first; ask me before installing any system
  package (Rust toolchain, FFmpeg) or using admin/sudo.
- Clone the repo, build with:
  cargo build --release -p avatype-agent -p avatype-cli
- Verify with `avatype-agent --version` and the initialize/tools-list
  smoke test from the tutorial; show me the result.
- Install the en-fa model pack (36.6 MB, SHA-256 verified) with
  `avatype download-model en-fa`, then run `avatype doctor`.
- Configure my MCP client with the absolute binary path and
  --root set to the folder I give you. Do not widen the root
  beyond what I approve.
- Test the connection: list the tools and read
  avatype://capabilities. Report exactly what worked and any
  error verbatim; do not claim success from compilation alone.
- No untrusted install scripts, no pipe-to-shell, no API keys in
  config or tool arguments.
```

## اولین گردش‌کارهایی که می‌شود امتحان کرد

وقتی وصل شد، کاربر کافی است با زبان طبیعی از ایجنتش بخواهد.
زیر کاپوت به ابزارهای زیر نگاشت می‌شوند:

- **«آواتایپ اینجا چه کارهایی می‌تواند بکند؟»** ← خواندن
  `avatype://capabilities`، ‏`list_models`،
  `list_supported_languages`.
- **«این ویس را رونویسی کن.»** ← `transcribe_audio`
  ‏(`{"path": "…/note.wav", "language": "fa"}`) یک job ID
  برمی‌گرداند؛ `get_job_status` را poll کنید، بعد
  `get_transcript`. WAV به FFmpeg نیاز ندارد؛ فرمت‌های دیگر از
  FFmpeg سیستمی استفاده می‌کنند.
- **«برای این فیلم زیرنویس بساز.»** ← `inspect_media` ←
  `list_audio_tracks` (اگر چند ترک هست) ← `transcribe_media` با
  `{"path": "…", "profile": "movie", "create_subtitles": true}` ←
  poll کردن `get_job_status` ← `get_subtitles` ←
  `export_subtitles` با
  `{"format": "srt", "output_path": "…", "confirm": true}`.
  اختیاری: `mux_subtitles` (آن هم `confirm: true`) برای نشاندن
  ترک زیرنویس در یک کپی از ویدیو؛ فایل منبع هرگز درجا تغییر
  نمی‌کند.
- **«مدل عربی را دانلود کن.»** ← `download_model`
  ‏(`{"pack_id": "ar"}` — شناسهٔ دقیق پک‌ها را از `list_models`
  بگیرید)، poll، ‏`verify_model`.

عملیات طولانی همیشه فوراً job ID برمی‌گردانند؛ ایجنت به‌جای
بلاک شدن، `get_job_status` (یا `list_jobs`) را poll می‌کند.
۵ پرامپت داخلی (`transcribe_media`، ‏`create_movie_subtitles`،
`translate_subtitles`، ‏`create_bilingual_subtitles`،
`transcribe_meeting`) نسخه‌های آمادهٔ همین گردش‌کارها هستند که
کلاینت‌ها می‌توانند مستقیم عرضه کنند.

## امنیت و مجوزها

- **فقط STDIO.** بدون دیمن، پورت، شنوندهٔ شبکه یا polling.
  کلاینت سرور را راه می‌اندازد؛ با خروج کلاینت، آن هم خارج
  می‌شود. بین نشست‌ها هیچ چیز در پس‌زمینه نمی‌دود.
- **محدودهٔ فایل‌سیستم.** ابزارها فقط به مسیرهای داخل پوشه‌های
  `--root` (یا `AVATYPE_AGENT_ROOTS (قدیمی: AVATYPE_MCP_ROOTS)`) دسترسی دارند؛ traversal با
  `..` و مسیرهای بیرونی رد می‌شوند. باریک‌ترین rootای را بدهید
  که رسانه‌های کاربر را پوشش می‌دهد.
- **تأیید برای اثرات جانبی.** حذف مدل، نوشتن فایل خروجی/مکس‌شده
  یا استخراج به مسیر خروجی انتخابی به `confirm: true` در فراخوانی
  نیاز دارد؛ بدون آن ابزار رد می‌کند و توضیح می‌دهد چه اتفاقی
  می‌افتاد. ایجنت‌ها باید قبل از تأیید از کاربر بپرسند.
- **بدون شل.** کار رسانه FFmpeg را با آرایهٔ آرگومان اجرا
  می‌کند؛ آرگومان ابزار هرگز نمی‌تواند دستور شل شود. ابزار
  دانلود با URL دلخواه وجود ندارد — مدل‌ها فقط از مانیفست
  پین‌شده می‌آیند.
- **پیش‌فرض آفلاین.** رونویسی محلی اجرا می‌شود؛ هیچ صدا یا
  رونوشتی از ماشین بیرون نمی‌رود. سرور محتوای رونوشت را در
  تشخیص‌های stderr نمی‌نویسد. تنها استفاده از شبکه، دانلود مدلی
  است که کاربر خواسته، و ترجمهٔ اختیاری از طریق ارائه‌دهنده‌ای
  که کاربر صریحاً پیکربندی کرده و برای هر فراخوانی تأیید کرده
  (`confirm_external_translation`)؛ خود کلید API هرگز آرگومان
  ابزار نیست، فقط نام یک متغیر محیطی است.
- **stdout فقط پروتکل است**؛ تشخیص‌ها به stderr می‌روند.

## عیب‌یابی

- **کلاینت هیچ ابزار آواتایپی نشان نمی‌دهد** — مسیر باینری غلط/
  غیرمطلق، ری‌استارت نشدن کلاینت بعد از ویرایش پیکربندی، یا
  تفاوت فایل/شکل کلید در آن کلاینت (VS Code از `servers`
  استفاده می‌کند، بیشتر بقیه از `mcpServers`). اول باینری را با
  `--version` در ترمینال اجرا کنید؛ بعد لاگ MCP کلاینت را برای
  خط stderr ‏`avatype-agent 0.5.0 ready on stdio` بررسی کنید.
- **`unknown argument … (try --help)`** — فقط `--root <dir>` و
  `--data-dir <dir>` وجود دارند؛ `--port`/`--host`ای در کار نیست.
- **خطاهای پروتکل/پارس JSON در کلاینت** — چیزی روی stdout سرور
  چاپ کرده (اسکریپت پوشاننده‌ای که echo می‌کند، بنر پروفایل
  شل). کلاینت را مستقیم به باینری وصل کنید، بدون پوشاننده.
- **«path outside allowed roots»** — فایل زیر یک `--root` نیست.
  آن پوشه را با اجازهٔ کاربر به‌عنوان `--root` دیگری اضافه کنید
  یا فایل را جابه‌جا کنید؛ پیش‌فرض محدوده را به `/` یا پوشهٔ
  خانه گسترش ندهید.
- **FFmpeg نیست / قدیمی است / کدک ندارد** — FFmpeg سیستمی
  4.4+ نصب کنید (دستورهای بالا) یا `AVATYPE_FFMPEG` /
  `AVATYPE_FFPROBE` را تنظیم کنید؛ رونویسی WAV در این میان
  همچنان کار می‌کند. `avatype doctor` و
  `avatype://capabilities` گزارش می‌دهند واقعاً چه چیزی پروب شد.
- **مدل نصب نیست** — `avatype download-model <pack>` یا ابزار
  `download_model` را اجرا کنید؛ با `get_model_status` /
  `avatype doctor` بررسی کنید. پک خراب به‌عنوان خراب گزارش
  می‌شود؛ اجرای دوبارهٔ دانلود تعمیرش می‌کند (قابل ادامه،
  وریفای SHA-256).
- **مشکل مسیر در ویندوز** — از `.exe` استفاده کنید، بک‌اسلش‌ها
  را در JSON escape کنید یا اسلش رو به جلو بگذارید، و مسیرهای
  دارای فاصله را با رشتهٔ JSON نقل کنید (بدون نقل‌قول اضافهٔ شل).
- **job گیر کرده به نظر می‌رسد** — `get_job_status` را برای
  پیشرفت واقعی و متن خطا poll کنید؛ `cancel_job` / `retry_job`
  روی همان متادیتای پایدار job در ری‌استارت‌ها کار می‌کنند.

## به‌روزرسانی و حذف

- **به‌روزرسانی:** در کلون `git pull` کنید، با
  `cargo build --release -p avatype-agent -p avatype-cli` دوباره
  بیلد کنید و کلاینت را ری‌استارت کنید. پک‌های مدل از همان مسیر
  دانلود وریفای‌شده با مانیفست به‌روز می‌شوند. مهاجرت پیکربندی
  از `avatype-mcp` به `avatype-agent mcp` یک تغییر تک‌خطی است
  (فرمان + آرگومان `mcp`)؛ alias در 0.5.0 کار می‌کند. هنگام
  انتشار 0.5.0 بیلد سورس را با آرشیو ریلیز
  `AvaType-Agent-<version>-<os>-<arch>` جایگزین کنید (SHA-256 را
  با `SHA256SUMS.txt` وریفای کنید) یا نصب‌کنندهٔ ریپو
  (`scripts/install.sh --agent`).
- **حذف:** ورودی `avatype` را از پیکربندی MCP کلاینت بردارید،
  کلون/بیلد `target` را حذف کنید و اختیاری پوشهٔ دادهٔ قدم ۳
  را پاک کنید (مدل‌ها، رونوشت‌ها، زیرنویس‌ها، خروجی‌ها،
  متادیتای job). چیز دیگری نصب نشده: بدون سرویس، بدون
  autostart، بدون ورودی رجیستری.

## محدودیت‌های صادقانه (0.5.0)

- آزمایشی؛ با تست دود STDIO و تست‌های واحد/یکپارچه‌سازی
  تمرین شده، **هنوز روی همهٔ کلاینت‌های واقعی MCP وریفای نشده**
  — مثال‌های پیکربندی بالا شکل‌های استاندارد هستند.
- آرشیوهای agent با 0.5.0 منتشر شده‌اند ولی آرتیفکت agent
  امضاشده/نوتارایزشده‌ای وجود ندارد (ویندوز بدون امضا، مک
  ad-hoc و بدون notarize)؛ SHA-256 را وریفای کنید.
- قالب‌بندی هیوریستیک قطعی است (خلاصهٔ استخراجی، تشخیص قصد
  نشانگرمحور)، نه LLM؛ جابه‌جایی کد fa/en در پس‌پردازش حفظ
  می‌شود ولی مدل آکوستیک هر سشن یک پک/زبان اجرا می‌کند.
- ابزارهای رسانه به بیلد FFmpeg کاربر وابسته‌اند (کدک‌ها فرق
  می‌کنند)؛ رونویسی WAV مسیر بدون FFmpeg است.
- پیشرفت job poll می‌شود؛ اعلان push ناخواسته‌ای فراتر از
  ترانسپورت MCP وجود ندارد.
- ابزار diarization یا ویرایش ASS نیست، چون آن قابلیت‌ها هنوز
  وجود ندارند — سرور فقط عملکرد واقعی عرضه می‌کند.
