# AvaType — অসমীয়া

AvaType হৈছে Linux, Windows, macOS, Android আৰু iOS ৰ বাবে বিনামূলীয়া, মুক্ত-উৎস, **অফলাইন-প্ৰথম কণ্ঠ টাইপিং**। ই Telegram ৰ TinyASR INT4 মডেল ব্যৱহাৰ কৰে: প্ৰায় 36 MB ৰ এবাৰৰ ডাউনলোড, তাৰ পিছত সকলো ইণ্টাৰনেট অবিহনে কাম কৰে। একাউণ্ট নাই, ক্লাউড নাই, ট্ৰেকিং নাই — আপোনাৰ কণ্ঠ কেতিয়াও আপোনাৰ ডিভাইচ এৰি নাযায়।

## অৱস্থা

প্ৰাৰম্ভিক বিকাশ (0.1.0, এতিয়াও মুকলি হোৱা নাই)। সম্পূৰ্ণ অৱস্থাৰ বাবে ইংৰাজী README চাওক।

## উৎসৰ পৰা নিৰ্মাণ

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## অনুজ্ঞাপত্ৰ

AvaType GNU General Public License v3.0 বা পৰৱৰ্তী (GPL-3.0-or-later) ৰ অধীনত বিতৰণ কৰা হয়, TinyASR আৰু ইয়াৰ মডেলসমূহৰ দৰে একে অনুজ্ঞাপত্ৰ।

## সংযোগসমূহ

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_এই অনুবাদটো যন্ত্ৰ-অনুবাদিত আৰু প্ৰাৰম্ভিক; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
