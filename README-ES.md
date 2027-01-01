<div align="center">
  <img src="assets/icon.png" alt="Fiel" width="96">
  <h1>Fiel</h1>
  <p><strong>Cuando cuadra, se nota.</strong></p>
  <p>Una app gratis para Windows que lleva la caja, el inventario y las facturas de un negocio pequeño. Funciona sin internet.</p>

  <p>
    <a href="https://github.com/eyverode/fiel/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/fiel?style=flat-square&color=0b7a48" alt="Última versión"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10, 11">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/fiel?style=flat-square&color=333" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/fiel/">Web</a> ·
    <a href="https://github.com/eyverode/fiel/releases/latest/download/fiel.zip">Descargar</a> ·
    <a href="#demo">Ver la película</a> ·
    <a href="#funciones">Funciones</a> ·
    <a href="#instalación">Instalación</a> ·
    <a href="https://github.com/eyverode/fiel/issues">Incidencias</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · Español · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Fiel: cuando cuadra, se nota. La i del nombre es una aguja que se ladea mientras falta dinero y se endereza cuando la caja cuadra" width="100%">
</p>

## Por qué Fiel

El fiel es la aguja de la balanza: cuando los dos lados pesan lo mismo, se queda derecho. Cerrar un negocio pequeño suele ser una calculadora, un papel y una duda. Fiel lo hace con una aguja: cuentas los billetes, se ladea según lo que falte o sobre y solo se pone verde cuando cuadra. El inventario y las facturas están en la misma ventana, porque mueven el mismo dinero.

