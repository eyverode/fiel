//! Base común de las apps pequeñas en Rust: ventana con icono, tema HIG claro/oscuro con el acento de la
//! marca, fuentes (Wix Madefor + iconos Phosphor), idioma EN/ES y datos guardados de forma atómica.
//!
//! Uso mínimo:
//! ```ignore
//! comun::ejecutar(MARCA, |cc| MiApp::new(cc));
//! ```

use std::path::PathBuf;
use std::sync::Arc;

pub use eframe;
pub use egui;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme};
use serde::{Serialize, de::DeserializeOwned};

/// Identidad de una app: nombre visible, id de carpeta de datos, acento claro/oscuro e icono PNG.
#[derive(Clone, Copy)]
pub struct Marca {
    pub nombre: &'static str,
    /// Carpeta en %APPDATA% y clave de eframe. Solo ASCII sin espacios.
    pub id: &'static str,
    pub acento_claro: &'static str,
    pub acento_oscuro: &'static str,
    pub icono_png: &'static [u8],
}

/// "#15703a" → Color32. Cualquier cosa inválida da gris (no debe pasar con constantes).
pub fn hex(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(s.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128);
    Color32::from_rgb(v(0), v(2), v(4))
}

fn mezcla(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Colores del tema activo para dibujar a mano (tarjetas, etiquetas, avisos).
#[derive(Clone, Copy)]
pub struct Paleta {
    pub oscuro: bool,
    /// Tinta del tema: botones y selección.
    pub acento: Color32,
    /// El verde de la marca: solo cuando la caja cuadra.
    pub cuadra: Color32,
    pub sobre_acento: Color32,
    pub fondo: Color32,
    pub superficie: Color32,
    pub elevada: Color32,
    pub separador: Color32,
    pub texto: Color32,
    pub texto2: Color32,
    pub exito: Color32,
    pub aviso: Color32,
    pub peligro: Color32,
}

impl Paleta {
    pub fn de(marca: &Marca, oscuro: bool) -> Self {
        // Fiel: tinta sobre mostrador. El verde solo aparece cuando la caja cuadra.
        let cuadra = hex(if oscuro { marca.acento_oscuro } else { marca.acento_claro });
        if oscuro {
            Self {
                oscuro, acento: hex("#f0f2f5"), cuadra, sobre_acento: hex("#0d1117"),
                fondo: hex("#0d1117"), superficie: hex("#171c24"), elevada: hex("#171c24"), separador: hex("#2c343f"),
                texto: hex("#f0f2f5"), texto2: hex("#9ba5b2"),
                exito: hex("#f0f2f5"), aviso: hex("#f0b24a"), peligro: hex("#ff8d85"),
            }
        } else {
            Self {
                oscuro, acento: hex("#0d1117"), cuadra, sobre_acento: Color32::WHITE,
                fondo: hex("#f4f5f7"), superficie: Color32::WHITE, elevada: Color32::WHITE, separador: hex("#d5dae1"),
                texto: hex("#0d1117"), texto2: hex("#58616d"),
                exito: hex("#0d1117"), aviso: hex("#8a5300"), peligro: hex("#b3261e"),
            }
        }
    }

    /// Paleta del tema que egui está mostrando ahora mismo.
    pub fn actual(ctx: &egui::Context) -> Self {
        let marca = ctx.data(|d| d.get_temp::<MarcaGuardada>(egui::Id::unique(ID_MARCA))).map(|m| m.0).unwrap_or(MARCA_VACIA);
        Self::de(&marca, ctx.global_style().visuals.dark_mode)
    }

    /// Fondo de lo seleccionado: deja leer el texto principal y el secundario.
    pub fn marcado(&self) -> Color32 {
        if self.oscuro { self.separador } else { hex("#dfe3e9") }
    }

    pub fn tenue(&self) -> Color32 {
        mezcla(self.fondo, self.texto, if self.oscuro { 0.08 } else { 0.05 })
    }
}

const ID_MARCA: &str = "comun-marca";
const MARCA_VACIA: Marca = Marca { nombre: "", id: "app", acento_claro: "#0071e3", acento_oscuro: "#0a84ff", icono_png: &[] };

#[derive(Clone, Copy)]
struct MarcaGuardada(Marca);

// ---- Fuentes ----

pub const FAMILIA_ICONOS: &str = "iconos";
pub const FAMILIA_SEMI: &str = "semi";

/// Texto de icono Phosphor listo para `RichText`: `ui.label(comun::icono(comun::ic::DESCARGA, 18.0))`.
pub fn icono(c: char, px: f32) -> egui::RichText {
    egui::RichText::new(c.to_string()).font(FontId::new(px, FontFamily::Name(FAMILIA_ICONOS.into())))
}

/// Algunos códigos de Phosphor (regular). Lista completa: https://phosphoricons.com
pub mod ic {
    pub const CARPETA: char = '\u{E24A}';
    pub const ARCHIVO: char = '\u{E230}';
    pub const IMAGEN: char = '\u{E2CA}';
    pub const DESCARGA: char = '\u{E20A}';
    pub const SUBIR: char = '\u{E4C0}';
    pub const MAS: char = '\u{E3D4}';
    pub const PAPELERA: char = '\u{E4A6}';
    pub const BUSCAR: char = '\u{E30C}';
    pub const AJUSTES: char = '\u{E270}';
    pub const CHECK: char = '\u{E182}';
    pub const CERRAR: char = '\u{E4F6}';
    pub const AVISO: char = '\u{E4E0}';
    pub const CANDADO: char = '\u{E2FA}';
    pub const COHETE: char = '\u{E3FE}';
    pub const DESHACER: char = '\u{E038}';
    pub const COPIAR: char = '\u{E1CA}';
    pub const RECARGAR: char = '\u{E036}';
}

fn fuentes() -> FontDefinitions {
    let mut d = FontDefinitions::empty();
    let texto: &'static [u8] = include_bytes!("../fuentes/WixMadeforText.ttf");
    let titulo: &'static [u8] = include_bytes!("../fuentes/WixMadeforDisplay.ttf");
    for (n, b, peso) in [("texto", texto, 500.0), ("medio", texto, 600.0), ("semi", titulo, 700.0), ("cifra", titulo, 800.0)] {
        let tweak = egui::FontTweak { coords: egui::epaint::text::VariationCoords::new([(b"wght", peso)]), ..Default::default() };
        d.font_data.insert(n.into(), Arc::new(FontData::from_static(b).tweak(tweak)));
    }
    // Inter cubre lo que Wix Madefor no tenga en nombres de clientes o productos.
    d.font_data.insert("inter".into(), Arc::new(FontData::from_static(include_bytes!("../fuentes/Inter-Regular.ttf"))));
    d.font_data.insert("phosphor".into(), Arc::new(FontData::from_static(include_bytes!("../fuentes/Phosphor.ttf"))));
    // Reserva del sistema para acentos raros, emoji y alfabetos no latinos.
    let mut reserva = vec!["inter".to_string()];
    for (n, f) in [("segoe", "segoeui.ttf"), ("segoe-sim", "seguisym.ttf"), ("emoji", "seguiemj.ttf")] {
        if let Ok(b) = std::fs::read(PathBuf::from(r"C:\Windows\Fonts").join(f)) {
            d.font_data.insert(n.into(), Arc::new(FontData::from_owned(b)));
            reserva.push(n.to_string());
        }
    }
    let fam = |p: &str| std::iter::once(p.to_string()).chain(reserva.iter().cloned()).collect::<Vec<_>>();
    d.families.insert(FontFamily::Proportional, fam("texto"));
    d.families.insert(FontFamily::Monospace, fam("texto"));
    d.families.insert(FontFamily::Name("medio".into()), fam("medio"));
    d.families.insert(FontFamily::Name(FAMILIA_SEMI.into()), fam("semi"));
    d.families.insert(FontFamily::Name("cifra".into()), fam("cifra"));
    d.families.insert(FontFamily::Name(FAMILIA_ICONOS.into()), vec!["phosphor".into()]);
    d
}

// ---- Tema ----

fn estilo(style: &mut egui::Style, p: &Paleta) {
    let mut v = if p.oscuro { egui::Visuals::dark() } else { egui::Visuals::light() };
    let r = CornerRadius::same(20);
    v.panel_fill = p.fondo;
    v.window_fill = p.elevada;
    v.extreme_bg_color = p.superficie;
    v.faint_bg_color = p.tenue();
    v.code_bg_color = p.tenue();
    v.window_stroke = Stroke::new(1.0, p.separador);
    v.window_corner_radius = CornerRadius::same(18);
    v.menu_corner_radius = CornerRadius::same(10);
    v.hyperlink_color = p.acento;
    v.warn_fg_color = p.aviso;
    v.error_fg_color = p.peligro;
    v.selection.bg_fill = p.marcado();
    v.selection.stroke = Stroke::new(1.0, p.texto);
    v.text_cursor.stroke = Stroke::new(1.5, p.acento);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.superficie;
    w.noninteractive.weak_bg_fill = p.superficie;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.separador);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.texto);
    w.noninteractive.corner_radius = r;
    let hover = mezcla(p.superficie, p.texto, 0.08);
    let pulsado = mezcla(p.superficie, p.texto, 0.14);
    for (e, fondo) in [(&mut w.inactive, p.superficie), (&mut w.hovered, hover), (&mut w.active, pulsado), (&mut w.open, hover)] {
        e.bg_fill = fondo;
        e.weak_bg_fill = fondo;
        e.bg_stroke = Stroke::new(1.0, p.separador);
        e.fg_stroke = Stroke::new(1.0, p.texto);
        e.corner_radius = r;
        e.expansion = 0.0;
    }
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    style.visuals = v;
    if menos_movimiento() {
        style.animation_time = 0.0;
    }
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size = egui::vec2(40.0, 34.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(22.0, FontFamily::Name(FAMILIA_SEMI.into()))),
        (TextStyle::Body, FontId::proportional(14.5)),
        (TextStyle::Button, FontId::new(14.5, FontFamily::Name("medio".into()))),
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Monospace, FontId::monospace(13.5)),
    ]
    .into();
}

