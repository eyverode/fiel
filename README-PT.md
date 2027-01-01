<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>Quando fecha, dá para ver.</strong></p>
  <p>Um aplicativo gratuito para Windows que cuida do caixa, do estoque e das faturas de um pequeno negócio. Funciona sem internet.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Última versão"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Site</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Baixar</a> ·
    <a href="#demonstração">Ver o filme</a> ·
    <a href="#recursos">Recursos</a> ·
    <a href="#instalação">Instalação</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Issues</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · Português · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: quando fecha, dá para ver. O i do nome é uma agulha que se inclina enquanto falta dinheiro e fica reta quando o caixa fecha" width="100%">
</p>

## Por que Fiel

O fiel é a agulha da balança: quando os dois lados pesam o mesmo, ela fica reta. Fechar um pequeno negócio costuma ser uma calculadora, um papel e uma dúvida. O Fiel faz isso com uma agulha: você conta as notas, ela se inclina conforme o que falta ou sobra e só fica verde quando fecha. O estoque e as faturas estão na mesma janela, porque movem o mesmo dinheiro.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Contar a gaveta | **Incluído** | [Com o complemento Cash Management](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Fechamento de turno, ativado nas configurações |
| Preço | **Grátis** | O complemento é pago à parte | [A partir de 199 MXN por mês no México](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Seus registros | **No seu computador** | Na nuvem deles | Na nuvem deles |
| Vende no balcão e emite recibos | Não | **Sim** | **Sim** |

<sub>Dados das páginas da Square e da Alegra, dezembro de 2026. São pontos de venda e fazem muito mais; o Fiel só cuida das contas.</sub>

## Índice

- [Por que Fiel](#por-que-fiel)
- [Recursos](#recursos)
- [Demonstração](#demonstração)
- [Capturas de tela](#capturas-de-tela)
- [Instalação](#instalação)
- [Uso](#uso)
- [Compilar a partir do código](#compilar-a-partir-do-código)
- [Observações](#observações)
- [Contribuir](#contribuir)
- [Licença](#licença)
- [Agradecimentos](#agradecimentos)
- [Star History](#star-history)

## Recursos

**Caixa**
- Conte por notas e moedas. A agulha se inclina com a diferença e só fica verde quando fecha.
- Fundo de abertura e movimentos em dinheiro, cartão, transferência ou outro. Para a gaveta, só conta o dinheiro.
- Feche o dia com a sobra ou a falta. Ele fica bloqueado no histórico e você pode reabri-lo.

**Estoque e faturas**
- Produtos com SKU ou código de barras, custo, preço e estoque mínimo, com o saldo após cada movimento. Funciona com leitores USB.
- Faturas pendentes, pagas ou vencidas, pagamentos parciais, saldo por cliente e anexos. Fornecedores também, com seus vencimentos.
- Uma venda do estoque também pode entrar no caixa de hoje, pelo preço do produto. É uma caixa de seleção: quebras e amostras ficam de fora.

**Seus dados**
- O Fiel nunca se conecta à internet e não há conta.
- Tudo está em `%APPDATA%\cierre`: `datos.json` e a pasta `adjuntos`.
- Um backup JSON com todos os seus registros (os anexos ficam na pasta deles), e importação e exportação CSV para o Excel.
- Pesos colombianos, pesos mexicanos, dólares ou euros, guardados como números inteiros para não perder um centavo no arredondamento.

## Demonstração

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 segundos, em inglês. Começa sem som: ative-o. Com legendas em nove idiomas, no [site](https://eyver.top/fiel/).</sub>

## Capturas de tela

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Conte por notas e moedas. A agulha se inclina com a diferença e só fica verde quando fecha." width="100%"><br>Conte por notas e moedas. A agulha se inclina com a diferença e só fica verde quando fecha.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="Uma venda do estoque também pode entrar no caixa de hoje, pelo preço do produto. É uma caixa de seleção: quebras e amostras ficam de fora." width="100%"><br>Uma venda do estoque também pode entrar no caixa de hoje, pelo preço do produto. É uma caixa de seleção: quebras e amostras ficam de fora.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Faturas pendentes, pagas ou vencidas, pagamentos parciais, saldo por cliente e anexos. Fornecedores também, com seus vencimentos." width="100%"><br>Faturas pendentes, pagas ou vencidas, pagamentos parciais, saldo por cliente e anexos. Fornecedores também, com seus vencimentos.</td>
  </tr>
</table>

## Instalação

1. Baixe [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) da última versão e descompacte.
2. Abra `fiel.exe`. Não há nada para instalar.
3. Anote o que há na gaveta.

O Windows pode avisar que o editor é desconhecido, porque o programa não é assinado. Com `SHA256SUMS.txt`, na mesma versão, você confere o download.

## Uso

| Para… | Faça isto |
| --- | --- |
| Começar o dia | **Register** → **Opening float** |
| Anotar uma venda ou uma despesa | **Register** → **In** ou **Out** → **Record** |
| Fechar o dia | **Count & close** → conte as notas |
| Buscar no estoque ou nas faturas | `Ctrl+F` |
| Adicionar um produto ou uma fatura | `Ctrl+N` |
| Trazer dados do Acopio ou do Facturalo | **Settings** → **Import backup** |

O dinheiro esperado é o fundo de abertura mais as entradas menos as saídas em dinheiro. A diferença é o que você contou menos isso: positiva, sobra; negativa, falta.

## Compilar a partir do código

Você precisa do Rust estável, no Windows ou no Linux. No Windows, `start.bat` compila e abre.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Observações

- Não é ponto de venda nem programa de contabilidade, e não emite faturas. Ele acompanha as que você já tem.
- Não imprime o fechamento e não separa turnos nem pessoas.
- Não há contagem às cegas: quem conta vê quanto deveria haver.
- Mudar a moeda muda como os valores são escritos. Ele não os converte.
- O aplicativo está em inglês e espanhol. Não há versão para celular.
- Antes se chamava Cierre. Abra a versão nova e seus dados estão lá; as contas a receber do Cierre 1 viram faturas.

## Contribuir

Falhas, ideias, correções e traduções são bem-vindas: comece por [CONTRIBUTING.md](CONTRIBUTING.md). Vulnerabilidades, em particular, como explica [SECURITY.md](SECURITY.md).

## Licença

[MIT](LICENSE) © eyverode

## Agradecimentos

- Fonte: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), sob a SIL Open Font License.
- Janela: [egui](https://github.com/emilk/egui).
- Música do filme: “Cipher”, de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), encurtada e mixada com voz e efeitos. Narração feita com ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
