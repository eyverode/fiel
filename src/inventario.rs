//! Inventario con kardex, alertas de stock bajo y lector de códigos de barras (antes, la app Acopio).
//! La ventana principal le presta los datos y el aviso mientras lo muestra (ver `App::con_inventario`).

pub mod logica;

use crate::dinero::Moneda;
use crate::logica::{ACaja, Metodo};
use crate::{exportar, leer_texto};
use comun::{egui, ic, icono, Aviso, Idioma, Paleta};
use egui::{Align, Color32, CornerRadius, Key, Layout, Margin, RichText, Sense, vec2};
use egui_extras::{Column, TableBuilder};
use logica::{estado, Datos, ErrMov, ErrProd, Estado, FiltroEstado, Movimiento, Producto, Tipo};

#[derive(PartialEq, Clone, Copy)]
enum Vista {
    Panel,
    Productos,
    Movimientos,
}

#[derive(PartialEq, Clone, Copy)]
enum Lateral {
    Nada,
    Nuevo,
    Producto(u64),
}

#[derive(Default, Clone)]
struct Form {
    sku: String,
    nombre: String,
    categoria: String,
    costo: String,
    precio: String,
    minimo: String,
    stock: String,
}

#[derive(Default)]
struct FormMov {
    tipo: Tipo,
    cantidad: String,
    motivo: String,
    en_caja: bool,
    metodo: Metodo,
}

enum Confirma {
    Borrar(u64),
    Csv(String),
}

pub struct Inventario {
    pub datos: Datos,
    pub idioma: Idioma,
    vista: Vista,
    lateral: Lateral,
    form: Form,
    mov: FormMov,
    busqueda: String,
    cat: String,
    est: FiltroEstado,
    mov_busqueda: String,
    mov_tipo: Option<Tipo>,
    foco_busqueda: bool,
    foco_cantidad: bool,
    confirma: Option<Confirma>,
    pub aviso: Aviso,
    pub sucio: bool,
    /// Venta o compra que también debe quedar en la caja de hoy.
    pub a_caja: Option<ACaja>,
}

impl Inventario {
    pub fn new() -> Self {
        Self {
            datos: Datos::default(),
            idioma: Idioma::En,
            vista: Vista::Panel,
            lateral: Lateral::Nada,
            form: Form::default(),
            mov: FormMov::default(),
            busqueda: String::new(),
            cat: String::new(),
            est: FiltroEstado::Todos,
            mov_busqueda: String::new(),
            mov_tipo: None,
            foco_busqueda: false,
            foco_cantidad: false,
            confirma: None,
            aviso: Aviso::default(),
            sucio: false,
            a_caja: None,
        }
    }

    /// Pantalla pedida en modo captura.
    pub fn captura(&mut self, vista: &str) {
        match vista {
            "productos" => self.vista = Vista::Productos,
            "producto" => {
                self.vista = Vista::Productos;
                if let Some(id) = self.datos.por_sku("7701002").map(|p| p.id) {
                    self.abrir(id);
                    self.mov = FormMov { tipo: Tipo::Salida, cantidad: "2".into(), en_caja: true, ..Default::default() };
                }
            }
            "movimientos" => self.vista = Vista::Movimientos,
            _ => {}
        }
    }

    /// Los datos se reemplazaron (copia restaurada): no dejar abierto un producto que ya no existe.
    pub fn cerrar_lateral(&mut self) {
        self.lateral = Lateral::Nada;
    }

    fn t<'a>(&self, en: &'a str, es: &'a str) -> &'a str {
        self.idioma.t(en, es)
    }

    fn m(&self) -> Moneda {
        self.datos.moneda
    }

    fn abrir(&mut self, id: u64) {
        if let Some(p) = self.datos.producto(id) {
            let m = self.datos.moneda;
            self.form = Form { sku: p.sku.clone(), nombre: p.nombre.clone(), categoria: p.categoria.clone(), costo: m.plano(p.costo), precio: m.plano(p.precio), minimo: p.minimo.to_string(), stock: String::new() };
            self.mov = FormMov::default();
            self.lateral = Lateral::Producto(id);
        }
    }

    fn nuevo(&mut self, sku: &str) {
        self.vista = Vista::Productos;
        self.form = Form { sku: sku.into(), costo: "0".into(), precio: "0".into(), minimo: "0".into(), stock: "0".into(), ..Default::default() };
        self.lateral = Lateral::Nuevo;
    }

    fn err_prod(&self, e: ErrProd) -> String {
        match e {
            ErrProd::NombreVacio => self.t("Enter a name.", "Escribe un nombre."),
            ErrProd::SkuVacio => self.t("Enter a SKU or barcode.", "Escribe un SKU o código de barras."),
            ErrProd::SkuRepetido => self.t("Another product already uses that SKU.", "Otro producto ya usa ese SKU."),
            ErrProd::Negativo => self.t("Numbers cannot be negative.", "Los números no pueden ser negativos."),
            ErrProd::NoExiste => self.t("That product no longer exists.", "Ese producto ya no existe."),
        }
        .to_string()
    }

