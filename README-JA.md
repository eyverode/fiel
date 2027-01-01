<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>合えば、見てわかる。</strong></p>
  <p>小さなお店のレジ、在庫、請求書を管理する、無料の Windows アプリです。インターネットなしで動きます。</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="最新版"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">ウェブサイト</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">ダウンロード</a> ·
    <a href="#デモ">映像を見る</a> ·
    <a href="#機能">機能</a> ·
    <a href="#インストール">インストール</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · 日本語 · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel：合えば、見てわかる。名前の i は針で、お金が足りない間は傾き、レジが合うとまっすぐ立つ" width="100%">
</p>

## Fiel を選ぶ理由

fiel はスペイン語で天秤の針のこと。両側が同じ重さなら、まっすぐ立ちます。小さなお店の締め作業は、たいてい電卓と紙切れ、そして残る不安です。Fiel はそれを針で行います。お札を数えると、不足や余りの分だけ針が傾き、合ったときだけ緑になります。在庫と請求書も同じウィンドウにあります。動かしているのは同じお金だからです。

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| レジの現金を数える | **標準で搭載** | [Cash Management アドオンが必要](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | シフト締め（設定で有効化） |
| 価格 | **無料** | アドオンは別料金 | [メキシコでは月額 199 MXN から](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| 記録の保存先 | **あなたのパソコン** | 各社のクラウド | 各社のクラウド |
| 店頭で販売し、レシートを発行する | いいえ | **はい** | **はい** |

<sub>Square と Alegra のページの情報（2026年12月）。どちらも POS で、できることはずっと多くあります。Fiel は帳簿をつけるだけです。</sub>

## 目次

- [Fiel を選ぶ理由](#fiel-を選ぶ理由)
- [機能](#機能)
- [デモ](#デモ)
- [スクリーンショット](#スクリーンショット)
- [インストール](#インストール)
- [使い方](#使い方)
- [ソースからビルド](#ソースからビルド)
- [補足](#補足)
- [貢献](#貢献)
- [ライセンス](#ライセンス)
- [謝辞](#謝辞)
- [Star History](#star-history)

## 機能

**レジ**
- お札と硬貨の枚数で数えます。針は差額に応じて傾き、合ったときだけ緑になります。
- 開店時の釣り銭と、現金、カード、振込、その他の入出金。レジの計算に入るのは現金だけです。
- 余りや不足とともに一日を締めます。履歴に固定され、あとから開き直すこともできます。

**在庫と請求書**
- SKU またはバーコード、原価、価格、最低在庫を持つ商品と、動きごとの残数。USB バーコードリーダーにも対応します。
- 未払い、支払い済み、期限切れの請求書、一部入金、顧客ごとの残高、添付ファイル。仕入先とその期日も扱えます。
- 在庫からの販売は、商品の価格でそのまま今日のレジにも入れられます。チェックボックスなので、破損やサンプルは除けます。

**あなたのデータ**
- Fiel がインターネットにつながることはなく、アカウントもありません。
- すべて `%APPDATA%\cierre` にあります。`datos.json` と `adjuntos` フォルダーです。
- すべての記録を含む JSON バックアップ（添付ファイルは元のフォルダーに残ります）と、Excel 用の CSV の読み込みと書き出し。
- コロンビアペソ、メキシコペソ、ドル、ユーロに対応。整数で保存するので、端数処理で1セントも失いません。

## デモ

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24秒、英語音声。最初は消音なので、音を出してご覧ください。9言語の字幕付きは[ウェブサイト](https://eyver.top/fiel/)で見られます。</sub>

## スクリーンショット

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="お札と硬貨の枚数で数えます。針は差額に応じて傾き、合ったときだけ緑になります。" width="100%"><br>お札と硬貨の枚数で数えます。針は差額に応じて傾き、合ったときだけ緑になります。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="在庫からの販売は、商品の価格でそのまま今日のレジにも入れられます。チェックボックスなので、破損やサンプルは除けます。" width="100%"><br>在庫からの販売は、商品の価格でそのまま今日のレジにも入れられます。チェックボックスなので、破損やサンプルは除けます。</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="未払い、支払い済み、期限切れの請求書、一部入金、顧客ごとの残高、添付ファイル。仕入先とその期日も扱えます。" width="100%"><br>未払い、支払い済み、期限切れの請求書、一部入金、顧客ごとの残高、添付ファイル。仕入先とその期日も扱えます。</td>
  </tr>
</table>

## インストール

1. 最新版から [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) をダウンロードして展開します。
2. `fiel.exe` を開きます。インストールは不要です。
3. レジにある金額を書き留めます。

署名のないプログラムなので、Windows が発行元不明と警告することがあります。同じリリースの `SHA256SUMS.txt` でダウンロードを確認できます。

## 使い方

| したいこと | 操作 |
| --- | --- |
| 一日を始める | **Register** → **Opening float** |
| 売上や支出を記録する | **Register** → **In** または **Out** → **Record** |
| 一日を締める | **Count & close** → お札を数える |
| 在庫や請求書で検索する | `Ctrl+F` |
| 商品や請求書を追加する | `Ctrl+N` |
| Acopio や Facturalo のデータを取り込む | **Settings** → **Import backup** |

あるべき現金は、釣り銭に現金の入金を足し、出金を引いた額です。差額は、数えた額からそれを引いたもの。プラスなら余り、マイナスなら不足です。

## ソースからビルド

安定版の Rust が必要です（Windows または Linux）。Windows では `start.bat` がビルドして起動します。

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## 補足

- POS でも会計ソフトでもなく、請求書の発行もしません。すでにある請求書を管理します。
- 締めの印刷はできず、シフトや担当者も分けません。
- 金額を伏せて数える機能はありません。数える人には、あるべき金額が見えます。
- 通貨を変えると金額の書き方が変わるだけで、換算はしません。
- アプリの表示は英語とスペイン語です。スマートフォン版はありません。
- 以前の名前は Cierre です。新しい版を開けばデータはそのまま。Cierre 1 の売掛金は請求書になります。

## 貢献

不具合の報告、アイデア、修正、翻訳を歓迎します。まず [CONTRIBUTING.md](CONTRIBUTING.md) をご覧ください。脆弱性は [SECURITY.md](SECURITY.md) の説明に従って非公開で報告してください。

## ライセンス

[MIT](LICENSE) © eyverode

## 謝辞

- フォント：[Wix Madefor](https://github.com/wix-incubator/wixmadefor)（SIL Open Font License）。
- ウィンドウ：[egui](https://github.com/emilk/egui)。
- 映像の音楽：[Kevin MacLeod](https://incompetech.com/music/royalty-free/) の「Cipher」、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。短く編集し、声と効果音を重ねました。ナレーションは ElevenLabs で作成しました。

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