/// Aplica fuentes y tema claro/oscuro (sigue al sistema). Lo llama `ejecutar`; útil en pruebas.
pub fn preparar(ctx: &egui::Context, marca: &Marca) {
    ctx.set_fonts(fuentes());
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ID_MARCA), MarcaGuardada(*marca)));
    for (tema, oscuro) in [(Theme::Light, false), (Theme::Dark, true)] {
        let p = Paleta::de(marca, oscuro);
        ctx.style_mut_of(tema, |s| estilo(s, &p));
    }
}

fn icono_ventana(png: &[u8]) -> Option<egui::IconData> {
    let img = image::load_from_memory(png).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

// ---- Modo captura (para revisar pantallas sin tocar datos reales) ----
//
// COMUN_CAPTURA=salida.png  guarda una captura tras ~1,5 s y cierra la app.
// COMUN_TAMANO=1280x800     tamaño de ventana (por defecto 1100x720).
// COMUN_TEMA=claro|oscuro   fuerza el tema.
// COMUN_IDIOMA=es           idioma inicial (ver `idioma_inicial`).
// COMUN_ESCALA=1.5          agranda la interfaz, para capturas con más detalle.
// COMUN_VISTA=<nombre>      pantalla que la app debe mostrar (cada app decide qué nombres acepta).
// En captura `guardar` no escribe nada: las apps deben mostrar datos de ejemplo si `captura_activa()`.

pub fn captura_activa() -> bool {
    std::env::var_os("COMUN_CAPTURA").is_some()
}

/// Vista pedida para la captura (COMUN_VISTA), si la hay.
pub fn vista_captura() -> Option<String> {
    std::env::var("COMUN_VISTA").ok().filter(|v| !v.is_empty())
}

/// Idioma con el que arranca la app si aún no tiene uno guardado (o el de COMUN_IDIOMA en captura).
pub fn idioma_inicial() -> Idioma {
    match std::env::var("COMUN_IDIOMA").as_deref() {
        Ok("es") => Idioma::Es,
        _ => Idioma::En,
    }
}

struct Envoltorio<A> {
    app: A,
    salida: Option<PathBuf>,
    inicio: std::time::Instant,
    pedido: bool,
    rx: std::sync::mpsc::Receiver<Arc<egui::ColorImage>>,
    tx: std::sync::mpsc::Sender<Arc<egui::ColorImage>>,
}

impl<A: eframe::App> eframe::App for Envoltorio<A> {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        let Some(salida) = self.salida.clone() else { return };
        let ctx = ui.ctx().clone();
        if let Ok(img) = self.rx.try_recv() {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                let _ = buf.save(&salida);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !self.pedido && self.inicio.elapsed().as_millis() > 1500 {
            self.pedido = true;
            let tx = self.tx.clone();
            let c2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                let _ = tx.send(img);
                c2.request_repaint();
            });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.app.save(storage);
    }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(gl);
    }
}

