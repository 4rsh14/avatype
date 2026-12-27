# AvaType — मराठी

AvaType हे Linux, Windows, macOS, Android आणि iOS साठी मोफत, ओपन-सोर्स, **ऑफलाइन-प्रथम व्हॉइस टायपिंग** आहे. ते Telegram चे TinyASR INT4 मॉडेल वापरते: सुमारे 36 MB चे एकदाच डाउनलोड, त्यानंतर सर्व काही इंटरनेटशिवाय कार्य करते. खाते नाही, क्लाउड नाही, ट्रॅकिंग नाही — तुमचा आवाज कधीही तुमच्या डिव्हाइसबाहेर जात नाही.

## स्थिती

प्रारंभिक विकास (0.1.0, अद्याप प्रसिद्ध नाही). संपूर्ण स्थितीसाठी इंग्रजी README पहा.

## सोर्समधून बिल्ड करा

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## परवाना

AvaType GNU General Public License v3.0 किंवा नंतरच्या (GPL-3.0-or-later) अंतर्गत वितरित केले जाते, TinyASR आणि त्याच्या मॉडेलप्रमाणेच.

## दुवे

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_हे भाषांतर यंत्र-भाषांतरित आणि प्रारंभिक आहे; ते सुधारण्यासाठी योगदान स्वागतार्ह आहे._