| | Fiel | Square | Alegra POS |
| --- | --- | --- | --- |
| Contar el cajón | **Incluido** | [Con el complemento Cash Management](https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session) | Cierre de turno, se activa en los ajustes |
| Precio | **Gratis** | El complemento se paga aparte | [Desde 199 MXN al mes en México](https://blog.alegra.com/mexico/sistema-pos-mexico/) |
| Tus registros | **En tu equipo** | En su nube | En su nube |
| Vende en el mostrador y emite recibos | No | **Sí** | **Sí** |

<sub>Datos de las páginas de Square y Alegra, diciembre de 2026. Son puntos de venta y hacen mucho más; Fiel solo lleva las cuentas.</sub>

## Contenido

- [Por qué Fiel](#por-qué-fiel)
- [Funciones](#funciones)
- [Demo](#demo)
- [Capturas](#capturas)
- [Instalación](#instalación)
- [Uso](#uso)
- [Compilar desde el código](#compilar-desde-el-código)
- [Notas](#notas)
- [Contribuir](#contribuir)
- [Licencia](#licencia)
- [Agradecimientos](#agradecimientos)
- [Star History](#star-history)

## Funciones

**Caja**
- Cuenta por billetes y monedas. La aguja se ladea con la diferencia y solo se pone verde cuando cuadra.
- Base de apertura y movimientos en efectivo, tarjeta, transferencia u otro. Para el cajón solo cuenta el efectivo.
- Cierra el día con su sobrante o su faltante. Queda bloqueado en el historial y lo puedes reabrir.

**Inventario y facturas**
- Productos con SKU o código de barras, costo, precio y mínimo, con el saldo tras cada movimiento. Funciona con lectores USB.
- Facturas pendientes, pagadas o vencidas, abonos, saldo por cliente y adjuntos. También proveedores, con sus vencimientos.
- Una venta del inventario puede entrar también en la caja de hoy, al precio del producto. Es una casilla: las roturas y las muestras quedan fuera.

**Tus datos**
- Fiel nunca se conecta a internet y no hay cuenta.
- Todo está en `%APPDATA%\cierre`: `datos.json` y la carpeta `adjuntos`.
- Una copia JSON con todos tus registros (los adjuntos se quedan en su carpeta), e importar y exportar CSV para Excel.
- Pesos colombianos, pesos mexicanos, dólares o euros, guardados como números enteros para no perder un centavo al redondear.

## Demo

https://github.com/user-attachments/assets/5fa87c13-3e62-4341-bfe9-12de0367bdb5

<sub>24 segundos, en inglés. Empieza sin sonido: actívalo. Con subtítulos en nueve idiomas, en [la web](https://eyver.top/fiel/).</sub>

## Capturas

<table>
  <tr>
    <td colspan="2"><img src="assets/web/cierre-claro-en.png" alt="Cuenta por billetes y monedas. La aguja se ladea con la diferencia y solo se pone verde cuando cuadra." width="100%"><br>Cuenta por billetes y monedas. La aguja se ladea con la diferencia y solo se pone verde cuando cuadra.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="assets/web/producto-claro-en.png" alt="Una venta del inventario puede entrar también en la caja de hoy, al precio del producto. Es una casilla: las roturas y las muestras quedan fuera." width="100%"><br>Una venta del inventario puede entrar también en la caja de hoy, al precio del producto. Es una casilla: las roturas y las muestras quedan fuera.</td>
    <td width="50%" valign="top"><img src="assets/web/panel-facturas-claro-en.png" alt="Facturas pendientes, pagadas o vencidas, abonos, saldo por cliente y adjuntos. También proveedores, con sus vencimientos." width="100%"><br>Facturas pendientes, pagadas o vencidas, abonos, saldo por cliente y adjuntos. También proveedores, con sus vencimientos.</td>
  </tr>
</table>

## Instalación

1. Descarga [`fiel.zip`](https://github.com/eyverode/fiel/releases/latest/download/fiel.zip) de la última versión y descomprímelo.
2. Abre `fiel.exe`. No hay nada que instalar.
3. Anota lo que hay en el cajón.

Windows puede avisar de que el editor es desconocido, porque el programa no está firmado. Con `SHA256SUMS.txt`, en la misma versión, compruebas la descarga.

## Uso

| Para… | Haz esto |
| --- | --- |
| Empezar el día | **Caja** → **Apertura** |
| Anotar una venta o un gasto | **Caja** → **Entrada** o **Salida** → **Registrar** |
| Cerrar el día | **Conteo y cierre** → cuenta los billetes |
| Buscar en Inventario o Facturas | `Ctrl+F` |
| Añadir un producto o una factura | `Ctrl+N` |
| Traer datos de Acopio o Facturalo | **Ajustes** → **Importar copia** |

El efectivo esperado es la base más las entradas menos las salidas en efectivo. La diferencia es lo que contaste menos eso: si es positiva, sobra; si es negativa, falta.

## Compilar desde el código

Necesitas Rust estable, en Windows o Linux. En Windows, `start.bat` la compila y la abre.

```sh
git clone https://github.com/eyverode/fiel.git
cd fiel
cargo test --workspace
cargo build --release
```

## Notas

- No es un punto de venta ni un programa de contabilidad, y no emite facturas. Lleva la cuenta de las que ya tienes.
- No imprime el cierre y no separa turnos ni personas.
- No tiene conteo a ciegas: quien cuenta ve cuánto debería haber.
- Cambiar la moneda cambia cómo se escriben los valores. No los convierte.
- La app habla español e inglés. No hay versión para el celular.
- Antes se llamaba Cierre. Abre la versión nueva y tus datos están ahí; las cuentas por cobrar de Cierre 1 pasan a ser facturas.

## Contribuir

Se agradecen fallos, ideas, arreglos y traducciones: empieza por [CONTRIBUTING.md](CONTRIBUTING.md). Las vulnerabilidades, en privado, como explica [SECURITY.md](SECURITY.md).

## Licencia

[MIT](LICENSE) © eyverode

## Agradecimientos

- Letra: [Wix Madefor](https://github.com/wix-incubator/wixmadefor), con licencia SIL Open Font License.
- Ventana: [egui](https://github.com/emilk/egui).
- Música de la película: «Cipher», de [Kevin MacLeod](https://incompetech.com/music/royalty-free/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), recortada y mezclada con voz y efectos. Narración hecha con ElevenLabs.

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ffiel&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/fiel&type=date&legend=bottom-right" />
 </picture>
</a>