/// Abre la ventana de la app con la marca aplicada.
pub fn ejecutar<A: eframe::App + 'static>(marca: Marca, crear: impl FnOnce(&eframe::CreationContext) -> A + 'static) -> eframe::Result {
    let tam = std::env::var("COMUN_TAMANO")
        .ok()
        .and_then(|t| t.split_once('x').and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])))
        .unwrap_or([1100.0, 720.0]);
    let mut vp = egui::ViewportBuilder::default()
        .with_title(marca.nombre)
        .with_inner_size(tam)
        .with_min_inner_size([560.0, 420.0]);
    if let Some(i) = icono_ventana(marca.icono_png) {
        vp = vp.with_icon(i);
    }
    let opciones = eframe::NativeOptions { viewport: vp, ..Default::default() };
    eframe::run_native(
        marca.id,
        opciones,
        Box::new(move |cc| {
            preparar(&cc.egui_ctx, &marca);
            match std::env::var("COMUN_TEMA").as_deref() {
                Ok("oscuro") => cc.egui_ctx.set_theme(egui::ThemePreference::Dark),
                Ok("claro") => cc.egui_ctx.set_theme(egui::ThemePreference::Light),
                _ => {}
            }
            if let Some(z) = std::env::var("COMUN_ESCALA").ok().and_then(|z| z.parse().ok()).filter(|_| captura_activa()) {
                cc.egui_ctx.set_zoom_factor(z);
            }
            let (tx, rx) = std::sync::mpsc::channel();
            let salida = std::env::var_os("COMUN_CAPTURA").map(PathBuf::from);
            Ok(Box::new(Envoltorio { app: crear(cc), salida, inicio: std::time::Instant::now(), pedido: false, rx, tx }))
        }),
    )
}

