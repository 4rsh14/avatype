# AvaType — Türkçe

AvaType, Linux, Windows, macOS, Android ve iOS için ücretsiz, açık kaynaklı, **çevrimdışı sesle yazma** uygulamasıdır. Telegram'ın TinyASR INT4 modellerini kullanır: yaklaşık 36 MB'lık tek seferlik indirme, sonrasında her şey internetsiz çalışır. Hesap yok, bulut yok, takip yok — sesiniz cihazınızdan asla çıkmaz.

## Durum

Erken geliştirme (0.1.0, henüz yayınlanmadı). Tam durum için İngilizce README'ye bakın.

## Kaynak koddan derleme

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisans

AvaType, TinyASR ve modelleriyle aynı lisans olan GNU General Public License v3.0 veya sonrası (GPL-3.0-or-later) ile dağıtılır.

## Bağlantılar

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Bu çeviri makine çevirisidir ve ön hazırlık aşamasındadır; iyileştirmek için katkılar memnuniyetle karşılanır._
