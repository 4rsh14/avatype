# Adatvédelem

Hová megy a hangod? **Sehová.**

- A felismerés teljes egészében az eszközödön fut (TinyASR, CPU).
- Az egyetlen alapértelmezett hálózati tevékenység az egyszeri
  modellletöltés (36.6 MB a fa/en esetében) a Hugging Face-ről,
  SHA-256-tal ellenőrizve. Ezután az AvaType teljesen offline működik.
- Nincs fiók, nincs felhő, nincs API-kulcs, nincs előfizetés, nincs
  telemetria, nincs analitika, nincsenek hirdetések.
- A felvételek diktálás közben a memóriában maradnak, és alapértelmezés
  szerint **nem** tárolódnak tartósan.
- A beállítások, az egyéni szótár és az átírási előzmények helyi JSON-fájlok,
  amelyeket megvizsgálhatsz és törölhetsz. Az előzmények az alkalmazásban
  kikapcsolhatók és törölhetők.
- Engedélyeket csak arra kér, amire valók: mikrofont a diktáláshoz,
  accessibility-t (macOS) a szövegbeillesztéshez, teljes hozzáférést
  (iOS-billentyűzet) az App Group szövegátadáshoz.

_Ez egy kezdeti/gépi fordítás; a javítására tett hozzájárulásokat szívesen fogadjuk._
