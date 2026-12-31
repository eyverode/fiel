#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Fiel: la caja de un negocio pequeño, con su inventario (kardex) y sus facturas por cobrar.
//! Apertura, entradas y salidas por método, cuentas por pagar, conteo, cierre con diferencia e historial.

mod aguja;
mod csvx;
mod dinero;
mod facturas;
mod inventario;
mod logica;

use comun::{eframe, egui, ic, icono, Aviso, Idioma, Marca, Paleta};
use dinero::Moneda;
use egui::{Align, Color32, CornerRadius, Key, Layout, Margin, RichText, vec2};
use egui_extras::{Column, TableBuilder};
use facturas::Facturas;
use inventario::Inventario;
use logica::{ACaja, Banda, Cierre, Datos, Err as E, ErrCopia, EstadoCuenta, Lado, Metodo};

// `id` sigue siendo "cierre": es la carpeta de los datos de quien ya usaba la app.
// Los dos colores son el verde de la marca: solo se usa cuando la caja cuadra.
const MARCA: Marca = Marca { nombre: "Fiel", id: "cierre", acento_claro: "#0b7a48", acento_oscuro: "#35c97f", icono_png: include_bytes!("../assets/icon.png") };
const ARCHIVO: &str = "datos.json";

#[derive(PartialEq, Clone, Copy)]
enum Vista {
    Caja,
    Inventario,
    Facturas,
    Cuentas,
    Cierre,
    Historial,
    Analisis,
    Ajustes,
}

enum Confirma {
    Copia(Box<Datos>),
    Movs(String),
    Cuentas(String),
    Reabrir(String),
    BorrarMov(u64),
}

struct Abono {
    id: u64,
    monto: String,
    metodo: Metodo,
    en_caja: bool,
}

struct App {
    datos: Datos,
    idioma: Idioma,
    vista: Vista,
    inventario: Inventario,
    facturas: Facturas,
    // caja
    base: String,
    entrada: bool,
    monto: String,
    metodo: Metodo,
    categoria: String,
    concepto: String,
    // cuentas por pagar
    c_tercero: String,
    c_concepto: String,
    c_monto: String,
    c_venc: String,
    abono: Option<Abono>,
    // cierre
    nota: String,
    detalle: Option<String>,
    confirma: Option<Confirma>,
    aviso: Aviso,
    sucio: bool,
    hoy: String,
    /// Máscaras del logotipo y los iconos, que se tiñen con la tinta del tema.
    arte: std::collections::HashMap<&'static str, egui::TextureHandle>,
}

fn arte(ctx: &egui::Context) -> std::collections::HashMap<&'static str, egui::TextureHandle> {
    let lista: [(&'static str, &[u8]); 9] = [
        ("letras", include_bytes!("../assets/letras.png")),
        ("caja", include_bytes!("../assets/ico-caja.png")),
        ("inventario", include_bytes!("../assets/ico-inventario.png")),
        ("facturas", include_bytes!("../assets/ico-facturas.png")),
        ("porpagar", include_bytes!("../assets/ico-porpagar.png")),
        ("conteo", include_bytes!("../assets/ico-conteo.png")),
        ("historial", include_bytes!("../assets/ico-historial.png")),
        ("semana", include_bytes!("../assets/ico-semana.png")),
        ("copia", include_bytes!("../assets/ico-copia.png")),
    ];
    lista
        .into_iter()
        .filter_map(|(n, b)| {
            let i = eframe::icon_data::from_png_bytes(b).ok()?;
            let c = egui::ColorImage::from_rgba_unmultiplied([i.width as usize, i.height as usize], &i.rgba);
            Some((n, ctx.load_texture(n, c, egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)))))
        })
        .collect()
}

pub fn exportar(aviso: &mut Aviso, idioma: Idioma, nombre: &str, filtro: &str, contenido: String) {
    let Some(ruta) = rfd::FileDialog::new().add_filter(filtro, &[filtro.to_lowercase().as_str()]).set_file_name(nombre).save_file() else { return };
    match std::fs::write(&ruta, contenido) {
        Ok(()) => aviso.ok(format!("{} {}", idioma.t("Saved to", "Guardado en"), ruta.display())),
        Err(e) => aviso.error(format!("{}: {e}", idioma.t("Could not save", "No se pudo guardar"))),
    }
}

