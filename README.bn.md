# AvaType — বাংলা

AvaType হলো Linux, Windows, macOS, Android ও iOS-এর জন্য ফ্রি, ওপেন-সোর্স, **অফলাইন-প্রথম ভয়েস টাইপিং**। এটি Telegram-এর TinyASR INT4 মডেল ব্যবহার করে: প্রায় 36 MB একবারের ডাউনলোড, তারপর সবকিছু ইন্টারনেট ছাড়াই কাজ করে। কোনো অ্যাকাউন্ট নেই, ক্লাউড নেই, ট্র্যাকিং নেই — আপনার কণ্ঠ কখনো আপনার ডিভাইস ছেড়ে যায় না।

## অবস্থা

প্রাথমিক উন্নয়ন (0.1.0, এখনো প্রকাশিত হয়নি)। সম্পূর্ণ অবস্থার জন্য ইংরেজি README দেখুন।

## সোর্স থেকে বিল্ড

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## লাইসেন্স

AvaType GNU General Public License v3.0 বা পরবর্তী সংস্করণের (GPL-3.0-or-later) অধীনে বিতরণ করা হয়, TinyASR ও এর মডেলগুলোর মতোই।

## লিংক

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_এই অনুবাদটি মেশিন-অনূদিত ও প্রাথমিক; উন্নতির জন্য অবদান স্বাগত।_