/// «Reducir movimiento» del sistema (o COMUN_QUIETO=1). Se consulta una vez.
pub fn menos_movimiento() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var_os("COMUN_QUIETO").is_some() || sistema_sin_animaciones())
}

#[cfg(windows)]
fn sistema_sin_animaciones() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(accion: u32, p: u32, dato: *mut core::ffi::c_void, f: u32) -> i32;
    }
    let mut anima: i32 = 1;
    // SPI_GETCLIENTAREAANIMATION
    let ok = unsafe { SystemParametersInfoW(0x1042, 0, (&mut anima as *mut i32).cast(), 0) };
    ok != 0 && anima == 0
}

#[cfg(not(windows))]
fn sistema_sin_animaciones() -> bool {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .is_ok_and(|o| o.stdout.starts_with(b"false"))
}

// ---- Idioma ----

/// Inglés por defecto; todo texto visible pasa por `t(en, es)`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, serde::Deserialize)]
pub enum Idioma {
    #[default]
    En,
    Es,
}

impl Idioma {
    pub fn t<'a>(self, en: &'a str, es: &'a str) -> &'a str {
        match self {
            Idioma::En => en,
            Idioma::Es => es,
        }
    }

    /// Selector compacto «EN | ES». Devuelve true si cambió.
    pub fn selector(&mut self, ui: &mut egui::Ui) -> bool {
        let antes = *self;
        ui.selectable_value(self, Idioma::En, "EN");
        ui.selectable_value(self, Idioma::Es, "ES");
        antes != *self
    }
}

// ---- Datos ----

/// %APPDATA%\<id>\<archivo> (crea la carpeta). En otros sistemas, ~/.config/<id>.
pub fn ruta_datos(id: &str, archivo: &str) -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(id);
    let _ = std::fs::create_dir_all(&dir);
    dir.join(archivo)
}

/// Lee JSON; si no existe da el valor por defecto. Si está dañado, lo aparta como .danado-<n> y da el defecto
/// (nunca se pierde el archivo original).
pub fn cargar<T: DeserializeOwned + Default>(id: &str, archivo: &str) -> T {
    let ruta = ruta_datos(id, archivo);
    let Ok(texto) = std::fs::read_to_string(&ruta) else { return T::default() };
    match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(_) => {
            let sello = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let _ = std::fs::rename(&ruta, ruta.with_extension(format!("danado-{sello}")));
            T::default()
        }
    }
}

/// Guarda JSON de forma atómica (archivo temporal + renombrar) para no dejar datos a medias si se corta.
pub fn guardar<T: Serialize>(id: &str, archivo: &str, valor: &T) -> std::io::Result<()> {
    if captura_activa() {
        return Ok(()); // las capturas nunca tocan los datos reales
    }
    let ruta = ruta_datos(id, archivo);
    let tmp = ruta.with_extension("tmp");
    let texto = serde_json::to_string_pretty(valor).map_err(std::io::Error::other)?;
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, &ruta)
}

// ---- Piezas de interfaz ----

/// Botón primario (relleno con el acento). Uno por pantalla.
pub fn boton_primario(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    let p = Paleta::actual(ui.ctx());
    ui.add(
        egui::Button::new(egui::RichText::new(texto).color(p.fondo).font(FontId::new(15.0, FontFamily::Name(FAMILIA_SEMI.into()))))
            .fill(p.texto)
            .stroke(Stroke::NONE)
            .min_size(egui::vec2(0.0, 40.0)),
    )
}

