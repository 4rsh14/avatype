# AvaType download page (staged)

`index.html` is the redesigned download page, staged in-repo for
0.5.0. It is **not deployed yet**: the live page remains
<https://4rsh14.github.io/avatype/> (gh-pages branch).

Honesty rules baked into the page:

- Every download link points at the real published **v0.4.0**
  release and is labelled v0.4.0. No 0.5.0 links, sizes, or
  checksums exist on the page, because 0.5.0 is unpublished.
- Android signed APK links to the project page (where the
  self-signed APK is hosted); the release debug APK is labelled
  testing-only. iOS shows honest simulator-only status, no IPA.
- Checksums link to the release `SHA256SUMS.txt` instead of
  embedding values that could go stale.

## What activates at 0.5.0 publish

1. Bump every `v0.4.0`/`0.4.0` in download URLs and labels to the
   published version; remove the staged-preview banner.
2. Add `avatype-agent` archive links
   (`AvaType-Agent-<version>-<os>-<arch>.*`) per desktop panel and
   flip the app-vs-agent status row to published.
3. Deploy `index.html` to the gh-pages branch (replacing the old
   page) only after the GitHub Release exists and its
   `SHA256SUMS.txt` covers every linked file.
4. Re-run the link check against the live release assets.
