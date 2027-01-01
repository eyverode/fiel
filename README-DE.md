<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>Wenn es stimmt, sieht man es.</strong></p>
  <p>Eine kostenlose Windows-App, die Kasse, Lager und Rechnungen eines kleinen Ladens führt. Sie funktioniert ohne Internet.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Neueste Version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Website</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Herunterladen</a> ·
    <a href="#demo">Film ansehen</a> ·
    <a href="#funktionen">Funktionen</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · Deutsch · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: Wenn es stimmt, sieht man es. Das i im Namen ist ein Zeiger, der sich neigt, solange Geld fehlt, und gerade steht, wenn die Kasse stimmt" width="100%">
</p>

## Warum Fiel

Auf Spanisch ist der Fiel das Zünglein an der Waage: Wiegen beide Seiten gleich viel, steht es gerade. Der Kassenschluss in einem kleinen Laden heißt meist Taschenrechner, Zettel und ein Zweifel. Fiel macht es mit einem Zeiger: Du zählst die Scheine, er neigt sich um das, was fehlt oder zu viel ist, und wird nur grün, wenn es stimmt. Lager und Rechnungen sind im selben Fenster, denn sie bewegen dasselbe Geld.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Kasse zählen | **Enthalten** | [Mit dem Zusatz Cash Management](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Schichtabschluss, in den Einstellungen aktivierbar |
| Preis | **Kostenlos** | Der Zusatz kostet extra | [Ab 199 MXN im Monat in Mexiko](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Deine Daten | **Auf deinem Computer** | In deren Cloud | In deren Cloud |
| Verkauft an der Theke und stellt Belege aus | Nein | **Ja** | **Ja** |

<sub>Angaben von den Seiten von Square und Alegra, Dezember 2026. Beide sind Kassensysteme und können viel mehr; Fiel führt nur die Bücher.</sub>

## Inhalt

- [Warum Fiel](#warum-fiel)
- [Funktionen](#funktionen)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Bedienung](#bedienung)
- [Aus dem Quellcode bauen](#aus-dem-quellcode-bauen)
- [Hinweise](#hinweise)
- [Mitmachen](#mitmachen)
- [Lizenz](#lizenz)
- [Danksagung](#danksagung)
- [Star History](#star-history)

## Funktionen

**Kasse**
- Nach Scheinen und Münzen zählen. Der Zeiger neigt sich mit der Differenz und wird nur grün, wenn es stimmt.
- Wechselgeld zu Beginn und Bewegungen in bar, per Karte, Überweisung oder anders. Für die Schublade zählt nur Bargeld.
- Den Tag mit Überschuss oder Fehlbetrag abschließen. Er bleibt gesperrt im Verlauf, und du kannst ihn wieder öffnen.

**Lager und Rechnungen**
- Produkte mit SKU oder Barcode, Kosten, Preis und Mindestbestand, samt Saldo nach jeder Bewegung. Funktioniert mit USB-Scannern.
- Offene, bezahlte und überfällige Rechnungen, Teilzahlungen, Saldo je Kunde und Anhänge. Auch Lieferanten mit ihren Fälligkeiten.
- Ein Verkauf aus dem Lager kann zugleich in die heutige Kasse gehen, zum Preis des Produkts. Es ist ein Häkchen: Bruch und Muster bleiben draußen.

**Deine Daten bleiben bei dir**
- Fiel verbindet sich nie mit dem Internet, und es gibt kein Konto.
- Alles liegt in `%APPDATA%\cierre`: `datos.json` und der Ordner `adjuntos`.
- Eine JSON-Sicherung mit allen Einträgen (Anhänge bleiben in ihrem Ordner) sowie CSV-Import und -Export für Excel.
- Kolumbianische Pesos, mexikanische Pesos, Dollar oder Euro, als ganze Zahlen gespeichert, damit beim Runden kein Cent verloren geht.

## Demo

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 Sekunden, auf Englisch. Startet stumm: Ton einschalten. Mit Untertiteln in neun Sprachen auf [der Website](https://eyver.top/fiel/).</sub>

## Screenshots

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Nach Scheinen und Münzen zählen. Der Zeiger neigt sich mit der Differenz und wird nur grün, wenn es stimmt." width="100%"><br>Nach Scheinen und Münzen zählen. Der Zeiger neigt sich mit der Differenz und wird nur grün, wenn es stimmt.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="Ein Verkauf aus dem Lager kann zugleich in die heutige Kasse gehen, zum Preis des Produkts. Es ist ein Häkchen: Bruch und Muster bleiben draußen." width="100%"><br>Ein Verkauf aus dem Lager kann zugleich in die heutige Kasse gehen, zum Preis des Produkts. Es ist ein Häkchen: Bruch und Muster bleiben draußen.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Offene, bezahlte und überfällige Rechnungen, Teilzahlungen, Saldo je Kunde und Anhänge. Auch Lieferanten mit ihren Fälligkeiten." width="100%"><br>Offene, bezahlte und überfällige Rechnungen, Teilzahlungen, Saldo je Kunde und Anhänge. Auch Lieferanten mit ihren Fälligkeiten.</td>
  </tr>
</table>

## Installation

1. Lade [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) aus der neuesten Version herunter und entpacke die Datei.
2. Öffne `fiel.exe`. Es gibt nichts zu installieren.
3. Notiere, was in der Schublade ist.

Windows meldet womöglich einen unbekannten Herausgeber, weil das Programm nicht signiert ist. Mit `SHA256SUMS.txt` aus derselben Version prüfst du den Download.

## Bedienung

| Um… | Mach das |
| --- | --- |
| Den Tag beginnen | **Register** → **Opening float** |
| Einen Verkauf oder eine Ausgabe notieren | **Register** → **In** oder **Out** → **Record** |
| Den Tag abschließen | **Count & close** → Scheine zählen |
| In Lager oder Rechnungen suchen | `Ctrl+F` |
| Ein Produkt oder eine Rechnung hinzufügen | `Ctrl+N` |
| Daten aus Acopio oder Facturalo übernehmen | **Settings** → **Import backup** |

Das erwartete Bargeld ist das Wechselgeld plus Bareinnahmen minus Barausgaben. Die Differenz ist das Gezählte minus diese Summe: positiv ist ein Überschuss, negativ ein Fehlbetrag.

## Aus dem Quellcode bauen

Du brauchst stabiles Rust, unter Windows oder Linux. Unter Windows baut und öffnet `start.bat` das Programm.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Hinweise

- Fiel ist weder Kassensystem noch Buchhaltungssoftware und stellt keine Rechnungen aus. Es behält die im Blick, die du schon hast.
- Fiel druckt den Abschluss nicht und trennt weder Schichten noch Personen.
- Es gibt keine Blindzählung: Wer zählt, sieht, wie viel da sein sollte.
- Ein Währungswechsel ändert nur die Schreibweise der Beträge. Umgerechnet wird nichts.
- Die App spricht Englisch und Spanisch. Eine Version fürs Handy gibt es nicht.
- Früher hieß sie Cierre. Öffne die neue Version, und deine Daten sind da; die Forderungen aus Cierre 1 werden zu Rechnungen.

## Mitmachen

Fehlerberichte, Ideen, Korrekturen und Übersetzungen sind willkommen: Fang mit [CONTRIBUTING.md](CONTRIBUTING.md) an. Schwachstellen bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

[MIT](LICENSE) © eyverode

## Danksagung

- Schrift: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), unter der SIL Open Font License.
- Fenster: [egui](https://github.com/emilk/egui).
- Filmmusik: „Cipher“ von [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), gekürzt und mit Stimme und Effekten gemischt. Sprecherstimme mit ElevenLabs erzeugt.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
