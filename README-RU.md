<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>Когда сходится, это видно.</strong></p>
  <p>Бесплатная программа для Windows, которая ведёт кассу, склад и счета небольшого магазина. Работает без интернета.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Последняя версия"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Сайт</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Скачать</a> ·
    <a href="#демо">Смотреть фильм</a> ·
    <a href="#возможности">Возможности</a> ·
    <a href="#установка">Установка</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · Русский</sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: когда сходится, это видно. Буква i в названии — стрелка: она наклоняется, пока не хватает денег, и выпрямляется, когда касса сходится" width="100%">
</p>

## Почему Fiel

По-испански fiel — это стрелка весов: когда обе чаши весят одинаково, она стоит прямо. Закрыть небольшой магазин обычно значит калькулятор, листок бумаги и сомнения. Fiel делает это стрелкой: вы пересчитываете купюры, она наклоняется на столько, сколько не хватает или лишнее, и зеленеет, только когда всё сходится. Склад и счета в том же окне, потому что двигают те же деньги.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Пересчёт кассы | **Включён** | [С дополнением Cash Management](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Закрытие смены, включается в настройках |
| Цена | **Бесплатно** | Дополнение оплачивается отдельно | [От 199 MXN в месяц в Мексике](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Ваши записи | **На вашем компьютере** | В их облаке | В их облаке |
| Продаёт за прилавком и выдаёт чеки | Нет | **Да** | **Да** |

<sub>По данным страниц Square и Alegra, декабрь 2026 года. Это кассовые системы, и умеют они гораздо больше; Fiel только ведёт учёт.</sub>

## Содержание

- [Почему Fiel](#почему-fiel)
- [Возможности](#возможности)
- [Демо](#демо)
- [Скриншоты](#скриншоты)
- [Установка](#установка)
- [Использование](#использование)
- [Сборка из исходного кода](#сборка-из-исходного-кода)
- [Примечания](#примечания)
- [Участие](#участие)
- [Лицензия](#лицензия)
- [Благодарности](#благодарности)
- [Star History](#star-history)

## Возможности

**Касса**
- Считайте по купюрам и монетам. Стрелка наклоняется на величину разницы и зеленеет, только когда всё сходится.
- Размен на начало дня и операции наличными, картой, переводом или иначе. Для ящика считаются только наличные.
- Закройте день с излишком или недостачей. Он остаётся в истории под замком, и его можно открыть снова.

**Склад и счета**
- Товары с артикулом или штрихкодом, себестоимостью, ценой и минимальным остатком, с балансом после каждого движения. Работает с USB-сканерами.
- Счета ожидающие, оплаченные и просроченные, частичные оплаты, баланс по клиентам и вложения. И поставщики со сроками оплаты.
- Продажа со склада может сразу попасть и в сегодняшнюю кассу, по цене товара. Это флажок: бой и образцы остаются в стороне.

**Ваши данные**
- Fiel никогда не подключается к интернету, учётной записи нет.
- Всё лежит в `%APPDATA%\cierre`: `datos.json` и папка `adjuntos`.
- Одна резервная копия JSON со всеми записями (вложения остаются в своей папке), а также импорт и экспорт CSV для Excel.
- Колумбийские и мексиканские песо, доллары или евро хранятся целыми числами, чтобы при округлении не терялось ни цента.

## Демо

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 секунды, на английском. Видео начинается без звука: включите его. С субтитрами на девяти языках — на [сайте](https://eyver.top/fiel/).</sub>

## Скриншоты

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Считайте по купюрам и монетам. Стрелка наклоняется на величину разницы и зеленеет, только когда всё сходится." width="100%"><br>Считайте по купюрам и монетам. Стрелка наклоняется на величину разницы и зеленеет, только когда всё сходится.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="Продажа со склада может сразу попасть и в сегодняшнюю кассу, по цене товара. Это флажок: бой и образцы остаются в стороне." width="100%"><br>Продажа со склада может сразу попасть и в сегодняшнюю кассу, по цене товара. Это флажок: бой и образцы остаются в стороне.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Счета ожидающие, оплаченные и просроченные, частичные оплаты, баланс по клиентам и вложения. И поставщики со сроками оплаты." width="100%"><br>Счета ожидающие, оплаченные и просроченные, частичные оплаты, баланс по клиентам и вложения. И поставщики со сроками оплаты.</td>
  </tr>
</table>

## Установка

1. Скачайте [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) из последней версии и распакуйте.
2. Откройте `fiel.exe`. Устанавливать ничего не нужно.
3. Запишите, сколько денег в ящике.

Windows может предупредить о неизвестном издателе: программа не подписана. Проверить загрузку поможет `SHA256SUMS.txt` из той же версии.

## Использование

| Чтобы… | Сделайте так |
| --- | --- |
| Начать день | **Register** → **Opening float** |
| Записать продажу или расход | **Register** → **In** или **Out** → **Record** |
| Закрыть день | **Count & close** → пересчитайте купюры |
| Искать на складе или в счетах | `Ctrl+F` |
| Добавить товар или счёт | `Ctrl+N` |
| Перенести данные из Acopio или Facturalo | **Settings** → **Import backup** |

Ожидаемая сумма — это размен плюс приход минус расход наличными. Разница — то, что вы насчитали, минус эта сумма: положительная — излишек, отрицательная — недостача.

## Сборка из исходного кода

Нужен стабильный Rust, в Windows или Linux. В Windows `start.bat` соберёт программу и откроет.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Примечания

- Это не кассовая система и не бухгалтерская программа, счетов она не выставляет. Она следит за теми, что у вас уже есть.
- Не печатает закрытие и не разделяет смены и сотрудников.
- Слепого пересчёта нет: тот, кто считает, видит, сколько должно быть.
- Смена валюты меняет запись сумм. Пересчёта по курсу нет.
- Программа говорит по-английски и по-испански. Версии для телефона нет.
- Раньше она называлась Cierre. Откройте новую версию, и данные уже там; дебиторская задолженность из Cierre 1 станет счетами.

## Участие

Сообщения об ошибках, идеи, исправления и переводы приветствуются: начните с [CONTRIBUTING.md](CONTRIBUTING.md). Об уязвимостях пишите конфиденциально, как описано в [SECURITY.md](SECURITY.md).

## Лицензия

[MIT](LICENSE) © eyverode

## Благодарности

- Шрифт: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), лицензия SIL Open Font License.
- Окно: [egui](https://github.com/emilk/egui).
- Музыка фильма: “Cipher”, [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), сокращена и сведена с голосом и эффектами. Закадровый голос создан в ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
