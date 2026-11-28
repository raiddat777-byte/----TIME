# 日付と時刻の設定

Windows 11 の「日付と時刻の設定」ダイアログを Tauri v2、Rust、Vue で再現したアプリです。

## 起動とビルド

Windows 11 上で Node.js（20.19+ または 22.12+）、Rust（MSVC）、Visual Studio Build Tools の「C++ によるデスクトップ開発」、Microsoft Edge WebView2 Runtime が必要です。

```powershell
npm install
npm run tauri dev
```

Windows 上で `npm run tauri build` を実行すると、実行ファイルと次の 2 種類のインストーラーを作成します。

| 形式 | 出力先 |
| --- | --- |
| NSIS セットアップ (`*-setup.exe`) | `src-tauri\target\release\bundle\nsis\` |
| Windows Installer (`*.msi`) | `src-tauri\target\release\bundle\msi\` |

初回は Tauri が NSIS と WiX のビルドツールをダウンロードします。MSI のビルドには Windows のオプション機能「.NET Framework 3.5」が必要です。

## 使い方

- 初回起動時のウィンドウは 512 × 540（論理ピクセル）です。枠をドラッグすると最小 256 × 270 まで縮められます。
- ウィンドウを閉じると、最後の幅と高さを保存して次回起動時に復元します。位置は保存せず、中央に表示します。
- カレンダーの左右ボタンで月を移動し、日付を選びます。日付にフォーカスがあるときは、矢印キーで移動し Enter で選べます。
- 時刻は `16:22:30` のように入力できます。時・分・秒の位置を選び、右の上下ボタンやキーボードの上下キーで増減できます。
- **OK** は PC の時計との差分をアプリ専用の設定に保存して閉じます。再起動しても、設定した時刻から経過した時間が反映されます。**キャンセル**、右上の **閉じる**、Esc は未確定の変更を破棄します。
- **カレンダーの設定の変更** は Windows の「地域」を開きます。アプリから Windows のシステム日時や地域設定を書き換えることはありません。

`npm test` で日付・時刻のユニットテストを実行できます。
