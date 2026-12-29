# Localization (0.4.0)

AvaType has two different language concepts, and 0.4.0 keeps them
separate everywhere:

- **Interface language** — the language of menus, settings and
  labels. Persian (`fa`), English (`en`) or Arabic (`ar`) on
  desktop, Android and iOS.
- **Spoken/dictation language** — what you dictate, chosen from the
  73 TinyASR languages / 38 model packs (or `auto` language ID).
  A Persian interface can dictate English and vice versa; changing
  one never changes the other.

## Resolution order

The interface language is resolved the same way on every platform:

1. Explicit in-app choice (persisted override).
2. Per-app system language where the OS offers one (Android 13+
   per-app language / AppCompat, iOS per-app language).
3. System locales, in order (desktop: the webview's
   `navigator.languages`).
4. The dictation language, if it is fa/en/ar.
5. English.

It is **never** inferred from country, SIM, IP address or timezone.
Persian and Arabic render right-to-left (`dir=rtl`, logical layout
properties); English left-to-right. Mixed-direction text (model
names, hotkeys, file paths, version numbers inside Persian/Arabic
sentences) is bidi-isolated and stays LTR where it should.

## Where strings live

| Platform | Source | Parity gate |
|---|---|---|
| Desktop | `apps/desktop/src/locales/{fa,en,ar}.ts` (fa is the key source of truth, enforced by TypeScript types) | `tsc` in `npm run build` |
| Android | `res/values{,-fa,-ar}/strings.xml` (147 strings, 3 plurals × 3 locales) | `apps/android/scripts/check-strings.py` |
| iOS | Shared stable-key string table for app + keyboard (120 keys × 3 locales) | `apps/ios/scripts/check-strings.py` |

A missing key in any locale fails the gate; there is no silent
fallback to English for a half-translated screen.

## Docs localization

Documentation ships in English and Persian as the maintained pair
(`docs/en`, `docs/fa`). The other language folders under `docs/`
are preliminary machine translations of the README and are labelled
as such; they are repo-only and never shipped in binaries. The
73-language support claim is about dictation, not about the
interface or the docs — recognition quality is not claimed equal
for all 73 (measured evidence covers fa/en; see
[tinyasr-validation.md](tinyasr-validation.md)).

## Known limits

- Interface languages beyond fa/en/ar do not exist yet; adding one
  means a full string table + parity gate entry, not a partial
  translation.
- Long-string layout (German-style expansion, large system fonts)
  is inspected in code, not yet verified on devices; see the
  accessibility/i18n QA notes in `TESTING_MATRIX.md`.
- Arabic interface strings are new in 0.4.0 and have not had a
  native-speaker review pass yet.
