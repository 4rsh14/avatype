# গোপনীয়তা

আপোনাৰ কণ্ঠ ক'লৈ যায়? **ক'লৈকো নাযায়।**

- Recognition সম্পূৰ্ণ আপোনাৰ device ত চলে (TinyASR, CPU)।
- একমাত্ৰ default network activity হৈছে এবাৰৰ model download (fa/en ৰ বাবে 36.6 MB) Hugging Face ৰ পৰা, SHA-256 ৰ দ্বাৰা verified। তাৰ পিছত, AvaType সম্পূৰ্ণ offline কাম কৰে।
- Account নাই, cloud নাই, API key নাই, subscription নাই, telemetry নাই, analytics নাই, ads নাই।
- Recordings dictation ৰ সময়ত memory ত থাকে আৰু default ত persisted **নহয়**।
- Settings, custom dictionary আৰু transcription history local JSON files যিবোৰ আপুনি inspect আৰু delete কৰিব পাৰে। History app ত off আৰু clear কৰিব পাৰি।
- Permissions কেৱল সিহঁতে যি কৰে তাৰ বাবে request হয়: dictation ৰ বাবে microphone, text insertion ৰ বাবে accessibility (macOS), App Group text handoff ৰ বাবে full access (iOS keyboard)।

_এই অনুবাদটো প্ৰাৰম্ভিক/যন্ত্ৰ-অনুবাদ; ইয়াক উন্নত কৰিবলৈ অৱদান আদৰণীয়।_