    fn leer_form(&self) -> Result<Producto, String> {
        let m = self.m();
        let f = &self.form;
        let bad = |s: &str| format!("{} «{}»", self.t("Not a valid number:", "Número no válido:"), s);
        let costo = m.parse(&f.costo).ok_or_else(|| bad(&f.costo))?;
        let precio = m.parse(&f.precio).ok_or_else(|| bad(&f.precio))?;
        let ent = |s: &str| if s.trim().is_empty() { Some(0) } else { s.trim().parse::<i64>().ok() };
        let minimo = ent(&f.minimo).ok_or_else(|| bad(&f.minimo))?;
        let stock = ent(&f.stock).ok_or_else(|| bad(&f.stock))?;
        Ok(Producto { id: 0, sku: f.sku.clone(), nombre: f.nombre.clone(), categoria: f.categoria.clone(), costo, precio, stock, minimo })
    }

    fn guardar_form(&mut self) {
        let p = match self.leer_form() {
            Ok(p) => p,
            Err(e) => return self.aviso.error(e),
        };
        let r = match self.lateral {
            Lateral::Nuevo => self.datos.crear(p, logica::ahora()).map(Some),
            Lateral::Producto(id) => self.datos.editar(id, p).map(|_| None),
            Lateral::Nada => return,
        };
        match r {
            Ok(id) => {
                self.sucio = true;
                self.aviso.ok(self.t("Saved.", "Guardado.").to_string());
                if let Some(id) = id {
                    self.abrir(id);
                }
            }
            Err(e) => {
                let m = self.err_prod(e);
                self.aviso.error(m)
            }
        }
    }

    fn registrar(&mut self, id: u64) {
        let Ok(q) = self.mov.cantidad.trim().parse::<i64>() else {
            let m = self.t("Enter a whole number of units.", "Escribe un número entero de unidades.").to_string();
            return self.aviso.error(m);
        };
        let motivo = self.mov.motivo.clone();
        match self.datos.mover(id, self.mov.tipo, q, &motivo, logica::ahora()) {
            Ok(()) => {
                if self.mov.en_caja {
                    self.a_caja = self.datos.para_caja(id, self.mov.tipo, q, self.mov.metodo);
                }
                self.sucio = true;
                self.mov.cantidad.clear();
                self.mov.motivo.clear();
                self.aviso.ok(self.t("Movement recorded.", "Movimiento registrado.").to_string());
                self.foco_busqueda = true;
            }
            Err(ErrMov::StockInsuficiente { disponible }) => {
                let m = format!("{} {}", self.t("Not enough stock. Available:", "No hay stock suficiente. Disponible:"), disponible);
                self.aviso.error(m)
            }
            Err(ErrMov::CantidadInvalida) => {
                let m = self.t("Invalid quantity (adjusting to the same count changes nothing).", "Cantidad no válida (ajustar al mismo conteo no cambia nada).").to_string();
                self.aviso.error(m)
            }
            Err(ErrMov::NoExiste) => {
                let m = self.t("That product no longer exists.", "Ese producto ya no existe.").to_string();
                self.aviso.error(m)
            }
        }
    }

    /// Enter en la búsqueda: un lector de barras escribe el código y pulsa Enter.
    fn escaneado(&mut self) {
        let codigo = self.busqueda.trim().to_string();
        if codigo.is_empty() {
            return;
        }
        if let Some(id) = self.datos.por_sku(&codigo).map(|p| p.id) {
            self.busqueda.clear();
            self.abrir(id);
            self.foco_cantidad = true;
        } else if self.datos.filtrar(&codigo, "", FiltroEstado::Todos).is_empty() {
            self.busqueda.clear();
            self.nuevo(&codigo);
            let m = self.t("No product with that code yet: fill in the details to add it.", "Aún no hay un producto con ese código: completa los datos para agregarlo.").to_string();
            self.aviso.ok(m);
        }
    }

    pub fn importar_csv(&mut self, ruta: Option<std::path::PathBuf>) {
        let Some(ruta) = ruta.or_else(|| rfd::FileDialog::new().add_filter("CSV", &["csv", "txt"]).pick_file()) else { return };
        match leer_texto(&ruta) {
            Ok(s) => self.confirma = Some(Confirma::Csv(s)),
            Err(e) => {
                let m = format!("{}: {e}", self.t("Could not read the file", "No se pudo leer el archivo"));
                self.aviso.error(m)
            }
        }
    }

