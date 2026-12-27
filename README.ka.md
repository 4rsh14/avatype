# AvaType — ქართული

AvaType არის უფასო, ღია კოდის, **ოფლაინ ხმოვანი აკრეფა** Linux-ისთვის, Windows-ისთვის, macOS-ისთვის, Android-ისთვის და iOS-ისთვის. ის იყენებს Telegram-ის TinyASR INT4 მოდელებს: ერთჯერადი ჩამოტვირთვა დაახლოებით 36 მბ, შემდეგ ყველაფერი ინტერნეტის გარეშე მუშაობს. ანგარიშის გარეშე, ღრუბლის გარეშე, თვალთვალის გარეშე — თქვენი ხმა არასოდეს ტოვებს თქვენს მოწყობილობას.

## სტატუსი

ადრეული განვითარება (0.1.0, ჯერ არ გამოსულა). სრული სტატუსისთვის იხილეთ ინგლისური README.

## აწყობა საწყისი კოდიდან

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## ლიცენზია

AvaType ვრცელდება GNU General Public License v3.0 ან უფრო ახალი (GPL-3.0-or-later) ლიცენზიით, იგივე, რაც TinyASR და მისი მოდელები.

## ბმულები

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_ეს თარგმანი მანქანურია და საწყისი; მისი გაუმჯობესების წვლილი მისასალმებელია._
