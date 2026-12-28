# Integritet

Vart tar din röst vägen? **Ingenstans.**

- Igenkänningen körs helt på din enhet (TinyASR, CPU).
- Den enda standardnätverksaktiviteten är engångsnedladdningen av
  modellen (36,6 MB för fa/en) från Hugging Face, verifierad med
  SHA-256. Därefter fungerar AvaType helt offline.
- Inget konto, inget moln, ingen API-nyckel, ingen prenumeration,
  ingen telemetri, ingen analys, inga annonser.
- Inspelningar hålls i minnet under dikteringen och sparas **inte**
  som standard.
- Inställningar, anpassad ordbok och transkriptionshistorik är lokala
  JSON-filer som du kan granska och radera. Historiken kan stängas av
  och rensas i appen.
- Behörigheter begärs endast för vad de gör: mikrofon för diktering,
  Hjälpmedel (macOS) för textinfogning, full åtkomst (iOS-tangentbord)
  för App Group-textöverlämningen.

---
*Detta är en första/maskinell översättning; förbättringar är välkomna.*
