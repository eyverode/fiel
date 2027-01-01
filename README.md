<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>When it adds up, it shows.</strong></p>
  <p>A free Windows app that keeps the cash register, the stock and the invoices of a small shop. It works without internet.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Latest release"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Website</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Download</a> ·
    <a href="#demo">Watch the film</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Issues</a>
  </p>

  <p><sub>English · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: When it adds up, it shows. The i of the name is a needle that leans while money is missing and stands straight when the drawer balances" width="100%">
</p>

## Why Fiel

In Spanish, the fiel is the needle of a scale: when both sides weigh the same, it stands straight. Closing a small shop usually means a calculator, a piece of paper and a doubt. Fiel does it with a needle: you count the notes, it leans by what is missing or left over, and it turns green only when it balances. Stock and invoices live in the same window, because they move the same money.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Counting the drawer | **Included** | [With the Cash Management add-on](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Shift closing, turned on in settings |
| Price | **Free** | The add-on is paid separately | [From MXN 199 a month in Mexico](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Your records | **On your computer** | In their cloud | In their cloud |
| Sells at the counter and issues receipts | No | **Yes** | **Yes** |

<sub>Taken from Square’s and Alegra’s own pages in December 2026. They are points of sale and do much more; Fiel only keeps the accounts.</sub>

## Table of contents

- [Why Fiel](#why-fiel)
- [Features](#features)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)
- [Star History](#star-history)

## Features

**Register**
- Count by notes and coins. The needle leans with the difference and turns green only when it balances.
- Opening float and movements by cash, card, transfer or other. Only cash counts for the drawer.
- Close the day with its surplus or shortage. It stays locked in the history, and you can reopen it.

**Stock and invoices**
- Products with SKU or barcode, cost, price and minimum stock, with the balance after each movement. It works with USB barcode scanners.
- Invoices pending, paid or overdue, partial payments, balance per customer and attachments. Suppliers too, with their due dates.
- A sale from the stock can also enter today’s register, at the product’s price. It is a checkbox, so breakages and samples stay out.

**Your data**
- Fiel never connects to the internet, and there is no account.
- Everything is in `%APPDATA%\cierre`: `datos.json` and the `adjuntos` folder.
- One JSON backup with all your records (attachments stay in their folder), and CSV import and export for Excel.
- Colombian pesos, Mexican pesos, dollars or euros, kept as whole numbers so no cent is lost to rounding.

## Demo

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 seconds. It starts muted: turn the sound on. With subtitles in nine languages, on [the website](https://eyver.top/fiel/).</sub>

## Screenshots

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Count by notes and coins. The needle leans with the difference and turns green only when it balances." width="100%"><br>Count by notes and coins. The needle leans with the difference and turns green only when it balances.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="A sale from the stock can also enter today’s register, at the product’s price. It is a checkbox, so breakages and samples stay out." width="100%"><br>A sale from the stock can also enter today’s register, at the product’s price. It is a checkbox, so breakages and samples stay out.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Invoices pending, paid or overdue, partial payments, balance per customer and attachments. Suppliers too, with their due dates." width="100%"><br>Invoices pending, paid or overdue, partial payments, balance per customer and attachments. Suppliers too, with their due dates.</td>
  </tr>
</table>

## Installation

1. Download [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) from the latest release and unzip it.
2. Open `fiel.exe`. There is nothing to install.
3. Write down what is in the drawer.

Windows may warn that the publisher is unknown, because the program isn’t signed. `SHA256SUMS.txt`, in the same release, lets you check the download.

## Usage

| To… | Do this |
| --- | --- |
| Start the day | **Register** → **Opening float** |
| Write down a sale or an expense | **Register** → **In** or **Out** → **Record** |
| Close the day | **Count & close** → count the notes |
| Search in Inventory or Invoices | `Ctrl+F` |
| Add a product or an invoice | `Ctrl+N` |
| Bring data from Acopio or Facturalo | **Settings** → **Import backup** |

Expected cash is the opening float plus cash in minus cash out. The difference is what you counted minus that: positive is a surplus, negative a shortage.

## Building from source

You need stable Rust, on Windows or Linux. On Windows, `start.bat` builds it and opens it.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Notes

- It isn’t a point of sale or accounting software, and it doesn’t issue invoices. It keeps track of the ones you already have.
- It doesn’t print the closing, and it doesn’t separate shifts or people.
- There is no blind count: whoever counts can see how much there should be.
- Changing the currency changes how amounts are written. It doesn’t convert them.
- The app speaks English and Spanish. There is no phone version.
- It used to be called Cierre. Open the new version and your data is there; the receivables of Cierre 1 become invoices.

## Contributing

Bugs, ideas, fixes and translations are welcome: start with [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities in private, as [SECURITY.md](SECURITY.md) explains.

## License

[MIT](LICENSE) © eyverode

## Acknowledgements

- Font: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), under the SIL Open Font License.
- Window: [egui](https://github.com/emilk/egui).
- Film music: “Cipher” by [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), shortened and mixed with voice and sound effects. Narration made with ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
