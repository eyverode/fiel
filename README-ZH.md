<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>账对上了，一眼就知道。</strong></p>
  <p>一款免费的 Windows 应用，为小店管理收银、库存和发票。无需联网。</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="最新版本"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">网站</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">下载</a> ·
    <a href="#演示">观看影片</a> ·
    <a href="#功能">功能</a> ·
    <a href="#安装">安装</a> ·
    <a href="https://github.com/eyverode/fiel/issues">问题反馈</a>
  </p>

  <p><sub><a href="README.md">English</a> · 简体中文 · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel：账对上了，一眼就知道。名字里的 i 是一根指针：钱不够时倾斜，收银箱平账时竖直" width="100%">
</p>

## 为什么选择 Fiel

在西班牙语里，fiel 是天平的指针：两边一样重，它就竖直。小店打烊对账，往往是一台计算器、一张纸和一点疑心。Fiel 用一根指针来完成：你清点钞票，它按短缺或多出的金额倾斜，只有平账时才变绿。库存和发票在同一个窗口里，因为动的是同一笔钱。

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| 清点收银箱 | **已包含** | [需要 Cash Management 附加服务](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | 班次结算，需在设置中开启 |
| 价格 | **免费** | 附加服务另行收费 | [在墨西哥每月 199 墨西哥比索起](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| 你的记录 | **在你的电脑上** | 在他们的云端 | 在他们的云端 |
| 在柜台销售并开具收据 | 否 | **是** | **是** |

<sub>数据来自 Square 和 Alegra 的页面，2026 年 12 月。它们是销售系统，功能多得多；Fiel 只负责记账。</sub>

## 目录

- [为什么选择 Fiel](#为什么选择-fiel)
- [功能](#功能)
- [演示](#演示)
- [截图](#截图)
- [安装](#安装)
- [使用](#使用)
- [从源码构建](#从源码构建)
- [说明](#说明)
- [参与贡献](#参与贡献)
- [许可证](#许可证)
- [致谢](#致谢)
- [Star History](#star-history)

## 功能

**收银**
- 按纸币和硬币清点。指针随差额倾斜，只有平账时才变绿。
- 开店备用金，以及现金、银行卡、转账或其他方式的收支。收银箱只计算现金。
- 当天结账时记录多出或短缺。之后会锁定在历史中，也可以重新打开。

**库存与发票**
- 商品可设 SKU 或条码、成本、价格和最低库存，每次变动后都有结余。支持 USB 扫码枪。
- 发票分为待付、已付或逾期，支持部分付款、客户余额和附件。供应商及其到期日也一样。
- 从库存卖出的商品可以同时按售价记入今天的收银。这是一个勾选框：破损和样品不会算进去。

**你的数据**
- Fiel 从不联网，也没有账号。
- 全部保存在 `%APPDATA%\cierre`：`datos.json` 和 `adjuntos` 文件夹。
- 一个包含全部记录的 JSON 备份（附件留在各自的文件夹中），并可为 Excel 导入和导出 CSV。
- 哥伦比亚比索、墨西哥比索、美元或欧元，以整数保存，不会因四舍五入丢掉一分钱。

## 演示

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>时长 24 秒，英语配音。默认静音播放，请打开声音。[网站上](https://eyver.top/fiel/)有九种语言的字幕。</sub>

## 截图

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="按纸币和硬币清点。指针随差额倾斜，只有平账时才变绿。" width="100%"><br>按纸币和硬币清点。指针随差额倾斜，只有平账时才变绿。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="从库存卖出的商品可以同时按售价记入今天的收银。这是一个勾选框：破损和样品不会算进去。" width="100%"><br>从库存卖出的商品可以同时按售价记入今天的收银。这是一个勾选框：破损和样品不会算进去。</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="发票分为待付、已付或逾期，支持部分付款、客户余额和附件。供应商及其到期日也一样。" width="100%"><br>发票分为待付、已付或逾期，支持部分付款、客户余额和附件。供应商及其到期日也一样。</td>
  </tr>
</table>

## 安装

1. 从最新版本下载 [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) 并解压。
2. 打开 `fiel.exe`，无需安装。
3. 记下收银箱里有多少钱。

程序没有签名，Windows 可能会提示发布者未知。可用同一版本中的 `SHA256SUMS.txt` 校验下载的文件。

## 使用

| 想要… | 这样做 |
| --- | --- |
| 开始一天 | **Register** → **Opening float** |
| 记录一笔销售或支出 | **Register** → **In** 或 **Out** → **Record** |
| 当天结账 | **Count & close** → 清点钞票 |
| 在库存或发票中搜索 | `Ctrl+F` |
| 添加商品或发票 | `Ctrl+N` |
| 导入 Acopio 或 Facturalo 的数据 | **Settings** → **Import backup** |

应有现金等于备用金加现金收入减现金支出。差额等于你清点的金额减去它：正数为多出，负数为短缺。

## 从源码构建

需要在 Windows 或 Linux 上安装稳定版 Rust。在 Windows 上，`start.bat` 会构建并打开程序。

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## 说明

- 它不是销售系统，也不是会计软件，不开具发票，只跟踪你已有的发票。
- 不打印结账单，也不区分班次和人员。
- 没有盲点功能：清点的人能看到应有多少钱。
- 更改货币只改变金额的写法，不做换算。
- 应用界面有英语和西班牙语。没有手机版。
- 它以前叫 Cierre。打开新版本，数据就在那里；Cierre 1 的应收款会变成发票。

## 参与贡献

欢迎反馈问题、提出想法、提交修复和翻译：请先看 [CONTRIBUTING.md](CONTRIBUTING.md)。安全漏洞请按 [SECURITY.md](SECURITY.md) 的说明私下报告。

## 许可证

[MIT](LICENSE) © eyverode

## 致谢

- 字体：[Wix Madefor](https://github.com/wix-incubator/wixmadefor)，采用 SIL Open Font License。
- 窗口：[egui](https://github.com/emilk/egui)。
- 影片音乐：[Kevin MacLeod](https://incompetech.com/music/royalty-free/) 的 “Cipher”，[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，经过剪短并与旁白和音效混合。旁白由 ElevenLabs 制作。

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
