# 故障排除

**模型下載失敗**
檢查連線再試過——下載會由中斷嘅地方
續傳，並經校驗和驗證。喺代理後面嗰陣，設定 `HTTPS_PROXY`。
離線替代方案：將 `.gz` 檔案由
`huggingface.co/TelegramMessenger/TinyASR/tree/main/models` 複製去另一部
機並喺本地安裝；`models/manifest.json` 入面嘅校驗和
必須吻合。

**`avatype doctor` 顯示 MISSING**
行 `avatype download-model`。佢印出嚟嘅模型目錄就係
檔案必須喺嘅位置（`en-fa.tzf`、`silero_vad.onnx`、`tinylid.bin`、
`tinypar.tpar`）。

**Linux 上面快捷鍵冇反應**
你可能喺 Wayland 上面。將合成器快捷鍵綁去
`avatype-desktop --toggle`。喺 X11 上面，檢查冇其他嘢霸住 Alt+Space。

**文字冇插入到**
有啲程式／合成器會阻止合成輸入。AvaType 會後備到
剪貼簿 + 貼上；如果連呢樣都阻止咗，就由程式視窗
或者歷史記錄入面複製。喺 macOS 上面，授予輔助功能權限。

**自動模式入面語言唔啱**
好短嘅片段好難識別。講一整句，或者明確
揀 فارسی / English。

**Android 鍵盤冇出現**
喺設定 → 語言同輸入法 → 螢幕鍵盤 入面啟用 AvaType，
跟住用地球鍵切換鍵盤。先開一次 AvaType
程式，等模型下載。

**iOS 鍵盤錄唔到音**
冇錯——Apple 唔容許鍵盤擴充用
咪高峰。喺 AvaType 程式入面錄音，跟住由鍵盤插入。
啟用「允許完全存取」，交接先運作到。

_呢篇係初步／機器翻譯，歡迎改善。_
