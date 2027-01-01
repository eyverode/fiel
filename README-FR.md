<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>Quand le compte est bon, ça se voit.</strong></p>
  <p>Une application Windows gratuite qui tient la caisse, le stock et les factures d’un petit commerce. Elle fonctionne sans Internet.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Dernière version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Site web</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Télécharger</a> ·
    <a href="#démo">Voir le film</a> ·
    <a href="#fonctionnalités">Fonctionnalités</a> ·
    <a href="#installation">Installation</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Tickets</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · français · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel : quand le compte est bon, ça se voit. Le i du nom est une aiguille qui penche tant qu’il manque de l’argent et se redresse quand la caisse est juste" width="100%">
</p>

## Pourquoi Fiel

En espagnol, le fiel est l’aiguille de la balance : quand les deux côtés pèsent autant, elle reste droite. Fermer un petit commerce, c’est souvent une calculatrice, un bout de papier et un doute. Fiel le fait avec une aiguille : vous comptez les billets, elle penche selon ce qui manque ou dépasse, et ne passe au vert que lorsque le compte est bon. Le stock et les factures sont dans la même fenêtre, car ils font bouger le même argent.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Compter la caisse | **Inclus** | [Avec le module Cash Management](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Clôture de poste, à activer dans les réglages |
| Prix | **Gratuit** | Le module se paie à part | [À partir de 199 MXN par mois au Mexique](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Vos données | **Sur votre ordinateur** | Dans leur cloud | Dans leur cloud |
| Vend au comptoir et émet des reçus | Non | **Oui** | **Oui** |

<sub>D’après les pages de Square et d’Alegra, décembre 2026. Ce sont des logiciels de caisse, qui font bien plus ; Fiel ne fait que tenir les comptes.</sub>

## Sommaire

- [Pourquoi Fiel](#pourquoi-fiel)
- [Fonctionnalités](#fonctionnalités)
- [Démo](#démo)
- [Captures d’écran](#captures-décran)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Remarques](#remarques)
- [Contribuer](#contribuer)
- [Licence](#licence)
- [Remerciements](#remerciements)
- [Star History](#star-history)

## Fonctionnalités

**Caisse**
- Comptez par billets et pièces. L’aiguille penche selon l’écart et ne passe au vert que lorsque le compte est bon.
- Fond de caisse et mouvements en espèces, carte, virement ou autre. Seules les espèces comptent pour le tiroir.
- Fermez la journée avec son excédent ou son manque. Elle reste verrouillée dans l’historique et vous pouvez la rouvrir.

**Stock et factures**
- Produits avec SKU ou code-barres, coût, prix et stock minimum, avec le solde après chaque mouvement. Compatible avec les lecteurs USB.
- Factures en attente, payées ou échues, paiements partiels, solde par client et pièces jointes. Les fournisseurs aussi, avec leurs échéances.
- Une vente depuis le stock peut aussi entrer dans la caisse du jour, au prix du produit. C’est une case à cocher : la casse et les échantillons restent en dehors.

**Vos données à vous**
- Fiel ne se connecte jamais à Internet et n’a pas de compte.
- Tout est dans `%APPDATA%\cierre` : `datos.json` et le dossier `adjuntos`.
- Une sauvegarde JSON avec tous vos registres (les pièces jointes restent dans leur dossier), et l’import et l’export CSV pour Excel.
- Pesos colombiens, pesos mexicains, dollars ou euros, gardés en nombres entiers pour ne perdre aucun centime à l’arrondi.

## Démo

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 secondes, en anglais. La vidéo démarre sans le son : activez-le. Avec des sous-titres en neuf langues sur [le site](https://eyver.top/fiel/).</sub>

## Captures d’écran

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Comptez par billets et pièces. L’aiguille penche selon l’écart et ne passe au vert que lorsque le compte est bon." width="100%"><br>Comptez par billets et pièces. L’aiguille penche selon l’écart et ne passe au vert que lorsque le compte est bon.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="Une vente depuis le stock peut aussi entrer dans la caisse du jour, au prix du produit. C’est une case à cocher : la casse et les échantillons restent en dehors." width="100%"><br>Une vente depuis le stock peut aussi entrer dans la caisse du jour, au prix du produit. C’est une case à cocher : la casse et les échantillons restent en dehors.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Factures en attente, payées ou échues, paiements partiels, solde par client et pièces jointes. Les fournisseurs aussi, avec leurs échéances." width="100%"><br>Factures en attente, payées ou échues, paiements partiels, solde par client et pièces jointes. Les fournisseurs aussi, avec leurs échéances.</td>
  </tr>
</table>

## Installation

1. Téléchargez [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) depuis la dernière version et décompressez-le.
2. Ouvrez `fiel.exe`. Il n’y a rien à installer.
3. Notez ce qu’il y a dans la caisse.

Windows peut signaler un éditeur inconnu, car le programme n’est pas signé. `SHA256SUMS.txt`, dans la même version, permet de vérifier le téléchargement.

## Utilisation

| Pour… | Faites ceci |
| --- | --- |
| Commencer la journée | **Register** → **Opening float** |
| Noter une vente ou une dépense | **Register** → **In** ou **Out** → **Record** |
| Fermer la journée | **Count & close** → comptez les billets |
| Chercher dans le stock ou les factures | `Ctrl+F` |
| Ajouter un produit ou une facture | `Ctrl+N` |
| Reprendre les données d’Acopio ou de Facturalo | **Settings** → **Import backup** |

Les espèces attendues sont le fond de caisse plus les entrées moins les sorties en espèces. L’écart est ce que vous avez compté moins cette somme : positif, il y a un excédent ; négatif, il manque de l’argent.

## Compiler depuis les sources

Il faut Rust stable, sous Windows ou Linux. Sous Windows, `start.bat` compile l’application et l’ouvre.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Remarques

- Ce n’est ni un logiciel de caisse ni un logiciel de comptabilité, et Fiel n’émet pas de factures. Il suit celles que vous avez déjà.
- Fiel n’imprime pas la clôture et ne sépare ni les postes ni les personnes.
- Pas de comptage à l’aveugle : la personne qui compte voit combien il devrait y avoir.
- Changer de monnaie change la façon d’écrire les montants. Fiel ne les convertit pas.
- L’application est en anglais et en espagnol. Il n’y a pas de version pour téléphone.
- Elle s’appelait Cierre. Ouvrez la nouvelle version et vos données sont là ; les créances de Cierre 1 deviennent des factures.

## Contribuer

Bugs, idées, corrections et traductions sont les bienvenus : commencez par [CONTRIBUTING.md](CONTRIBUTING.md). Signalez les vulnérabilités en privé, comme l’explique [SECURITY.md](SECURITY.md).

## Licence

[MIT](LICENSE) © eyverode

## Remerciements

- Police : [Wix Madefor](https://github.com/wix-incubator/wixmadefor), sous licence SIL Open Font License.
- Fenêtre : [egui](https://github.com/emilk/egui).
- Musique du film : « Cipher » de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), raccourcie et mixée avec voix et effets. Narration réalisée avec ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