/// Tarjeta con el fondo de superficie y borde fino.
pub fn tarjeta<R>(ui: &mut egui::Ui, contenido: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = Paleta::actual(ui.ctx());
    egui::Frame::new()
        .fill(p.superficie)
        .stroke(Stroke::new(1.0, p.separador))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin::same(16))
        .show(ui, contenido)
        .inner
}

/// Estado vacío centrado con una acción. Devuelve true si se pulsó.
pub fn vacio(ui: &mut egui::Ui, ic: char, titulo: &str, texto: &str, accion: &str) -> bool {
    let p = Paleta::actual(ui.ctx());
    let mut pulsado = false;
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.25).max(24.0));
        ui.label(icono(ic, 44.0).color(p.texto2));
        ui.add_space(8.0);
        ui.label(egui::RichText::new(titulo).heading());
        ui.label(egui::RichText::new(texto).color(p.texto2));
        ui.add_space(12.0);
        if !accion.is_empty() {
            pulsado = boton_primario(ui, accion).clicked();
        }
    });
    pulsado
}

/// Mensaje temporal en la barra inferior (éxito o error), con hora.
#[derive(Default)]
pub struct Aviso {
    texto: String,
    error: bool,
    desde: Option<std::time::Instant>,
}

impl Aviso {
    pub fn ok(&mut self, t: impl Into<String>) {
        *self = Self { texto: t.into(), error: false, desde: Some(std::time::Instant::now()) };
    }
    pub fn error(&mut self, t: impl Into<String>) {
        *self = Self { texto: t.into(), error: true, desde: Some(std::time::Instant::now()) };
    }
    /// Dibuja el aviso si sigue vigente (6 s; los errores se quedan hasta el siguiente aviso).
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        let Some(t0) = self.desde else { return };
        if !self.error && t0.elapsed().as_secs() >= 6 {
            self.desde = None;
            return;
        }
        let p = Paleta::actual(ui.ctx());
        let (c, ic) = if self.error { (p.peligro, ic::AVISO) } else { (p.exito, ic::CHECK) };
        ui.horizontal(|ui| {
            ui.label(icono(ic, 16.0).color(c));
            ui.label(egui::RichText::new(&self.texto).color(c));
        });
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn contraste(a: Color32, b: Color32) -> f32 {
        let l = |c: Color32| {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        };
        let (x, y) = (l(a) + 0.05, l(b) + 0.05);
        x.max(y) / x.min(y)
    }

    #[test]
    fn hex_y_contraste() {
        assert_eq!(hex("#15703a"), Color32::from_rgb(0x15, 0x70, 0x3a));
        // texto ≥ 4,5:1 en los dos temas, y el verde solo vive en `cuadra`
        assert!(Paleta::de(&Marca { nombre: "x", id: "x", acento_claro: "#0b7a48", acento_oscuro: "#35c97f", icono_png: &[] }, false).exito != hex("#0b7a48"));
        let marca = Marca { nombre: "x", id: "x", acento_claro: "#0b7a48", acento_oscuro: "#35c97f", icono_png: &[] };
        for oscuro in [false, true] {
            let p = Paleta::de(&marca, oscuro);
            for (a, b) in [(p.texto, p.fondo), (p.texto2, p.fondo), (p.texto2, p.superficie), (p.acento, p.fondo), (p.peligro, p.superficie), (p.sobre_acento, p.acento), (p.cuadra, p.fondo), (p.texto, p.marcado()), (p.texto2, p.marcado()), (p.aviso, p.superficie)] {
                assert!(contraste(a, b) >= 4.5, "{a:?} sobre {b:?}");
            }
        }
    }

    #[test]
    fn guardar_y_cargar_sin_perder_datos() {
        let id = "comun-prueba-datos";
        guardar(id, "d.json", &vec![1, 2, 3]).unwrap();
        assert_eq!(cargar::<Vec<i32>>(id, "d.json"), vec![1, 2, 3]);
        std::fs::write(ruta_datos(id, "d.json"), "{roto").unwrap();
        assert_eq!(cargar::<Vec<i32>>(id, "d.json"), Vec::<i32>::new());
        let apartados = std::fs::read_dir(ruta_datos(id, "")).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().contains("danado")).count();
        assert!(apartados >= 1, "el archivo dañado debe apartarse, no borrarse");
        let _ = std::fs::remove_dir_all(ruta_datos(id, ""));
    }
}
