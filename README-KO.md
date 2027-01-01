<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>맞으면, 눈에 보입니다.</strong></p>
  <p>작은 가게의 금전함, 재고, 청구서를 관리하는 무료 Windows 앱입니다. 인터넷 없이 작동합니다.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="최신 버전"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">웹사이트</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">다운로드</a> ·
    <a href="#데모">영상 보기</a> ·
    <a href="#기능">기능</a> ·
    <a href="#설치">설치</a> ·
    <a href="https://github.com/eyverode/fiel/issues">이슈</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · 한국어 · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: 맞으면, 눈에 보입니다. 이름의 i는 바늘이라서 돈이 모자라면 기울고 금전함이 맞으면 똑바로 선다" width="100%">
</p>

## 왜 Fiel인가

fiel은 스페인어로 저울의 바늘입니다. 양쪽 무게가 같으면 똑바로 섭니다. 작은 가게의 마감은 대개 계산기와 종이 한 장, 그리고 찜찜함입니다. Fiel은 바늘로 마감합니다. 지폐를 세면 모자라거나 남는 만큼 기울고, 딱 맞을 때만 초록색이 됩니다. 재고와 청구서도 같은 창에 있습니다. 같은 돈이 움직이기 때문입니다.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| 금전함 세기 | **기본 포함** | [Cash Management 부가 서비스 필요](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | 교대 마감, 설정에서 켜야 함 |
| 가격 | **무료** | 부가 서비스는 별도 요금 | [멕시코 기준 월 199 MXN부터](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| 기록 보관 | **내 컴퓨터** | 해당 업체의 클라우드 | 해당 업체의 클라우드 |
| 매장에서 판매하고 영수증 발행 | 아니요 | **예** | **예** |

<sub>Square와 Alegra 페이지 기준, 2026년 12월. 둘 다 POS라서 훨씬 많은 일을 합니다. Fiel은 장부만 관리합니다.</sub>

## 목차

- [왜 Fiel인가](#왜-fiel인가)
- [기능](#기능)
- [데모](#데모)
- [스크린샷](#스크린샷)
- [설치](#설치)
- [사용법](#사용법)
- [소스에서 빌드](#소스에서-빌드)
- [참고](#참고)
- [기여](#기여)
- [라이선스](#라이선스)
- [감사의 말](#감사의-말)
- [Star History](#star-history)

## 기능

**금전함**
- 지폐와 동전별로 셉니다. 바늘은 차액만큼 기울고, 맞을 때만 초록색이 됩니다.
- 시작 잔돈과 현금, 카드, 이체, 기타 입출금. 금전함 계산에는 현금만 들어갑니다.
- 남거나 모자란 금액과 함께 하루를 마감합니다. 기록에 잠긴 채 남고, 다시 열 수도 있습니다.

**재고와 청구서**
- SKU나 바코드, 원가, 가격, 최소 재고가 있는 상품과 움직임마다의 잔량. USB 바코드 스캐너도 됩니다.
- 미결제, 결제 완료, 연체 청구서와 부분 결제, 고객별 잔액, 첨부 파일. 공급업체와 지급 기한도 관리합니다.
- 재고에서 판 상품은 그 가격으로 오늘 금전함에도 넣을 수 있습니다. 체크 상자라서 파손품과 샘플은 뺄 수 있습니다.

**내 데이터**
- Fiel은 인터넷에 연결하지 않으며 계정도 없습니다.
- 모두 `%APPDATA%\cierre`에 있습니다. `datos.json`과 `adjuntos` 폴더입니다.
- 모든 기록을 담은 JSON 백업 하나(첨부 파일은 해당 폴더에 남음)와 Excel용 CSV 가져오기 및 내보내기.
- 콜롬비아 페소, 멕시코 페소, 달러, 유로를 정수로 저장하므로 반올림으로 1센트도 사라지지 않습니다.

## 데모

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24초, 영어 음성. 처음에는 음소거 상태이니 소리를 켜세요. 9개 언어 자막은 [웹사이트](https://eyver.top/fiel/)에서 볼 수 있습니다.</sub>

## 스크린샷

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="지폐와 동전별로 셉니다. 바늘은 차액만큼 기울고, 맞을 때만 초록색이 됩니다." width="100%"><br>지폐와 동전별로 셉니다. 바늘은 차액만큼 기울고, 맞을 때만 초록색이 됩니다.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="재고에서 판 상품은 그 가격으로 오늘 금전함에도 넣을 수 있습니다. 체크 상자라서 파손품과 샘플은 뺄 수 있습니다." width="100%"><br>재고에서 판 상품은 그 가격으로 오늘 금전함에도 넣을 수 있습니다. 체크 상자라서 파손품과 샘플은 뺄 수 있습니다.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="미결제, 결제 완료, 연체 청구서와 부분 결제, 고객별 잔액, 첨부 파일. 공급업체와 지급 기한도 관리합니다." width="100%"><br>미결제, 결제 완료, 연체 청구서와 부분 결제, 고객별 잔액, 첨부 파일. 공급업체와 지급 기한도 관리합니다.</td>
  </tr>
</table>

## 설치

1. 최신 버전에서 [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) 파일을 내려받아 압축을 풉니다.
2. `fiel.exe`를 엽니다. 설치할 것은 없습니다.
3. 금전함에 있는 금액을 적습니다.

서명되지 않은 프로그램이라 Windows가 알 수 없는 게시자라고 경고할 수 있습니다. 같은 릴리스의 `SHA256SUMS.txt`로 내려받은 파일을 확인할 수 있습니다.

## 사용법

| 하고 싶은 일 | 이렇게 하세요 |
| --- | --- |
| 하루 시작하기 | **Register** → **Opening float** |
| 판매나 지출 기록하기 | **Register** → **In** 또는 **Out** → **Record** |
| 하루 마감하기 | **Count & close** → 지폐 세기 |
| 재고나 청구서에서 검색 | `Ctrl+F` |
| 상품이나 청구서 추가 | `Ctrl+N` |
| Acopio나 Facturalo 데이터 가져오기 | **Settings** → **Import backup** |

있어야 할 현금은 시작 잔돈에 현금 입금을 더하고 출금을 뺀 금액입니다. 차액은 센 금액에서 그것을 뺀 값입니다. 양수면 남고, 음수면 모자랍니다.

## 소스에서 빌드

Windows 또는 Linux에서 안정 버전 Rust가 필요합니다. Windows에서는 `start.bat`가 빌드하고 실행합니다.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## 참고

- POS도 회계 프로그램도 아니며 청구서를 발행하지 않습니다. 이미 있는 청구서를 관리합니다.
- 마감을 인쇄하지 않으며 교대나 사람을 구분하지 않습니다.
- 금액을 가린 채 세는 기능은 없습니다. 세는 사람은 얼마가 있어야 하는지 볼 수 있습니다.
- 통화를 바꾸면 금액 표기만 바뀝니다. 환산하지 않습니다.
- 앱은 영어와 스페인어를 지원합니다. 휴대폰용 버전은 없습니다.
- 예전 이름은 Cierre입니다. 새 버전을 열면 데이터가 그대로 있고, Cierre 1의 받을 돈은 청구서가 됩니다.

## 기여

버그 제보, 아이디어, 수정, 번역을 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)부터 읽어 주세요. 취약점은 [SECURITY.md](SECURITY.md)의 안내대로 비공개로 알려 주세요.

## 라이선스

[MIT](LICENSE) © eyverode

## 감사의 말

- 글꼴: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), SIL Open Font License.
- 창: [egui](https://github.com/emilk/egui).
- 영상 음악: [Kevin MacLeod](https://incompetech.com/music/royalty-free/)의 “Cipher”, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). 길이를 줄이고 음성 및 효과음과 섞었습니다. 내레이션은 ElevenLabs로 만들었습니다.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