    // ---- Interfaz ----

    fn pestanas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let items = [(Vista::Panel, self.t("Dashboard", "Panel")), (Vista::Productos, self.t("Products", "Productos")), (Vista::Movimientos, self.t("Movements", "Movimientos"))];
            for (v, n) in items {
                if ui.selectable_label(self.vista == v, n).clicked() {
                    self.vista = v;
                    self.foco_busqueda = v == Vista::Productos;
                }
            }
        });
        ui.add_space(4.0);
    }

    fn chip(&self, ui: &mut egui::Ui, texto: &str, c: Color32) {
        egui::Frame::new().fill(c.gamma_multiply(0.16)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(texto).small().strong().color(c)).selectable(false));
        });
    }

    fn color_estado(p: &Paleta, e: Estado) -> Color32 {
        match e {
            Estado::Ok => p.exito,
            Estado::Bajo => p.aviso,
            Estado::Agotado => p.peligro,
        }
    }

    fn nombre_estado(&self, e: Estado) -> &'static str {
        match e {
            Estado::Ok => self.t("In stock", "En stock"),
            Estado::Bajo => self.t("Low", "Bajo"),
            Estado::Agotado => self.t("Out", "Agotado"),
        }
    }

    fn nombre_tipo(&self, t: Tipo) -> &'static str {
        match t {
            Tipo::Entrada => self.t("In", "Entrada"),
            Tipo::Salida => self.t("Out", "Salida"),
            Tipo::Ajuste => self.t("Adjust", "Ajuste"),
        }
    }

    fn color_tipo(p: &Paleta, t: Tipo) -> Color32 {
        match t {
            Tipo::Entrada => p.exito,
            Tipo::Salida => p.peligro,
            Tipo::Ajuste => p.acento,
        }
    }

    fn color_delta(p: &Paleta, d: i64) -> Color32 {
        if d >= 0 { p.exito } else { p.peligro }
    }

    fn panel(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        if self.datos.productos.is_empty() && self.datos.movimientos.is_empty() {
            let (a, b) = (self.t("Add your first product", "Agrega tu primer producto").to_string(), self.t("Or load sample data", "O carga datos de ejemplo").to_string());
            let titulo = self.t("Your inventory is empty", "Tu inventario está vacío").to_string();
            let texto = self.t("Add products, then record entries and exits to keep stock in sync.", "Agrega productos y registra entradas y salidas para mantener el stock al día.").to_string();
            if comun::vacio(ui, ic::CARPETA, &titulo, &texto, &a) {
                self.nuevo("");
            }
            ui.vertical_centered(|ui| {
                if ui.button(b).clicked() {
                    self.datos = Datos { moneda: self.datos.moneda, idioma: self.datos.idioma, ..Datos::ejemplo(idioma) };
                    self.sucio = true;
                }
            });
            return;
        }
        let hoy = logica::hoy();
        let bajos: Vec<Producto> = self.datos.bajo_minimo().into_iter().cloned().collect();
        let tarjetas = [
            (self.t("Inventory value (cost)", "Valor del inventario (costo)").to_string(), m.fmt(self.datos.valor_inventario()), format!("{} {}", self.t("At retail:", "A precio de venta:"), m.fmt(self.datos.valor_venta()))),
            (self.t("Products", "Productos").to_string(), self.datos.productos.len().to_string(), format!("{} {}", self.datos.categorias().len(), self.t("categories", "categorías"))),
            (self.t("Below minimum", "Bajo el mínimo").to_string(), bajos.len().to_string(), self.t("Low or out of stock", "Con stock bajo o agotado").to_string()),
            (self.t("Movements today", "Movimientos de hoy").to_string(), self.datos.movimientos_del_dia(&hoy).to_string(), hoy.clone()),
        ];
        let mut abrir = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let ancho = ui.available_width();
            let cols = ((ancho + 12.0) / 232.0).floor().clamp(1.0, 4.0) as usize;
            for fila in tarjetas.chunks(cols) {
                ui.columns(cols, |c| {
                    for (i, (titulo, valor, nota)) in fila.iter().enumerate() {
                        comun::tarjeta(&mut c[i], |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(egui::Label::new(RichText::new(titulo).small().color(p.texto2)).truncate());
                            ui.add(egui::Label::new(RichText::new(valor).size(24.0).strong()).truncate());
                            ui.add(egui::Label::new(RichText::new(nota).small().color(p.texto2)).truncate());
                        });
                    }
                });
                ui.add_space(4.0);
            }
            ui.add_space(12.0);
            let doble = ancho >= 760.0;
            let this = &*self;
            let alertas = |ui: &mut egui::Ui, abrir: &mut Option<u64>| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(this.t("Restock alerts", "Alertas de stock bajo")).strong());
                    if bajos.is_empty() {
                        ui.label(RichText::new(this.t("Everything is above its minimum.", "Todo está por encima de su mínimo.")).color(p.texto2));
                    }
                    for b in bajos.iter().take(8) {
                        let e = estado(b);
                        ui.horizontal(|ui| {
                            this.chip(ui, this.nombre_estado(e), Self::color_estado(p, e));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{} / {}", b.stock, b.minimo)).color(p.texto2));
                                let r = ui.add(egui::Label::new(&b.nombre).truncate().sense(Sense::click()));
                                if r.clicked() {
                                    *abrir = Some(b.id);
                                }
                            });
                        });
                    }
                });
            };
            let recientes = |ui: &mut egui::Ui| {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(this.t("Recent movements", "Movimientos recientes")).strong());
                    for mv in this.datos.movimientos.iter().rev().take(8) {
                        let nombre = this.datos.producto(mv.producto).map(|p| p.nombre.as_str()).unwrap_or("?");
                        ui.horizontal(|ui| {
                            this.chip(ui, this.nombre_tipo(mv.tipo), Self::color_tipo(p, mv.tipo));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{:+}", mv.delta)).strong().color(Self::color_delta(p, mv.delta)));
                                ui.add(egui::Label::new(nombre).truncate());
                            });
                        });
                    }
                    if this.datos.movimientos.is_empty() {
                        ui.label(RichText::new(this.t("No movements yet.", "Aún no hay movimientos.")).color(p.texto2));
                    }
                });
            };
            if doble {
                ui.columns(2, |c| {
                    alertas(&mut c[0], &mut abrir);
                    recientes(&mut c[1]);
                });
            } else {
                alertas(ui, &mut abrir);
                ui.add_space(12.0);
                recientes(ui);
            }
        });
        if let Some(id) = abrir {
            self.vista = Vista::Productos;
            self.abrir(id);
        }
    }

    fn productos(&mut self, ui: &mut egui::Ui, p: &Paleta, ancho_total: f32) {
        let m = self.m();
        ui.horizontal_wrapped(|ui| {
            ui.label(icono(ic::BUSCAR, 16.0).color(p.texto2));
            let hint = self.t("Search or scan…", "Buscar o escanear…");
            let r = ui.add(egui::TextEdit::singleline(&mut self.busqueda).id_salt("busqueda").hint_text(hint).desired_width(210.0));
            if self.foco_busqueda {
                r.request_focus();
                self.foco_busqueda = false;
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                self.escaneado();
                if self.lateral == Lateral::Nada {
                    r.request_focus();
                }
            }
            let cats = self.datos.categorias();
            let todas = self.t("All categories", "Todas las categorías").to_string();
            egui::ComboBox::from_id_salt("cat").selected_text(if self.cat.is_empty() { todas.clone() } else { self.cat.clone() }).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.cat, String::new(), todas);
                for c in cats {
                    ui.selectable_value(&mut self.cat, c.clone(), c);
                }
            });
            let nombres = [(FiltroEstado::Todos, self.t("Any status", "Cualquier estado")), (FiltroEstado::Bajo, self.t("Low stock", "Stock bajo")), (FiltroEstado::Agotado, self.t("Out of stock", "Agotado"))];
            egui::ComboBox::from_id_salt("est").selected_text(nombres.iter().find(|(e, _)| *e == self.est).map(|x| x.1).unwrap_or("")).show_ui(ui, |ui| {
                for (e, n) in nombres {
                    ui.selectable_value(&mut self.est, e, n);
                }
            });
            let etiqueta = self.t("New product", "Nuevo producto");
            let pulsado = if self.lateral == Lateral::Nada { comun::boton_primario(ui, etiqueta).clicked() } else { ui.button(etiqueta).clicked() };
            if pulsado {
                self.nuevo("");
            }
        });
        ui.add_space(4.0);
        if self.datos.productos.is_empty() {
            let (t1, t2, a) = (self.t("No products yet", "Aún no hay productos").to_string(), self.t("Add one, or import a CSV from Settings.", "Agrega uno o importa un CSV desde Ajustes.").to_string(), self.t("Add product", "Agregar producto").to_string());
            if comun::vacio(ui, ic::CARPETA, &t1, &t2, &a) {
                self.nuevo("");
            }
            return;
        }
        let idx = self.datos.filtrar(&self.busqueda, &self.cat, self.est);
        if idx.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(self.t("No product matches your search.", "Ningún producto coincide con tu búsqueda.")).color(p.texto2));
                ui.label(RichText::new(self.t("Press Enter to add it as a new product.", "Pulsa Enter para agregarlo como producto nuevo.")).small().color(p.texto2));
            });
            return;
        }
        let ancho_central = ancho_total - if self.lateral != Lateral::Nada && ancho_total >= 900.0 { 400.0 } else { 0.0 };
        let ancha = ancho_central >= 760.0;
        let sel = if let Lateral::Producto(id) = self.lateral { Some(id) } else { None };
        let mut clic = None;
        let this = &*self;
        let datos = &this.datos;
        let idioma = this.idioma;
        let mut t = TableBuilder::new(ui)
            .striped(true)
            .sense(Sense::click())
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(96.0))
            .column(Column::remainder().at_least(110.0).clip(true))
            .column(Column::exact(120.0));
        if ancha {
            t = t.column(Column::exact(130.0).clip(true)).column(Column::exact(110.0));
        }
        t = t.column(Column::exact(80.0));
        t.header(26.0, |mut h| {
            let mut c = |s: &str| {
                h.col(|ui| {
                    ui.label(RichText::new(s.to_uppercase()).small().strong().color(p.texto2));
                });
            };
            c("SKU");
            c(idioma.t("Product", "Producto"));
            c(idioma.t("Stock", "Stock"));
            if ancha {
                c(idioma.t("Category", "Categoría"));
                c(idioma.t("Price", "Precio"));
            }
            c(idioma.t("Status", "Estado"));
        })
        .body(|body| {
            body.rows(36.0, idx.len(), |mut row| {
                let pr = &datos.productos[idx[row.index()]];
                row.set_selected(sel == Some(pr.id));
                let e = estado(pr);
                let col = Self::color_estado(p, e);
                row.col(|ui| {
                    ui.add(egui::Label::new(RichText::new(&pr.sku).monospace().color(p.texto2)).truncate().selectable(false));
                });
                row.col(|ui| {
                    ui.add(egui::Label::new(&pr.nombre).truncate().selectable(false));
                });
                row.col(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(44.0, 5.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(3), p.tenue());
                    let f = if pr.minimo > 0 { (pr.stock as f32 / (pr.minimo as f32 * 2.5)).clamp(0.0, 1.0) } else if pr.stock > 0 { 1.0 } else { 0.0 };
                    let mut r2 = r;
                    r2.set_width(r.width() * f);
                    ui.painter().rect_filled(r2, CornerRadius::same(3), col);
                    ui.label(RichText::new(pr.stock.to_string()).color(if e == Estado::Ok { p.texto } else { col }).strong());
                });
                if ancha {
                    row.col(|ui| {
                        ui.add(egui::Label::new(RichText::new(&pr.categoria).color(p.texto2)).truncate().selectable(false));
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(m.fmt(pr.precio)).truncate().selectable(false));
                    });
                }
                row.col(|ui| this.chip(ui, this.nombre_estado(e), col));
                if row.response().clicked() {
                    clic = Some(pr.id);
                }
            });
        });
        if let Some(id) = clic {
            self.abrir(id);
        }
    }

    fn campo(ui: &mut egui::Ui, p: &Paleta, etiqueta: &str, v: &mut String) -> egui::Response {
        ui.label(RichText::new(etiqueta).small().color(p.texto2));
        ui.add(egui::TextEdit::singleline(v).desired_width(f32::INFINITY))
    }

    fn detalle(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let m = self.m();
        let idioma = self.idioma;
        let id = if let Lateral::Producto(id) = self.lateral { Some(id) } else { None };
        let prod = id.and_then(|i| self.datos.producto(i)).cloned();
        let kardex: Vec<Movimiento> = id.map(|i| self.datos.kardex(i).into_iter().cloned().collect()).unwrap_or_default();
        let cats = self.datos.categorias();
        let (mut cerrar, mut guardar, mut registrar, mut borrar) = (false, false, false, false);
        let mut foco_cantidad = self.foco_cantidad;
        let t = |a, b| idioma.t(a, b);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                let titulo = match &prod {
                    Some(pr) => pr.nombre.clone(),
                    None => t("New product", "Nuevo producto").to_string(),
                };
                let w = (ui.available_width() - 44.0).max(40.0);
                ui.allocate_ui_with_layout(vec2(w, 30.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(titulo).heading()).truncate());
                });
                if ui.button(icono(ic::CERRAR, 16.0)).on_hover_text(t("Close (Esc)", "Cerrar (Esc)")).clicked() {
                    cerrar = true;
                }
            });
            if let Some(pr) = &prod {
                let e = estado(pr);
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(pr.stock.to_string()).size(32.0).strong().color(Self::color_estado(p, e)));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(t("units in stock", "unidades en stock")).small().color(p.texto2));
                            self.chip(ui, self.nombre_estado(e), Self::color_estado(p, e));
                        });
                    });
                    ui.label(RichText::new(format!("{} {}", t("Value at cost:", "Valor a costo:"), m.fmt(pr.costo.saturating_mul(pr.stock.max(0))))).small().color(p.texto2));
                });
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(t("Record movement", "Registrar movimiento")).strong());
                    ui.horizontal(|ui| {
                        for tp in [Tipo::Entrada, Tipo::Salida, Tipo::Ajuste] {
                            let n = self.nombre_tipo(tp);
                            ui.selectable_value(&mut self.mov.tipo, tp, n);
                        }
                    });
                    let et = if self.mov.tipo == Tipo::Ajuste { t("New counted quantity", "Nueva cantidad contada") } else { t("Quantity", "Cantidad") };
                    ui.label(RichText::new(et).small().color(p.texto2));
                    let r = ui.add(egui::TextEdit::singleline(&mut self.mov.cantidad).id_salt("cantidad").desired_width(f32::INFINITY));
                    if foco_cantidad {
                        r.request_focus();
                        foco_cantidad = false;
                    }
                    let enter_cant = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    let r2 = Self::campo(ui, p, t("Reason (optional)", "Motivo (opcional)"), &mut self.mov.motivo);
                    let enter_motivo = r2.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    // Solo ventas y compras con importe: un ajuste no mueve dinero.
                    let q = self.mov.cantidad.trim().parse().unwrap_or(0);
                    if let Some(a) = self.datos.para_caja(pr.id, self.mov.tipo, q, self.mov.metodo) {
                        ui.checkbox(&mut self.mov.en_caja, format!("{} ({}{})", t("Also in today's register", "También en la caja de hoy"), if a.entrada { "+" } else { "-" }, m.fmt(a.monto)));
                        if self.mov.en_caja {
                            ui.horizontal_wrapped(|ui| {
                                for mt in Metodo::TODOS {
                                    ui.selectable_value(&mut self.mov.metodo, mt, mt.nombre(idioma));
                                }
                            });
                        }
                    }
                    if comun::boton_primario(ui, t("Record", "Registrar")).clicked() || enter_cant || enter_motivo {
                        registrar = true;
                    }
                });
            }
            comun::tarjeta(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(t("Product details", "Datos del producto")).strong());
                Self::campo(ui, p, t("SKU / barcode", "SKU / código de barras"), &mut self.form.sku);
                Self::campo(ui, p, t("Name", "Nombre"), &mut self.form.nombre);
                ui.label(RichText::new(t("Category", "Categoría")).small().color(p.texto2));
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(60.0);
                    ui.add(egui::TextEdit::singleline(&mut self.form.categoria).desired_width(w));
                    egui::ComboBox::from_id_salt("cats").selected_text(t("Existing", "Existentes")).width(100.0).show_ui(ui, |ui| {
                        for c in &cats {
                            if ui.selectable_label(false, c).clicked() {
                                self.form.categoria = c.clone();
                            }
                        }
                    });
                });
                ui.columns(2, |c| {
                    Self::campo(&mut c[0], p, &format!("{} ({})", t("Cost", "Costo"), m.codigo()), &mut self.form.costo);
                    Self::campo(&mut c[1], p, &format!("{} ({})", t("Price", "Precio"), m.codigo()), &mut self.form.precio);
                });
                ui.columns(2, |c| {
                    Self::campo(&mut c[0], p, t("Minimum stock", "Stock mínimo"), &mut self.form.minimo);
                    if prod.is_none() {
                        Self::campo(&mut c[1], p, t("Initial stock", "Stock inicial"), &mut self.form.stock);
                    }
                });
                if let (Some(c), Some(pr)) = (m.parse(&self.form.costo), m.parse(&self.form.precio))
                    && c > 0
                    && pr >= c
                {
                    ui.label(RichText::new(format!("{} {} ({}\u{a0}%)", t("Margin:", "Margen:"), m.fmt(pr - c), (pr - c).saturating_mul(100) / c)).small().color(p.texto2));
                }
                ui.horizontal(|ui| {
                    let b = if prod.is_none() { comun::boton_primario(ui, t("Add product", "Agregar producto")) } else { ui.button(t("Save changes", "Guardar cambios")) };
                    if b.clicked() {
                        guardar = true;
                    }
                    if prod.is_some() && ui.add(egui::Button::new(RichText::new(t("Delete", "Eliminar")).color(p.peligro))).clicked() {
                        borrar = true;
                    }
                });
            });
            if prod.is_some() {
                comun::tarjeta(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Kardex").strong());
                    if kardex.is_empty() {
                        ui.label(RichText::new(t("No movements yet.", "Aún no hay movimientos.")).color(p.texto2));
                    }
                    for mv in kardex.iter().take(60) {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("= {}", mv.stock_tras)).small().color(p.texto2));
                                ui.label(RichText::new(format!("{:+}", mv.delta)).strong().color(Self::color_delta(p, mv.delta)));
                                self.chip(ui, self.nombre_tipo(mv.tipo), Self::color_tipo(p, mv.tipo));
                                ui.add(egui::Label::new(RichText::new(format!("{} {}", mv.fecha, mv.hora)).small().color(p.texto2)).truncate());
                            });
                        });
                        let motivo = logica::motivo_texto(&mv.motivo, idioma);
                        if !motivo.is_empty() {
                            ui.add(egui::Label::new(RichText::new(motivo).small()).truncate());
                        }
                        ui.separator();
                    }
                });
            }
        });
        self.foco_cantidad = foco_cantidad;
        if cerrar {
            self.lateral = Lateral::Nada;
        }
        if guardar {
            self.guardar_form();
        }
        if registrar && let Some(id) = id {
            self.registrar(id);
        }
        if borrar && let Some(id) = id {
            self.confirma = Some(Confirma::Borrar(id));
        }
    }

    fn movimientos(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let idioma = self.idioma;
        ui.horizontal_wrapped(|ui| {
            ui.label(icono(ic::BUSCAR, 16.0).color(p.texto2));
            ui.add(egui::TextEdit::singleline(&mut self.mov_busqueda).hint_text(idioma.t("Search product or reason…", "Buscar producto o motivo…")).desired_width(240.0));
            let sel = match self.mov_tipo {
                None => idioma.t("All types", "Todos los tipos"),
                Some(t) => self.nombre_tipo(t),
            };
            let nombres = [Tipo::Entrada, Tipo::Salida, Tipo::Ajuste].map(|t| (t, self.nombre_tipo(t)));
            egui::ComboBox::from_id_salt("mt").selected_text(sel).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.mov_tipo, None, idioma.t("All types", "Todos los tipos"));
                for (t, n) in nombres {
                    ui.selectable_value(&mut self.mov_tipo, Some(t), n);
                }
            });
            if ui.button(idioma.t("Export CSV", "Exportar CSV")).clicked() {
                let csv = self.datos.movimientos_csv(idioma);
                exportar(&mut self.aviso, idioma, "stock-movements.csv", "CSV", csv);
            }
        });
        let q = self.mov_busqueda.trim().to_lowercase();
        let this = &*self;
        let datos = &this.datos;
        let lista: Vec<&Movimiento> = datos
            .movimientos
            .iter()
            .rev()
            .filter(|mv| this.mov_tipo.is_none_or(|t| t == mv.tipo))
            .filter(|mv| q.is_empty() || logica::motivo_texto(&mv.motivo, idioma).to_lowercase().contains(&q) || datos.producto(mv.producto).is_some_and(|p| p.nombre.to_lowercase().contains(&q) || p.sku.to_lowercase().contains(&q)))
            .collect();
        if lista.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(RichText::new(idioma.t("No movements to show.", "No hay movimientos para mostrar.")).color(p.texto2)));
            return;
        }
        let ancha = ui.available_width() >= 760.0;
        let mut t = TableBuilder::new(ui).striped(true).cell_layout(Layout::left_to_right(Align::Center)).column(Column::exact(if ancha { 130.0 } else { 96.0 })).column(Column::remainder().at_least(90.0).clip(true)).column(Column::exact(80.0)).column(Column::exact(60.0));
        if ancha {
            t = t.column(Column::exact(60.0)).column(Column::remainder().at_least(90.0).clip(true));
        }
        t.header(26.0, |mut h| {
            let mut c = |s: &str| {
                h.col(|ui| {
                    ui.label(RichText::new(s.to_uppercase()).small().strong().color(p.texto2));
                });
            };
            c(idioma.t("Date", "Fecha"));
            c(idioma.t("Product", "Producto"));
            c(idioma.t("Type", "Tipo"));
            c(idioma.t("Qty", "Cant."));
            if ancha {
                c(idioma.t("Balance", "Saldo"));
                c(idioma.t("Reason", "Motivo"));
            }
        })
        .body(|body| {
            body.rows(32.0, lista.len(), |mut row| {
                let mv = lista[row.index()];
                row.col(|ui| {
                    let f = if ancha { format!("{} {}", mv.fecha, mv.hora) } else { mv.fecha.clone() };
                    ui.add(egui::Label::new(RichText::new(f).small().color(p.texto2)).truncate().selectable(false));
                });
                row.col(|ui| {
                    ui.add(egui::Label::new(datos.producto(mv.producto).map(|p| p.nombre.as_str()).unwrap_or("?")).truncate().selectable(false));
                });
                row.col(|ui| this.chip(ui, this.nombre_tipo(mv.tipo), Self::color_tipo(p, mv.tipo)));
                row.col(|ui| {
                    ui.label(RichText::new(format!("{:+}", mv.delta)).strong().color(Self::color_delta(p, mv.delta)));
                });
                if ancha {
                    row.col(|ui| {
                        ui.label(RichText::new(mv.stock_tras.to_string()).color(p.texto2));
                    });
                    row.col(|ui| {
                        ui.add(egui::Label::new(logica::motivo_texto(&mv.motivo, idioma)).truncate().selectable(false));
                    });
                }
            });
        });
    }

    pub fn modal(&mut self, ctx: &egui::Context, p: &Paleta) {
        let Some(c) = &self.confirma else { return };
        let idioma = self.idioma;
        let (titulo, texto, boton, peligro) = match c {
            Confirma::Borrar(id) => {
                let n = self.datos.producto(*id).map(|p| p.nombre.clone()).unwrap_or_default();
                (idioma.t("Delete product?", "¿Eliminar producto?").to_string(), format!("{n}: {}", idioma.t("its kardex history is deleted too. Export a backup first if unsure.", "también se borra su historial de kardex. Exporta una copia antes si tienes dudas.")), idioma.t("Delete", "Eliminar"), true)
            }
            Confirma::Csv(_) => (idioma.t("Import this CSV?", "¿Importar este CSV?").to_string(), idioma.t("Products with the same SKU are updated; new SKUs are added.", "Los productos con el mismo SKU se actualizan; los SKU nuevos se agregan.").to_string(), idioma.t("Import", "Importar"), false),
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
            (Some(true), Some(Confirma::Borrar(id))) => {
                self.datos.eliminar(id);
                self.lateral = Lateral::Nada;
                self.sucio = true;
                self.aviso.ok(idioma.t("Product deleted.", "Producto eliminado.").to_string());
            }
            (Some(true), Some(Confirma::Csv(s))) => match self.datos.importar_productos(&s, logica::ahora()) {
                Ok(r) => {
                    self.sucio = true;
                    self.aviso.ok(format!("{}: {} {}, {} {}, {} {}", idioma.t("Imported", "Importado"), r.nuevos, idioma.t("new", "nuevos"), r.actualizados, idioma.t("updated", "actualizados"), r.omitidos, idioma.t("skipped", "omitidos")));
                }
                Err(_) => self.aviso.error(idioma.t("The CSV needs at least SKU and Name columns.", "El CSV necesita al menos las columnas SKU y Nombre.").to_string()),
            },
            (None, c) => self.confirma = c,
            _ => {}
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &Paleta) {
        let ancho = ui.available_width();
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
            self.vista = Vista::Productos;
            self.foco_busqueda = true;
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::N)) {
            self.nuevo("");
        }
        if self.confirma.is_none() && self.lateral != Lateral::Nada && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.lateral = Lateral::Nada;
        }
        let estrecho = ancho < 900.0;
        let lateral = self.lateral != Lateral::Nada && self.vista == Vista::Productos;
        if lateral && !estrecho {
            egui::Panel::right("detalle").exact_size(400.0).resizable(false).show(ui, |ui| self.detalle(ui, p));
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if lateral && estrecho {
                return self.detalle(ui, p);
            }
            self.pestanas(ui);
            match self.vista {
                Vista::Panel => self.panel(ui, p),
                Vista::Productos => self.productos(ui, p, ancho),
                Vista::Movimientos => self.movimientos(ui, p),
            }
        });
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn una_venta_llega_a_la_caja_de_hoy_y_con_el_dia_cerrado_no() {
        // Modo captura: arranca con los datos de ejemplo y no lee ni escribe los reales.
        unsafe { std::env::set_var("COMUN_CAPTURA", "no-se-usa.png") };
        let mut a = crate::App::new(&comun::egui::Context::default());
        let hoy = a.hoy.clone();
        let vender = |a: &mut crate::App| {
            a.con_inventario(|i| {
                i.captura("producto"); // salida de 2 «Wireless mouse» a 49.900, con «también en la caja»
                let id = i.datos.por_sku("7701002").unwrap().id;
                i.registrar(id);
            });
            (a.datos.inventario.por_sku("7701002").unwrap().stock, a.datos.entradas(&hoy))
        };
        let (stock, entradas) = (a.datos.inventario.por_sku("7701002").unwrap().stock, a.datos.entradas(&hoy));
        assert_eq!(vender(&mut a), (stock - 2, entradas + 99_800));
        let m = a.datos.movimientos.last().unwrap();
        assert_eq!((m.categoria.as_str(), m.concepto.as_str()), ("venta", "2 × Wireless mouse"));
        a.datos.cerrar(&hoy, "20:00", "").unwrap();
        assert_eq!(vender(&mut a), (stock - 4, entradas + 99_800), "el stock baja, la caja cerrada no cambia");
        assert!(a.inventario.datos.productos.is_empty(), "los datos prestados vuelven a su sitio");
    }
}
