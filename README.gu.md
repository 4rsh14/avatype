# AvaType — ગુજરાતી

AvaType એ Linux, Windows, macOS, Android અને iOS માટે મફત, ઓપન-સોર્સ, **ઑફલાઇન-પ્રથમ વૉઇસ ટાઇપિંગ** છે. તે Telegram ના TinyASR INT4 મૉડેલોનો ઉપયોગ કરે છે: લગભગ 36 MB નું એકવારનું ડાઉનલોડ, પછી બધું ઇન્ટરનેટ વિના કામ કરે છે. કોઈ એકાઉન્ટ નહીં, કોઈ ક્લાઉડ નહીં, કોઈ ટ્રેકિંગ નહીં — તમારો અવાજ ક્યારેય તમારું ડિવાઇસ છોડતો નથી.

## સ્થિતિ

પ્રારંભિક વિકાસ (0.1.0, હજુ પ્રકાશિત થયું નથી). સંપૂર્ણ સ્થિતિ માટે અંગ્રેજી README જુઓ.

## સોર્સમાંથી બિલ્ડ કરો

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## લાઇસન્સ

AvaType GNU General Public License v3.0 અથવા પછીના સંસ્કરણ (GPL-3.0-or-later) હેઠળ વિતરિત થાય છે, TinyASR અને તેના મૉડેલો જેવું જ લાઇસન્સ.

## લિંક્સ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_આ અનુવાદ મશીન-અનુવાદિત અને પ્રારંભિક છે; તેને સુધારવા માટેના યોગદાનનું સ્વાગત છે._
