# AvaType download page

`index.html` is the redesigned download page for 0.5.0. It is
deployed to the live page <https://4rsh14.github.io/avatype/>
(gh-pages branch) as part of the 0.5.0 publish: activation happens
only after the GitHub Release exists and its `SHA256SUMS.txt`
covers every linked file, with the real artifact sizes/checksums
filled in at that point.

Honesty rules baked into the page:

- Every download link points at the real published **v0.5.0**
  release and is labelled v0.5.0 — no invented links, sizes, or
  checksums; values come from the actual release artifacts.
- Android signed APK links to the project page (where the
  self-signed APK is hosted); the release debug APK is labelled
  testing-only. iOS shows honest simulator-only status, no IPA.
- `avatype-agent` archives
  (`AvaType-Agent-<version>-<os>-<arch>.*`) are linked per desktop
  panel, labelled published.
- Checksums link to the release `SHA256SUMS.txt` instead of
  embedding values that could go stale.

## Activation checklist (done at each publish)

1. Bump every version in download URLs and labels to the
   published version; remove any staged-preview banner.
2. Add/refresh `avatype-agent` archive links per desktop panel
   and flip the app-vs-agent status row to published.
3. Deploy `index.html` to the gh-pages branch (replacing the old
   page) only after the GitHub Release exists and its
   `SHA256SUMS.txt` covers every linked file.
4. Re-run the link check against the live release assets.
