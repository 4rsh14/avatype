# AvaType — සිංහල

AvaType යනු Linux, Windows, macOS, Android සහ iOS සඳහා නොමිලේ, විවෘත මූලාශ්‍ර, **ඔෆ්ලයින්-පළමු හඬ ටයිප් කිරීම** වේ. එය Telegram හි TinyASR INT4 මාදිලි භාවිතා කරයි: ආසන්න වශයෙන් 36 MB එක් වරක් බාගත කිරීම, ඉන් පසු සියල්ල අන්තර්ජාලය නොමැතිව ක්‍රියා කරයි. ගිණුමක් නැත, වලාකුළක් නැත, ලුහුබැඳීමක් නැත — ඔබේ හඬ කිසිවිටෙක ඔබේ උපාංගයෙන් පිටතට නොයයි.

## තත්ත්වය

මුල් සංවර්ධනය (0.1.0, තවම නිකුත් කර නැත). සම්පූර්ණ තත්ත්වය සඳහා ඉංග්‍රීසි README බලන්න.

## මූලාශ්‍රයෙන් ගොඩනඟන්න

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## බලපත්‍රය

AvaType GNU General Public License v3.0 හෝ පසුව (GPL-3.0-or-later) යටතේ බෙදා හරිනු ලැබේ, TinyASR සහ එහි මාදිලි මෙන්ම.

## සබැඳි

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_මෙම පරිවර්තනය යන්ත්‍ර-පරිවර්තනයක් සහ මූලික එකකි; එය වැඩිදියුණු කිරීමට දායකත්වයන් සාදරයෙන් පිළිගනු ලැබේ._
