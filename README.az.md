# AvaType — Azərbaycan

AvaType Linux, Windows, macOS, Android və iOS üçün pulsuz, açıq mənbəli, **oflayn səsli yazı** tətbiqidir. Telegram-ın TinyASR INT4 modellərindən istifadə edir: təxminən 36 MB birdəfəlik yükləmə, sonra hər şey internetsiz işləyir. Hesab yoxdur, bulud yoxdur, izləmə yoxdur — səsiniz heç vaxt cihazınızdan çıxmır.

## Vəziyyət

Erkən inkişaf mərhələsi (0.1.0, hələ buraxılmayıb). Tam vəziyyət üçün ingilis README-yə baxın.

## Mənbədən yığmaq

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Lisenziya

AvaType GNU General Public License v3.0 və ya sonrakı versiya (GPL-3.0-or-later) ilə yayılır, TinyASR və modelləri ilə eyni lisenziya.

## Keçidlər

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Bu tərcümə maşın tərcüməsidir və ilkindir; təkmilləşdirmək üçün töhfələr xoş qarşılanır._