pub fn leer_texto(ruta: &std::path::Path) -> std::io::Result<String> {
    let b = std::fs::read(ruta)?;
    // Excel en español guarda en Windows-1252: si no es UTF-8 se lee byte a byte.
    Ok(String::from_utf8(b.clone()).unwrap_or_else(|_| b.iter().map(|&x| x as char).collect()))
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        let captura = comun::captura_activa();
        let mut datos: Datos = if captura { Datos::default() } else { comun::cargar(MARCA.id, ARCHIVO) };
        let idioma = if captura { comun::idioma_inicial() } else { datos.idioma.unwrap_or_else(comun::idioma_inicial) };
        let hoy = logica::fecha_str(logica::hoy());
        let mut vista = Vista::Caja;
        let mut detalle = None;
        if captura {
            datos = Datos::ejemplo(idioma);
            match comun::vista_captura().as_deref() {
                Some("cuentas") => vista = Vista::Cuentas,
                Some("cierre") => {
                    // el conteo de ejemplo menos un billete de 5.000: que se vea la aguja trabajando
                    vista = Vista::Cierre;
                    if let Some(n) = datos.conteo.get_mut(&logica::clave_denom('b', 5_000)) {
                        *n = n.saturating_sub(1);
                    }
                    datos.conteo.retain(|_, n| *n > 0);
                }
                Some("cuadrado") => {
                    // el conteo de ejemplo, ajustado hasta que cuadre
                    vista = Vista::Cierre;
                    let fecha = logica::fecha_str(logica::hoy());
                    let mut falta = datos.esperado_efectivo(&fecha);
                    datos.conteo.clear();
                    for (t, v) in logica::denominaciones(datos.moneda) {
                        let n = falta / v;
                        if n > 0 {
                            datos.conteo.insert(logica::clave_denom(t, v), n as u32);
                            falta -= n * v;
                        }
                    }
                }
                Some("historial") => {
                    vista = Vista::Historial;
                    detalle = datos.cierres.last().map(|c| c.fecha.clone());
                }
                Some("analisis") => vista = Vista::Analisis,
                Some("ajustes") => vista = Vista::Ajustes,
                _ => {}
            }
        }
        let c_venc = logica::fecha_str(logica::hoy() + chrono::Duration::days(30));
        let sucio = datos.migrar_cobros() > 0;
        let mut a = Self {
            datos,
            idioma,
            vista,
            inventario: Inventario::new(),
            facturas: Facturas::new(),
            base: String::new(),
            entrada: true,
            monto: String::new(),
            metodo: Metodo::Efectivo,
            categoria: "venta".into(),
            concepto: String::new(),
            c_tercero: String::new(),
            c_concepto: String::new(),
            c_monto: String::new(),
            c_venc,
            abono: None,
            nota: String::new(),
            detalle,
            confirma: None,
            aviso: Aviso::default(),
            sucio,
            hoy,
            arte: arte(ctx),
        };
        if let Some(v) = comun::vista_captura().filter(|_| captura) {
            match v.as_str() {
                "inventario" | "productos" | "producto" | "movimientos" => {
                    a.vista = Vista::Inventario;
                    a.con_inventario(|i| i.captura(&v));
                }
                "panel-facturas" | "facturas" | "factura" => {
                    a.vista = Vista::Facturas;
                    a.con_facturas(|f| f.captura(&v));
                }
                _ => {}
            }
        }
        a
    }

    fn t<'a>(&self, en: &'a str, es: &'a str) -> &'a str {
        self.idioma.t(en, es)
    }
    fn m(&self) -> Moneda {
        self.datos.moneda
    }

    fn err(&self, e: E) -> String {
        let m = self.m();
        match e {
            E::Monto => self.t("Enter an amount greater than zero.", "Escribe un monto mayor que cero.").into(),
            E::SinCategoria => self.t("Pick a category.", "Elige una categoría.").into(),
            E::DiaCerrado => self.t("This day is closed. Reopen it from the history to change it.", "Ese día está cerrado. Reábrelo desde el historial para cambiarlo.").into(),
            E::YaCerrado => self.t("This day is already closed.", "Este día ya está cerrado.").into(),
            E::Tercero => self.t("Enter the name.", "Escribe el nombre.").into(),
            E::Fecha => self.t("Due date must be YYYY-MM-DD.", "El vencimiento debe ser AAAA-MM-DD.").into(),
            E::NoExiste => self.t("That item no longer exists.", "Ese elemento ya no existe.").into(),
            E::Excede { saldo } => format!("{} {}", self.t("More than the balance:", "Más que el saldo:"), m.fmt(saldo)),
        }
    }

    fn fallo(&mut self, e: E) {
        let m = self.err(e);
        self.aviso.error(m);
    }

    fn ok(&mut self, en: &str, es: &str) {
        let m = self.t(en, es).to_string();
        self.aviso.ok(m);
        self.sucio = true;
    }

    fn registrar(&mut self) {
        let Some(monto) = self.m().parse(&self.monto) else { return self.fallo(E::Monto) };
        let (e, me, ca, co) = (self.entrada, self.metodo, self.categoria.clone(), self.concepto.clone());
        match self.datos.registrar(e, monto, me, &ca, &co, logica::ahora()) {
            Ok(_) => {
                self.monto.clear();
                self.concepto.clear();
                self.ok("Movement recorded.", "Movimiento registrado.");
            }
            Err(x) => self.fallo(x),
        }
    }

    fn exportar(&mut self, nombre: &str, filtro: &str, contenido: String) {
        exportar(&mut self.aviso, self.idioma, nombre, filtro, contenido);
    }

    // El inventario y las facturas son dueños de su pantalla, no de los datos: se les prestan (con el
    // aviso, la moneda y el idioma) y vuelven al terminar, para que todo se guarde y se sume en un sitio.

    fn con_inventario(&mut self, f: impl FnOnce(&mut Inventario)) {
        let s = &mut self.inventario;
        std::mem::swap(&mut self.datos.inventario, &mut s.datos);
        std::mem::swap(&mut self.aviso, &mut s.aviso);
        (s.idioma, s.datos.moneda) = (self.idioma, self.datos.moneda);
        f(s);
        std::mem::swap(&mut self.datos.inventario, &mut s.datos);
        std::mem::swap(&mut self.aviso, &mut s.aviso);
        self.sucio |= std::mem::take(&mut s.sucio);
        let a = s.a_caja.take();
        self.anotar(a);
    }

    fn con_facturas(&mut self, f: impl FnOnce(&mut Facturas)) {
        let s = &mut self.facturas;
        std::mem::swap(&mut self.datos.facturas, &mut s.datos);
        std::mem::swap(&mut self.aviso, &mut s.aviso);
        (s.idioma, s.datos.moneda) = (self.idioma, self.datos.moneda);
        s.hoy = logica::hoy();
        f(s);
        std::mem::swap(&mut self.datos.facturas, &mut s.datos);
        std::mem::swap(&mut self.aviso, &mut s.aviso);
        self.sucio |= std::mem::take(&mut s.sucio);
        let a = s.a_caja.take();
        self.anotar(a);
    }

    fn anotar(&mut self, a: Option<ACaja>) {
        let Some(a) = a else { return };
        match self.datos.registrar(a.entrada, a.monto, a.metodo, a.categoria, &a.concepto, logica::ahora()) {
            Ok(_) => self.ok("Saved, and recorded in today's register.", "Guardado y anotado en la caja de hoy."),
            Err(e) => {
                let m = format!("{} {}", self.t("Saved, but not recorded in the register.", "Guardado, pero no se anotó en la caja."), self.err(e));
                self.aviso.error(m);
            }
        }
    }

    fn leer_archivo(&mut self, ruta: Option<std::path::PathBuf>, filtro: &str, exts: &[&str]) -> Option<String> {
        let ruta = ruta.or_else(|| rfd::FileDialog::new().add_filter(filtro, exts).pick_file())?;
        match leer_texto(&ruta) {
            Ok(s) => Some(s),
            Err(e) => {
                let m = format!("{}: {e}", self.t("Could not read the file", "No se pudo leer el archivo"));
                self.aviso.error(m);
                None
            }
        }
    }

    fn importar_csv(&mut self, ruta: Option<std::path::PathBuf>, cuentas: bool) {
        if let Some(s) = self.leer_archivo(ruta, "CSV", &["csv", "txt"]) {
            self.confirma = Some(if cuentas { Confirma::Cuentas(s) } else { Confirma::Movs(s) });
        }
    }

    fn importar_copia(&mut self) {
        let Some(s) = self.leer_archivo(None, "JSON", &["json"]) else { return };
        match self.datos.con_copia(&s) {
            Ok(d) => self.confirma = Some(Confirma::Copia(Box::new(d))),
            Err(ErrCopia::Formato) => {
                let m = self.t("That file is not a backup from Fiel, Cierre, Acopio or Facturalo.", "Ese archivo no es una copia de Fiel, Cierre, Acopio ni Facturalo.").to_string();
                self.aviso.error(m)
            }
            Err(ErrCopia::Moneda(m)) => {
                let m = format!("{} {}.", self.t("That backup is in another currency. First change yours to", "Esa copia está en otra moneda. Cambia primero la tuya a"), m.codigo());
                self.aviso.error(m)
            }
        }
    }

    // ---- Piezas ----

    fn chip(&self, ui: &mut egui::Ui, texto: &str, c: Color32) {
        egui::Frame::new().fill(c.gamma_multiply(0.16)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(texto).small().strong().color(c)).selectable(false));
        });
    }

    fn tarjeta_cifra(ui: &mut egui::Ui, p: &Paleta, titulo: &str, valor: &str, color: Option<Color32>, nota: &str) {
        comun::tarjeta(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(titulo).small().color(p.texto2)).truncate());
            ui.add(egui::Label::new(cifra(valor, 28.0).color(color.unwrap_or(p.texto))).truncate());
            ui.add(egui::Label::new(RichText::new(nota).small().color(p.texto2)).truncate());
        });
    }

    fn fila_cifras(&self, ui: &mut egui::Ui, items: &[(String, String, Option<Color32>, String)], p: &Paleta) {
        let ancho = ui.available_width();
        let cols = ((ancho + 12.0) / 220.0).floor().clamp(1.0, items.len() as f32) as usize;
        for fila in items.chunks(cols) {
            ui.columns(cols, |c| {
                for (i, (t, v, col, n)) in fila.iter().enumerate() {
                    Self::tarjeta_cifra(&mut c[i], p, t, v, *col, n);
                }
            });
        }
    }

    /// Diferencia de hoy y efectivo esperado: la del cierre o, si el día sigue abierto, la del conteo en curso.
    fn hoy_cuadre(&self) -> (Option<i64>, i64) {
        match self.datos.cierre(&self.hoy) {
            Some(c) => (Some(c.diferencia), c.esperado),
            None => {
                let e = self.datos.esperado_efectivo(&self.hoy);
                let contado = Datos::total_conteo(&self.datos.conteo, self.m());
                ((!self.datos.conteo.is_empty()).then(|| contado - e), e)
            }
        }
    }

    fn pestana(&self, ui: &mut egui::Ui, p: &Paleta, icono: &str, texto: &str, activa: bool) -> egui::Response {
        let fuente = egui::FontId::new(14.5, egui::FontFamily::Name("medio".into()));
        let tinta = if activa { p.fondo } else { p.texto };
        let g = ui.painter().layout_no_wrap(texto.to_string(), fuente, tinta);
        let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 48.0, 38.0), egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, activa, texto));
        if activa || resp.hovered() || resp.has_focus() {
            let fondo = if activa { p.texto } else { p.tenue() };
            ui.painter().rect_filled(r, CornerRadius::same(19), fondo);
        }
        if let Some(t) = self.arte.get(icono) {
            let rc = egui::Rect::from_center_size(egui::pos2(r.left() + 22.0, r.center().y), vec2(17.0, 17.0));
            egui::Image::from_texture((t.id(), rc.size())).tint(tinta).paint_at(ui, rc);
        }
        ui.painter().galley(egui::pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, tinta);
        resp
    }

    fn barra(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let (dif, esperado) = self.hoy_cuadre();
        egui::Panel::top("barra").frame(egui::Frame::new().fill(p.superficie).inner_margin(Margin::symmetric(16, 10))).show(ui, |ui| {
            ui.horizontal(|ui| {
                let grados = dif.map_or(0.0, |d| aguja::inclinacion(d, esperado));
                aguja::logotipo(ui, p, self.arte.get("letras"), grados, dif == Some(0), 34.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.idioma.selector(ui) {
                        self.datos.idioma = Some(self.idioma);
                        self.sucio = true;
                    }
                    let tip = self.t("Settings and data", "Ajustes y datos");
                    if self.pestana(ui, p, "copia", self.t("Settings", "Ajustes"), self.vista == Vista::Ajustes).on_hover_text(tip).clicked() {
                        self.vista = Vista::Ajustes;
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                let items = [
                    (Vista::Caja, "caja", self.t("Register", "Caja")),
                    (Vista::Inventario, "inventario", self.t("Inventory", "Inventario")),
                    (Vista::Facturas, "facturas", self.t("Invoices", "Facturas")),
                    (Vista::Cuentas, "porpagar", self.t("Payables", "Por pagar")),
                    (Vista::Cierre, "conteo", self.t("Count & close", "Conteo y cierre")),
                    (Vista::Historial, "historial", self.t("History", "Historial")),
                    (Vista::Analisis, "semana", self.t("Analysis", "Análisis")),
                ];
                let mut ir = None;
                for (v, i, n) in items {
                    if self.pestana(ui, p, i, n, self.vista == v).clicked() {
                        ir = Some(v);
                    }
                }
                if let Some(v) = ir {
                    self.vista = v;
                }
            });
        });
    }

    fn cerrado_aviso(&self, ui: &mut egui::Ui, p: &Paleta) {
        if let Some(c) = self.datos.cierre(&self.hoy) {
            let (txt, col) = self.texto_dif(c.diferencia, p);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(icono(ic::CANDADO, 16.0).color(p.texto2));
                    ui.label(format!("{} {} · ", self.t("Today is closed at", "Hoy está cerrado a las"), c.hora));
                    ui.label(RichText::new(txt).strong().color(col));
                });
            });
        }
    }

    fn texto_dif(&self, d: i64, p: &Paleta) -> (String, Color32) {
        let m = self.m();
        match d {
            0 => (self.t("It balances.", "Cuadró.").into(), p.cuadra),
            d if d > 0 => (format!("{} {}", self.t("Over by", "Sobran"), m.fmt(d)), p.texto),
            d => (format!("{} {}", self.t("Short by", "Faltan"), m.fmt(d.saturating_neg())), p.texto),
        }
    }

    // ---- Vistas ----

    fn caja(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        let hoy = self.hoy.clone();
        let cerrado = self.datos.cierre(&hoy).is_some();
        let saldo = self.datos.saldo(&hoy);
        let dia = logica::hoy().format("%d").to_string().parse::<u32>().unwrap_or(1);
        let baja = self.datos.alerta_baja(saldo);
        let items = vec![
            (self.t("Balance today", "Saldo de hoy").to_string(), m.fmt(saldo), Some(if baja { p.peligro } else { p.texto }), format!("{} {}", self.t("In", "Entradas"), m.fmt(self.datos.entradas(&hoy)))),
            (self.t("Projected (30 days)", "Proyectado (30 días)").to_string(), m.fmt(logica::proyectado(saldo, dia)), None, self.t("Balance / day of month x 30", "Saldo / día del mes x 30").to_string()),
            (self.t("Alert", "Alerta").to_string(), if baja { self.t("LOW", "BAJO") } else { self.t("OK", "OK") }.to_string(), Some(if baja { p.peligro } else { p.texto }), format!("{} {}", self.t("Below", "Bajo"), m.fmt(self.datos.config.alerta_sobregiro))),
            (self.t("Cash expected", "Efectivo esperado").to_string(), m.fmt(self.datos.esperado_efectivo(&hoy)), None, format!("{} {}", self.t("Out", "Salidas"), m.fmt(self.datos.salidas(&hoy)))),
        ];
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.cerrado_aviso(ui, p);
            // Apertura
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(idioma.t("Opening float (cash at the start of the day)", "Apertura (efectivo con que empieza el día)")).strong());
                match self.datos.apertura(&hoy) {
                    Some(b) if self.base.is_empty() => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(m.fmt(b)).size(18.0).strong());
                            if !cerrado && ui.button(idioma.t("Change", "Cambiar")).clicked() {
                                self.base = m.plano(b);
                            }
                        });
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            let r = ui.add(egui::TextEdit::singleline(&mut self.base).hint_text(m.fmt(0)).desired_width(140.0));
                            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                            let etiqueta = idioma.t("Open the day", "Abrir el día");
                            let b = if self.datos.apertura(&hoy).is_none() { comun::boton_primario(ui, etiqueta) } else { ui.button(idioma.t("Save", "Guardar")) };
                            if b.clicked() || enter {
                                match m.parse(&self.base) {
                                    Some(v) => match self.datos.abrir(&hoy, v) {
                                        Ok(()) => {
                                            self.base.clear();
                                            self.ok("Opening float saved.", "Apertura guardada.");
                                        }
                                        Err(x) => self.fallo(x),
                                    },
                                    None => self.fallo(E::Monto),
                                }
                            }
                        });
                    }
                }
            });
            ui.add_space(8.0);
            self.fila_cifras(ui, &items, p);
            ui.add_space(8.0);
            let ancho = ui.available_width();
            let form = |this: &mut Self, ui: &mut egui::Ui| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(this.t("Quick entry", "Registro rápido")).strong());
                    ui.horizontal(|ui| {
                        let (a, b) = (this.t("In  +", "Entrada +"), this.t("Out  -", "Salida -"));
                        if ui.selectable_value(&mut this.entrada, true, a).clicked() {
                            this.categoria = "venta".into();
                        }
                        if ui.selectable_value(&mut this.entrada, false, b).clicked() {
                            this.categoria = "inventario".into();
                        }
                    });
                    ui.label(RichText::new(format!("{} ({})", this.t("Amount", "Monto"), m.codigo())).small().color(p.texto2));
                    let r = ui.add(egui::TextEdit::singleline(&mut this.monto).id_salt("monto").desired_width(f32::INFINITY));
                    let mut enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.label(RichText::new(this.t("Method", "Método")).small().color(p.texto2));
                    ui.horizontal_wrapped(|ui| {
                        for mt in Metodo::TODOS {
                            ui.selectable_value(&mut this.metodo, mt, mt.nombre(idioma));
                        }
                    });
                    ui.label(RichText::new(this.t("Category", "Categoría")).small().color(p.texto2));
                    let cats: &[&str] = if this.entrada { &logica::CATEGORIAS_ENTRADA } else { &logica::CATEGORIAS_SALIDA };
                    if !cats.contains(&this.categoria.as_str()) {
                        this.categoria = cats[0].into();
                    }
                    egui::ComboBox::from_id_salt("cat").selected_text(logica::categoria_nombre(&this.categoria, idioma)).width(220.0).show_ui(ui, |ui| {
                        for c in cats {
                            ui.selectable_value(&mut this.categoria, c.to_string(), logica::categoria_nombre(c, idioma));
                        }
                    });
                    ui.label(RichText::new(this.t("Concept (optional)", "Concepto (opcional)")).small().color(p.texto2));
                    let r2 = ui.add(egui::TextEdit::singleline(&mut this.concepto).desired_width(f32::INFINITY));
                    enter |= r2.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if comun::boton_primario(ui, this.t("Record", "Registrar")).clicked() || enter {
                        this.registrar();
                    }
                });
            };
            let lista = |this: &mut Self, ui: &mut egui::Ui| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(this.t("By method today", "Por método hoy")).strong());
                    for (mt, e, s) in this.datos.por_metodo(&hoy) {
                        if e == 0 && s == 0 {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            ui.label(mt.nombre(idioma));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(m.fmt(e - s)).strong());
                                ui.label(RichText::new(format!("+{} / -{}", m.fmt(e), m.fmt(s))).small().color(p.texto2));
                            });
                        });
                    }
                    ui.separator();
                    ui.label(RichText::new(this.t("Movements today", "Movimientos de hoy")).strong());
                    let movs: Vec<logica::Mov> = this.datos.movimientos.iter().rev().filter(|x| x.fecha == hoy).cloned().collect();
                    if movs.is_empty() {
                        ui.label(RichText::new(this.t("0 movements today.", "0 movimientos hoy.")).color(p.texto2));
                    }
                    let mut borrar = None;
                    for mv in &movs {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !cerrado && ui.small_button(icono(ic::PAPELERA, 13.0)).on_hover_text(idioma.t("Delete", "Eliminar")).clicked() {
                                    borrar = Some(mv.id);
                                }
                                let col = if mv.monto > 0 { p.exito } else { p.peligro };
                                ui.label(RichText::new(format!("{}{}", if mv.monto > 0 { "+" } else { "" }, m.fmt(mv.monto))).strong().color(col));
                                let extra = if mv.concepto.is_empty() { String::new() } else { format!(" · {}", mv.concepto) };
                                let txt = format!("{} · {} · {}{}", mv.hora, mv.metodo.nombre(idioma), logica::categoria_nombre(&mv.categoria, idioma), extra);
                                ui.add(egui::Label::new(RichText::new(txt).small().color(p.texto2)).truncate());
                            });
                        });
                    }
                    if let Some(id) = borrar {
                        this.confirma = Some(Confirma::BorrarMov(id));
                    }
                });
            };
            if ancho >= 760.0 {
                ui.columns(2, |c| {
                    form(self, &mut c[0]);
                    lista(self, &mut c[1]);
                });
            } else {
                form(self, ui);
                ui.add_space(8.0);
                lista(self, ui);
            }
        });
    }

    fn cuentas(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        let hoy = logica::hoy();
        let totales = vec![
            (self.t("Payable total", "Por pagar").to_string(), m.fmt(self.datos.total_pendiente(Lado::Pagar)), Some(p.peligro), String::new()),
            (self.t("Receivable total", "Por cobrar").to_string(), m.fmt(self.datos.total_pendiente(Lado::Cobrar)), Some(p.exito), self.t("From your invoices", "De tus facturas").to_string()),
        ];
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.fila_cifras(ui, &totales, p);
            ui.add_space(8.0);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                let (ti, tp) = (idioma.t("New payable", "Nueva cuenta por pagar"), idioma.t("Supplier", "Proveedor"));
                ui.label(RichText::new(ti).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.c_tercero).hint_text(tp).desired_width(150.0));
                    ui.add(egui::TextEdit::singleline(&mut self.c_concepto).hint_text(idioma.t("Concept", "Concepto")).desired_width(150.0));
                    ui.add(egui::TextEdit::singleline(&mut self.c_monto).hint_text(format!("{} ({})", idioma.t("Amount", "Monto"), m.codigo())).desired_width(130.0));
                    ui.add(egui::TextEdit::singleline(&mut self.c_venc).hint_text("YYYY-MM-DD").desired_width(116.0));
                    if ui.button(idioma.t("Add", "Agregar")).clicked() {
                        match m.parse(&self.c_monto) {
                            None => self.fallo(E::Monto),
                            Some(v) => match self.datos.nueva_cuenta(Lado::Pagar, &self.c_tercero.clone(), &self.c_concepto.clone(), v, &self.c_venc.clone(), hoy) {
                                Ok(_) => {
                                    self.c_tercero.clear();
                                    self.c_concepto.clear();
                                    self.c_monto.clear();
                                    self.ok("Account saved.", "Cuenta guardada.");
                                }
                                Err(x) => self.fallo(x),
                            },
                        }
                    }
                });
            });
            ui.add_space(8.0);
            let lista: Vec<logica::Cuenta> = self.datos.pendientes(Lado::Pagar).into_iter().cloned().collect();
            if lista.is_empty() {
                ui.add_space(16.0);
                ui.vertical_centered(|ui| ui.label(RichText::new(idioma.t("Nothing pending here.", "Nada pendiente aquí.")).color(p.texto2)));
            }
            for c in &lista {
                let est = self.datos.estado_cuenta(c, hoy);
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 330.0).max(80.0);
                        ui.allocate_ui_with_layout(vec2(w, 30.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.add(egui::Label::new(RichText::new(&c.tercero).strong()).truncate());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(idioma.t("Pay", "Abonar")).clicked() {
                                self.abono = Some(Abono { id: c.id, monto: m.plano(c.saldo()), metodo: Metodo::Efectivo, en_caja: true });
                            }
                            match est {
                                EstadoCuenta::Vencida => self.chip(ui, idioma.t("Overdue", "Vencida"), p.peligro),
                                EstadoCuenta::Proxima(d) => self.chip(ui, &format!("{d} d"), p.aviso),
                                EstadoCuenta::Normal => {}
                            }
                            ui.label(RichText::new(m.fmt(c.saldo())).strong());
                        });
                    });
                    let abonado = if c.pagado > 0 { format!(" · {} {}", idioma.t("paid", "abonado"), m.fmt(c.pagado)) } else { String::new() };
                    ui.add(egui::Label::new(RichText::new(format!("{} · {} {}{}", c.concepto, idioma.t("due", "vence"), c.vencimiento, abonado)).small().color(p.texto2)).truncate());
                });
                ui.add_space(4.0);
            }
        });
    }

    fn conteo(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        let hoy = self.hoy.clone();
        let cierre = self.datos.cierre(&hoy).cloned();
        let esperado = self.datos.esperado_efectivo(&hoy);
        let contado = Datos::total_conteo(&self.datos.conteo, m);
        let (e, c) = cierre.as_ref().map_or((esperado, contado), |x| (x.esperado, x.contado));
        let dif = self.hoy_cuadre().0;
        let cuadra = dif == Some(0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            self.cerrado_aviso(ui, p);
            let ancho = ui.available_width();
            // la esfera: la aguja apunta al punto cuando cuadra
            let grados = dif.map_or(0.0, |d| aguja::inclinacion(d, e));
            let marcador = |ui: &mut egui::Ui| {
                let (rotulo, numero) = match dif {
                    None => (idioma.t("Count the drawer. There should be", "Cuenta el cajón. Debería haber"), e),
                    Some(0) => (idioma.t("It balances.", "Cuadró."), 0),
                    Some(d) if d < 0 => (idioma.t("Short by", "Faltan"), d.saturating_neg()),
                    Some(d) => (idioma.t("Over by", "Sobran"), d),
                };
                ui.label(RichText::new(rotulo).size(20.0).family(egui::FontFamily::Name("medio".into())));
                let texto = m.fmt(numero);
                // el número llena el ancho sin partirse
                let tam = (ui.available_width() / (texto.chars().count() as f32 * 0.58)).clamp(30.0, 92.0);
                ui.label(cifra(&texto, tam).color(if cuadra { p.cuadra } else { p.texto }));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 32.0;
                    for (v, n) in [(e, idioma.t("Should be there", "Debería haber")), (c, idioma.t("You counted", "Has contado"))] {
                        ui.vertical(|ui| {
                            ui.label(cifra(&m.fmt(v), 22.0));
                            ui.label(RichText::new(n).small().color(p.texto2));
                        });
                    }
                });
            };
            if ancho >= 720.0 {
                ui.columns(2, |col| {
                    let w = col[0].available_width().min(440.0);
                    col[0].vertical_centered(|ui| aguja::esfera(ui, p, grados, cuadra, w));
                    col[1].add_space(w * 0.2);
                    marcador(&mut col[1]);
                });
            } else {
                // en una ventana baja la esfera se encoge para que la cifra quepa debajo
                let w = ancho.min(360.0).min(ui.available_height() * 0.6).max(160.0);
                ui.vertical_centered(|ui| aguja::esfera(ui, p, grados, cuadra, w));
                marcador(ui);
            }
            ui.add_space(14.0);
            // billetes y monedas
            let bloqueado = cierre.is_some();
            let cols = ((ancho / 190.0) as usize).clamp(2, 6);
            for (tipo, titulo) in [('b', idioma.t("Banknotes", "Billetes")), ('m', idioma.t("Coins", "Monedas"))] {
                ui.label(RichText::new(titulo).small().color(p.texto2));
                let denom: Vec<i64> = logica::denominaciones(m).into_iter().filter(|d| d.0 == tipo).map(|d| d.1).collect();
                for fila in denom.chunks(cols) {
                    ui.columns(cols, |col| {
                        for (i, &v) in fila.iter().enumerate() {
                            comun::tarjeta(&mut col[i], |ui| {
                                ui.set_width(ui.available_width());
                                let k = logica::clave_denom(tipo, v);
                                let mut n = self.datos.conteo.get(&k).copied().unwrap_or(0);
                                let antes = n;
                                ui.add(egui::Label::new(cifra(&m.fmt(v), 20.0)).truncate());
                                let parcial = if n > 0 { m.fmt((n as i64).saturating_mul(v)) } else { " ".into() };
                                ui.add(egui::Label::new(RichText::new(parcial).small().color(p.texto2)).truncate());
                                ui.add_enabled_ui(!bloqueado, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let paso = |t: &str| egui::Button::new(RichText::new(t).size(18.0)).min_size(vec2(34.0, 34.0));
                                        let nombre = m.fmt(v);
                                        let menos = ui.add(paso("−"));
                                        menos.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} {nombre}", idioma.t("One less", "Uno menos de"))));
                                        if menos.clicked() {
                                            n = n.saturating_sub(1);
                                        }
                                        let mut txt = if n > 0 { n.to_string() } else { String::new() };
                                        let w = (ui.available_width() - 40.0).max(24.0);
                                        if ui.add(egui::TextEdit::singleline(&mut txt).hint_text("0").desired_width(w).align(egui::Align2::CENTER_CENTER)).changed() {
                                            n = txt.trim().parse().unwrap_or(0);
                                        }
                                        let mas = ui.add(paso("+"));
                                        mas.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} {nombre}", idioma.t("One more", "Uno más de"))));
                                        if mas.clicked() {
                                            n = n.saturating_add(1);
                                        }
                                    });
                                });
                                if n != antes {
                                    if n == 0 {
                                        self.datos.conteo.remove(&k);
                                    } else {
                                        self.datos.conteo.insert(k, n);
                                    }
                                    self.sucio = true;
                                }
                            });
                        }
                    });
                }
            }
            ui.add_space(8.0);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width().min(560.0));
                ui.label(RichText::new(idioma.t("Closing", "Cierre")).strong());
                let filas = [
                    (idioma.t("Opening float", "Apertura"), self.datos.apertura(&hoy).unwrap_or(0)),
                    (idioma.t("Cash in", "Entradas en efectivo"), self.datos.por_metodo(&hoy)[0].1),
                    (idioma.t("Cash out", "Salidas en efectivo"), -self.datos.por_metodo(&hoy)[0].2),
                    (idioma.t("Expected cash", "Efectivo esperado"), e),
                    (idioma.t("Counted", "Contado"), c),
                ];
                for (n, v) in filas {
                    ui.horizontal(|ui| {
                        ui.label(n);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(m.fmt(v)).strong()));
                    });
                }
                ui.label(RichText::new(idioma.t("Card and transfers are not in the drawer, only cash is counted.", "Tarjeta y transferencias no están en el cajón: solo se cuenta el efectivo.")).small().color(p.texto2));
                if cierre.is_none() {
                    ui.add(egui::TextEdit::singleline(&mut self.nota).hint_text(idioma.t("Note (optional)", "Nota (opcional)")).desired_width(f32::INFINITY));
                    let boton = if cuadra { idioma.t("Close the day", "Cerrar el día") } else { idioma.t("Close with a difference", "Cerrar con diferencia") };
                    if comun::boton_primario(ui, boton).clicked() {
                        let (_, h) = logica::ahora();
                        let nota = self.nota.clone();
                        match self.datos.cerrar(&hoy, &h, &nota) {
                            Ok(_) => {
                                self.nota.clear();
                                self.ok("Day closed.", "Día cerrado.");
                            }
                            Err(x) => self.fallo(x),
                        }
                    }
                } else if ui.button(idioma.t("Reopen the day", "Reabrir el día")).clicked() {
                    self.confirma = Some(Confirma::Reabrir(hoy.clone()));
                }
            });
        });
    }

    fn historial(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        if self.datos.cierres.is_empty() {
            let (a, b) = (idioma.t("0 closings yet", "Aún hay 0 cierres").to_string(), idioma.t("Count the drawer and close the day to see it here.", "Cuenta el cajón y cierra el día para verlo aquí.").to_string());
            if comun::vacio(ui, ic::CANDADO, &a, &b, idioma.t("Go to count & close", "Ir a conteo y cierre")) {
                self.vista = Vista::Cierre;
            }
            return;
        }
        ui.horizontal(|ui| {
            if ui.button(idioma.t("Export closings CSV", "Exportar cierres CSV")).clicked() {
                let c = self.datos.cierres_csv(idioma);
                self.exportar("closings.csv", "CSV", c);
            }
        });
        let lista: Vec<Cierre> = self.datos.cierres.iter().rev().cloned().collect();
        let ancha = ui.available_width() >= 700.0;
        let mut abrir: Option<String> = None;
        let this = &*self;
        let mut t = TableBuilder::new(ui).striped(true).sense(egui::Sense::click()).cell_layout(Layout::left_to_right(Align::Center)).column(Column::exact(96.0)).column(Column::remainder().at_least(90.0).clip(true)).column(Column::exact(130.0));
        if ancha {
            t = t.column(Column::exact(120.0)).column(Column::exact(120.0));
        }
        t.header(26.0, |mut h| {
            let mut c = |s: &str| {
                h.col(|ui| {
                    ui.label(RichText::new(s.to_uppercase()).small().strong().color(p.texto2));
                });
            };
            c(idioma.t("Date", "Fecha"));
            c(idioma.t("Result", "Resultado"));
            c(idioma.t("Counted", "Contado"));
            if ancha {
                c(idioma.t("In", "Entradas"));
                c(idioma.t("Out", "Salidas"));
            }
        })
        .body(|body| {
            body.rows(34.0, lista.len(), |mut row| {
                let c = &lista[row.index()];
                let (txt, col) = this.texto_dif(c.diferencia, p);
                row.col(|ui| {
                    ui.label(&c.fecha);
                });
                row.col(|ui| {
                    aguja::mini(ui, aguja::inclinacion(c.diferencia, c.esperado), col);
                    ui.add(egui::Label::new(RichText::new(txt).strong().color(col)).truncate().selectable(false));
                });
                row.col(|ui| {
                    ui.label(m.fmt(c.contado));
                });
                if ancha {
                    row.col(|ui| {
                        ui.label(RichText::new(m.fmt(c.entradas)).color(p.exito));
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(m.fmt(c.salidas)).color(p.peligro));
                    });
                }
                if row.response().clicked() {
                    abrir = Some(c.fecha.clone());
                }
            });
        });
        if let Some(f) = abrir {
            self.detalle = if self.detalle.as_deref() == Some(&f) { None } else { Some(f) };
        }
    }

    fn analisis(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        let hoy = logica::hoy();
        let mes = self.hoy[..7].to_string();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let items = vec![(self.t("Average ticket (this month)", "Ticket promedio (este mes)").to_string(), m.fmt(self.datos.ticket_promedio(&mes)), None, self.t("Sales entries", "Entradas de venta").to_string())];
            self.fila_cifras(ui, &items, p);
            ui.add_space(8.0);
            let this = &*self;
            let presup = |ui: &mut egui::Ui| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(idioma.t("Budget vs actual (this month)", "Presupuesto vs real (este mes)")).strong());
                    for r in this.datos.presupuesto(&mes) {
                        let col = match logica::banda(r.pct) {
                            Banda::Ok => p.exito,
                            Banda::Atencion => p.aviso,
                            Banda::Excedido => p.peligro,
                        };
                        ui.horizontal(|ui| {
                            ui.add(egui::Label::new(&r.nombre).truncate());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(egui::Label::new(RichText::new(format!("{} / {}", m.fmt(r.ejecutado), m.fmt(r.asignado))).small().color(p.texto2)).truncate());
                            });
                        });
                        ui.add(egui::ProgressBar::new((r.pct as f32 / 100.0).clamp(0.0, 1.0)).fill(col).desired_height(6.0));
                    }
                });
            };
            let flujo = |ui: &mut egui::Ui| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(idioma.t("7-day cash flow (receivable - payable due)", "Flujo de 7 días (por cobrar - por pagar)")).strong());
                    for (d, s) in this.datos.flujo_7(hoy) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(d.format("%a %d").to_string()).color(p.texto2));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(m.fmt(s)).strong().color(if s >= 0 { p.exito } else { p.peligro }));
                            });
                        });
                    }
                    ui.separator();
                    ui.label(RichText::new(idioma.t("Upcoming due dates", "Vencimientos próximos")).strong());
                    let mut v: Vec<(String, i64)> = this.datos.vencimientos_proximos(hoy).into_iter().map(|(c, d)| (format!("{}: {}", c.tercero, c.concepto), d)).collect();
                    v.extend(this.datos.facturas.por_vencer(hoy, this.datos.config.dias_alerta).into_iter().map(|i| {
                        let f = &this.datos.facturas.facturas[i];
                        (format!("{}: {}", f.cliente, f.numero), Datos::dias_hasta(&f.vencimiento, hoy).unwrap_or(0))
                    }));
                    v.sort_by_key(|x| x.1);
                    if v.is_empty() {
                        ui.label(RichText::new(idioma.t("Nothing due soon.", "Sin vencimientos próximos.")).color(p.texto2));
                    }
                    for (texto, d) in v {
                        ui.horizontal(|ui| {
                            ui.add(egui::Label::new(texto).truncate());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(format!("{d} d")).color(p.aviso)));
                        });
                    }
                });
            };
            if ui.available_width() >= 760.0 {
                ui.columns(2, |c| {
                    presup(&mut c[0]);
                    flujo(&mut c[1]);
                });
            } else {
                presup(ui);
                ui.add_space(8.0);
                flujo(ui);
            }
        });
    }

    fn ajustes(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let idioma = self.idioma;
        let m = self.m();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(640.0);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(idioma.t("Currency and alerts", "Moneda y alertas")).strong());
                ui.add(egui::Label::new(RichText::new(idioma.t("Amounts are stored as whole units (pesos or cents). Changing the currency changes how they are shown and typed.", "Los importes se guardan como enteros (pesos o centavos). Cambiar la moneda cambia cómo se muestran y se escriben.")).small().color(p.texto2)).wrap());
                egui::ComboBox::from_id_salt("moneda").selected_text(m.codigo()).show_ui(ui, |ui| {
                    for x in Moneda::TODAS {
                        if ui.selectable_value(&mut self.datos.moneda, x, format!("{} · {}", x.codigo(), x.fmt(123_456))).changed() {
                            self.datos.conteo.clear();
                            self.sucio = true;
                        }
                    }
                });
                let m = self.m();
                let mut v = m.plano(self.datos.config.alerta_sobregiro);
                ui.label(RichText::new(idioma.t("Low-balance alert below", "Alerta de saldo bajo por debajo de")).small().color(p.texto2));
                if ui.add(egui::TextEdit::singleline(&mut v).desired_width(140.0)).changed()
                    && let Some(x) = m.parse(&v)
                {
                    self.datos.config.alerta_sobregiro = x;
                    self.sucio = true;
                }
                ui.label(RichText::new(idioma.t("Days to warn before a due date", "Días de aviso antes del vencimiento")).small().color(p.texto2));
                let mut d = self.datos.config.dias_alerta;
                if ui.add(egui::DragValue::new(&mut d).range(0..=60)).changed() {
                    self.datos.config.dias_alerta = d;
                    self.sucio = true;
                }
                ui.label(RichText::new(idioma.t("Monthly budget per category", "Presupuesto mensual por rubro")).small().color(p.texto2));
                for r in &mut self.datos.config.rubros {
                    ui.horizontal(|ui| {
                        ui.add_sized([120.0, 24.0], egui::Label::new(&r.nombre).truncate());
                        let mut s = m.plano(r.asignado);
                        if ui.add(egui::TextEdit::singleline(&mut s).desired_width(140.0)).changed()
                            && let Some(x) = m.parse(&s)
                        {
                            r.asignado = x.max(0);
                            self.sucio = true;
                        }
                    });
                }
            });
            ui.add_space(8.0);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("CSV (Excel)").strong());
                ui.add(egui::Label::new(RichText::new(idioma.t("Importing adds rows and skips exact duplicates. Products are updated by SKU. You can also drop a .csv on the window: it goes to the section you have open.", "Al importar se agregan filas y se omiten los duplicados exactos. Los productos se actualizan por SKU. También puedes soltar un .csv en la ventana: va a la sección que tengas abierta.")).small().color(p.texto2)).wrap());
                ui.horizontal_wrapped(|ui| {
                    if ui.button(idioma.t("Export movements", "Exportar movimientos")).clicked() {
                        let c = self.datos.movimientos_csv(idioma);
                        self.exportar("movements.csv", "CSV", c);
                    }
                    if ui.button(idioma.t("Export products", "Exportar productos")).clicked() {
                        self.con_inventario(|i| {
                            let c = i.datos.productos_csv(idioma);
                            exportar(&mut i.aviso, idioma, "products.csv", "CSV", c);
                        });
                    }
                    if ui.button(idioma.t("Export invoices", "Exportar facturas")).clicked() {
                        self.con_facturas(|f| {
                            let c = f.datos.csv(idioma, f.hoy);
                            exportar(&mut f.aviso, idioma, "invoices.csv", "CSV", c);
                        });
                    }
                    if ui.button(idioma.t("Export payables", "Exportar por pagar")).clicked() {
                        let c = self.datos.cuentas_csv(idioma);
                        self.exportar("accounts.csv", "CSV", c);
                    }
                    if ui.button(idioma.t("Export closings", "Exportar cierres")).clicked() {
                        let c = self.datos.cierres_csv(idioma);
                        self.exportar("closings.csv", "CSV", c);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(idioma.t("Import movements", "Importar movimientos")).clicked() {
                        self.importar_csv(None, false);
                    }
                    if ui.button(idioma.t("Import products", "Importar productos")).clicked() {
                        self.con_inventario(|i| i.importar_csv(None));
                    }
                    if ui.button(idioma.t("Import invoices", "Importar facturas")).clicked() {
                        self.con_facturas(|f| f.importar_csv(None));
                    }
                    if ui.button(idioma.t("Import accounts", "Importar cuentas")).clicked() {
                        self.importar_csv(None, true);
                    }
                });
            });
            ui.add_space(8.0);
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(idioma.t("Backup", "Copia de seguridad")).strong());
                ui.add(egui::Label::new(RichText::new(idioma.t("One JSON with everything. Attached files stay in the attachments folder. A backup or datos.json from Acopio or Facturalo only replaces the inventory or the invoices.", "Un solo JSON con todo. Los archivos adjuntos quedan en la carpeta de adjuntos. Una copia o el datos.json de Acopio o de Facturalo reemplaza solo el inventario o solo las facturas.")).small().color(p.texto2)).wrap());
                ui.horizontal_wrapped(|ui| {
                    if ui.button(idioma.t("Export backup", "Exportar copia")).clicked() {
                        match serde_json::to_string_pretty(&self.datos) {
                            Ok(s) => self.exportar("fiel-backup.json", "JSON", s),
                            Err(e) => self.aviso.error(e.to_string()),
                        }
                    }
                    if ui.button(idioma.t("Import backup", "Importar copia")).clicked() {
                        self.importar_copia();
                    }
                });
                ui.add(egui::Label::new(RichText::new(format!("{} {}", idioma.t("Data folder:", "Carpeta de datos:"), comun::ruta_datos(MARCA.id, ARCHIVO).display())).small().color(p.texto2)).wrap());
            });
        });
    }

    fn modales(&mut self, ctx: &egui::Context, p: &Paleta) {
        let idioma = self.idioma;
        let m = self.m();
        // Abono
        if self.abono.is_some() {
            let mut decision = None;
            let cuenta = self.abono.as_ref().and_then(|a| self.datos.cuentas.iter().find(|c| c.id == a.id)).cloned();
            egui::Modal::new(egui::Id::unique("abono")).show(ctx, |ui| {
                ui.set_width(340.0);
                if let (Some(c), Some(a)) = (&cuenta, self.abono.as_mut()) {
                    ui.heading(idioma.t("Record a payment", "Registrar un pago"));
                    ui.label(format!("{} · {} {}", c.tercero, idioma.t("balance", "saldo"), m.fmt(c.saldo())));
                    ui.label(RichText::new(idioma.t("Amount (partial payments allowed)", "Monto (se permiten abonos parciales)")).small().color(p.texto2));
                    let r = ui.add(egui::TextEdit::singleline(&mut a.monto).desired_width(f32::INFINITY));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        decision = Some(true);
                    }
                    ui.checkbox(&mut a.en_caja, idioma.t("Also record it in today's register", "Anotarlo también en la caja de hoy"));
                    if a.en_caja {
                        ui.horizontal_wrapped(|ui| {
                            for mt in Metodo::TODOS {
                                ui.selectable_value(&mut a.metodo, mt, mt.nombre(idioma));
                            }
                        });
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button(idioma.t("Cancel", "Cancelar")).clicked() {
                        decision = Some(false);
                    }
                    if comun::boton_primario(ui, idioma.t("Save", "Guardar")).clicked() {
                        decision = Some(true);
                    }
                });
            });
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                decision = Some(false);
            }
            match decision {
                Some(true) => {
                    if let Some(a) = self.abono.take() {
                        match m.parse(&a.monto) {
                            None => {
                                self.fallo(E::Monto);
                                self.abono = Some(a);
                            }
                            Some(v) => match self.datos.abonar(a.id, v, a.en_caja.then_some(a.metodo), logica::ahora()) {
                                Ok(r) => {
                                    self.sucio = true;
                                    let msg = if r.saldo == 0 { idioma.t("Settled.", "Saldada.") } else { idioma.t("Partial payment saved.", "Abono guardado.") };
                                    self.aviso.ok(msg.to_string());
                                }
                                Err(x) => {
                                    self.fallo(x);
                                    self.abono = Some(a);
                                }
                            },
                        }
                    }
                }
                Some(false) => self.abono = None,
                None => {}
            }
            return;
        }
        let Some(c) = &self.confirma else { return };
        let (titulo, texto, boton, peligro) = match c {
            Confirma::Copia(d) => (
                idioma.t("Restore this backup?", "¿Restaurar esta copia?").to_string(),
                format!(
                    "{} {} {}, {} {}, {} {}, {} {}. {}",
                    idioma.t("You will have", "Quedarán"),
                    d.movimientos.len(), idioma.t("movements", "movimientos"),
                    d.cierres.len(), idioma.t("closings", "cierres"),
                    d.inventario.productos.len(), idioma.t("products", "productos"),
                    d.facturas.facturas.len(), idioma.t("invoices", "facturas"),
                    idioma.t("What the backup does not include stays as it is.", "Lo que la copia no trae se queda como está.")
                ),
                idioma.t("Replace", "Reemplazar"),
                true,
            ),
            Confirma::Movs(_) => (idioma.t("Import movements?", "¿Importar movimientos?").to_string(), idioma.t("New rows are added; exact duplicates are skipped.", "Se agregan las filas nuevas; los duplicados exactos se omiten.").to_string(), idioma.t("Import", "Importar"), false),
            Confirma::Cuentas(_) => (idioma.t("Import accounts?", "¿Importar cuentas?").to_string(), idioma.t("New rows are added; exact duplicates are skipped.", "Se agregan las filas nuevas; los duplicados exactos se omiten.").to_string(), idioma.t("Import", "Importar"), false),
            Confirma::Reabrir(f) => (idioma.t("Reopen this day?", "¿Reabrir este día?").to_string(), format!("{f}: {}", idioma.t("the closing is removed so you can edit the day and close it again.", "se quita el cierre para que puedas editar el día y cerrarlo de nuevo.")), idioma.t("Reopen", "Reabrir"), false),
            Confirma::BorrarMov(_) => (idioma.t("Delete this movement?", "¿Eliminar este movimiento?").to_string(), idioma.t("It is removed from today's register.", "Se quita de la caja de hoy.").to_string(), idioma.t("Delete", "Eliminar"), true),
        };
        let mut decision = None;
        egui::Modal::new(egui::Id::unique("confirmar")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.heading(titulo);
            ui.add(egui::Label::new(texto).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(idioma.t("Cancel", "Cancelar")).clicked() {
                    decision = Some(false);
                }
                let b = if peligro { ui.add(egui::Button::new(RichText::new(boton).color(p.peligro))) } else { comun::boton_primario(ui, boton) };
                if b.clicked() {
                    decision = Some(true);
                }
            });
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            decision = Some(false);
        }
        match (decision, self.confirma.take()) {
            (Some(true), Some(Confirma::Copia(d))) => {
                let actual = self.idioma;
                self.datos = *d;
                self.inventario.cerrar_lateral();
                self.facturas.cerrar_lateral();
                facturas::traer_adjuntos(&self.datos.facturas);
                self.idioma = self.datos.idioma.unwrap_or(actual);
                self.datos.idioma = Some(self.idioma);
                self.ok("Backup restored.", "Copia restaurada.");
            }
            (Some(true), Some(Confirma::Movs(s))) => match self.datos.importar_movimientos(&s) {
                Ok((n, o)) => self.resumen_import(n, o),
                Err(_) => self.aviso.error(idioma.t("The CSV needs at least Date and Amount columns.", "El CSV necesita al menos las columnas Fecha y Monto.").to_string()),
            },
            (Some(true), Some(Confirma::Cuentas(s))) => match self.datos.importar_cuentas(&s) {
                Ok((n, o)) => self.resumen_import(n, o),
                Err(_) => self.aviso.error(idioma.t("The CSV needs Side, Party, Amount and Due columns.", "El CSV necesita las columnas Lado, Tercero, Monto y Vencimiento.").to_string()),
            },
            (Some(true), Some(Confirma::Reabrir(f))) => {
                self.datos.reabrir(&f);
                self.ok("Day reopened.", "Día reabierto.");
            }
            (Some(true), Some(Confirma::BorrarMov(id))) => match self.datos.eliminar_mov(id) {
                Ok(()) => self.ok("Movement deleted.", "Movimiento eliminado."),
                Err(x) => self.fallo(x),
            },
            (None, c) => self.confirma = c,
            _ => {}
        }
    }

    fn resumen_import(&mut self, n: usize, o: usize) {
        self.sucio = true;
        let m = format!("{}: {n} {}, {o} {}", self.t("Imported", "Importado"), self.t("new", "nuevos"), self.t("skipped", "omitidos"));
        self.aviso.ok(m);
    }

    fn central(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        egui::CentralPanel::default().show(ui, |ui| match self.vista {
            Vista::Caja => self.caja(ui, p),
            Vista::Inventario | Vista::Facturas => {}
            Vista::Cuentas => self.cuentas(ui, p),
            Vista::Cierre => self.conteo(ui, p),
            Vista::Historial => self.historial(ui, p),
            Vista::Analisis => self.analisis(ui, p),
            Vista::Ajustes => self.ajustes(ui, p),
        });
    }

    fn detalle_cierre(&mut self, ctx: &egui::Context, p: &Paleta) {
        let Some(f) = self.detalle.clone() else { return };
        let Some(c) = self.datos.cierre(&f).cloned() else {
            self.detalle = None;
            return;
        };
        let (m, idioma) = (self.m(), self.idioma);
        let mut cerrar = false;
        let mut reabrir = false;
        egui::Window::new(format!("{} {}", idioma.t("Closing", "Cierre"), c.fecha)).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).default_width(340.0).show(ctx, |ui| {
            ui.set_max_width(340.0);
            let filas = [
                (idioma.t("Opening float", "Apertura"), c.base),
                (idioma.t("Total in", "Entradas"), c.entradas),
                (idioma.t("Total out", "Salidas"), c.salidas),
                (idioma.t("Expected cash", "Efectivo esperado"), c.esperado),
                (idioma.t("Counted cash", "Efectivo contado"), c.contado),
            ];
            for (n, v) in filas {
                ui.horizontal(|ui| {
                    ui.label(n);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(m.fmt(v)).strong()));
                });
            }
            for (mt, v) in &c.por_metodo {
                if *v != 0 {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} ({})", mt.nombre(idioma), idioma.t("net", "neto"))).small().color(p.texto2));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(m.fmt(*v)).small()));
                    });
                }
            }
            let (txt, col) = self.texto_dif(c.diferencia, p);
            ui.label(RichText::new(txt).size(18.0).strong().color(col));
            if !c.nota.is_empty() {
                ui.add(egui::Label::new(RichText::new(&c.nota).italics()).wrap());
            }
            ui.horizontal(|ui| {
                if ui.button(idioma.t("Close", "Cerrar")).clicked() {
                    cerrar = true;
                }
                if ui.button(idioma.t("Reopen day", "Reabrir día")).clicked() {
                    reabrir = true;
                }
            });
        });
        if cerrar {
            self.detalle = None;
        }
        if reabrir {
            self.detalle = None;
            self.confirma = Some(Confirma::Reabrir(f));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = Paleta::actual(&ctx);
        if self.hoy != logica::fecha_str(logica::hoy()) && !comun::captura_activa() {
            self.hoy = logica::fecha_str(logica::hoy());
        }
        let seccion = matches!(self.vista, Vista::Inventario | Vista::Facturas); // tienen su propio Ctrl+N
        if !seccion && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::N)) {
            self.vista = Vista::Caja;
        }
        let soltado = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(ruta) = soltado {
            let csv = ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("csv"));
            match self.vista {
                Vista::Facturas => self.con_facturas(|f| f.soltar(ruta)),
                Vista::Inventario if csv => self.con_inventario(|i| i.importar_csv(Some(ruta))),
                _ if csv => self.importar_csv(Some(ruta), false),
                _ => {}
            }
        }
        self.barra(ui, &p);
        egui::Panel::bottom("estado").show(ui, |ui| {
            ui.horizontal(|ui| {
                self.aviso.mostrar(ui);
                let n = format!("{} · {}", self.hoy, self.datos.moneda.codigo());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(n).small().color(p.texto2)));
            });
        });
        match self.vista {
            Vista::Inventario => self.con_inventario(|i| i.ui(ui, &p)),
            Vista::Facturas => self.con_facturas(|f| f.ui(ui, &p)),
            _ => self.central(ui, &p),
        }
        self.con_inventario(|i| i.modal(&ctx, &p));
        self.con_facturas(|f| f.modal(&ctx, &p));
        self.detalle_cierre(&ctx, &p);
        self.modales(&ctx, &p);
        if self.sucio {
            self.sucio = false;
            if let Err(e) = comun::guardar(MARCA.id, ARCHIVO, &self.datos) {
                let m = format!("{}: {e}", self.t("Could not save data", "No se pudieron guardar los datos"));
                self.aviso.error(m);
            }
        }
    }
}

/// Cifra en Wix Madefor Display 800.
fn cifra(t: &str, tam: f32) -> RichText {
    RichText::new(t).size(tam).family(egui::FontFamily::Name("cifra".into()))
}

fn main() -> eframe::Result {
    comun::ejecutar(MARCA, |cc| App::new(&cc.egui_ctx))
}
