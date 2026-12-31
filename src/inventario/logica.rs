//! Lógica pura del inventario: productos, movimientos (kardex), alertas, totales y CSV. Sin egui.

use crate::csvx;
use crate::dinero::Moneda;
use crate::logica::{ACaja, Metodo};
use comun::Idioma;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Producto {
    pub id: u64,
    pub sku: String,
    pub nombre: String,
    pub categoria: String,
    /// Costo y precio en la unidad menor de la moneda.
    pub costo: i64,
    pub precio: i64,
    pub stock: i64,
    pub minimo: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tipo {
    #[default]
    Entrada,
    Salida,
    Ajuste,
}

/// Motivos automáticos (se traducen al mostrarlos).
pub const MOTIVO_INICIAL: &str = "@inicial";
pub const MOTIVO_CSV: &str = "@csv";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Movimiento {
    pub id: u64,
    pub producto: u64,
    pub fecha: String,
    pub hora: String,
    pub tipo: Tipo,
    /// Cambio con signo: +entra, -sale.
    pub delta: i64,
    pub stock_tras: i64,
    pub motivo: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Datos {
    pub productos: Vec<Producto>,
    pub movimientos: Vec<Movimiento>,
    pub sig_id: u64,
    pub moneda: Moneda,
    pub idioma: Option<Idioma>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Ok,
    Bajo,
    Agotado,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FiltroEstado {
    #[default]
    Todos,
    Bajo,
    Agotado,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrMov {
    NoExiste,
    CantidadInvalida,
    StockInsuficiente { disponible: i64 },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrProd {
    NombreVacio,
    SkuVacio,
    SkuRepetido,
    Negativo,
    NoExiste,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ResumenImport {
    pub nuevos: usize,
    pub actualizados: usize,
    pub omitidos: usize,
}

pub fn estado(p: &Producto) -> Estado {
    if p.stock <= 0 {
        Estado::Agotado
    } else if p.minimo > 0 && p.stock <= p.minimo {
        Estado::Bajo
    } else {
        Estado::Ok
    }
}

pub fn hoy() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn ahora() -> (String, String) {
    let n = chrono::Local::now();
    (n.format("%Y-%m-%d").to_string(), n.format("%H:%M").to_string())
}

impl Datos {
    fn id_nuevo(&mut self) -> u64 {
        self.sig_id = self.sig_id.max(1);
        let id = self.sig_id;
        self.sig_id += 1;
        id
    }

    pub fn producto(&self, id: u64) -> Option<&Producto> {
        self.productos.iter().find(|p| p.id == id)
    }

    /// Código de barras o SKU exacto (sin distinguir mayúsculas).
    pub fn por_sku(&self, sku: &str) -> Option<&Producto> {
        let s = sku.trim();
        if s.is_empty() {
            return None;
        }
        self.productos.iter().find(|p| p.sku.eq_ignore_ascii_case(s))
    }

    fn validar(&self, p: &Producto) -> Result<(), ErrProd> {
        if p.nombre.trim().is_empty() {
            return Err(ErrProd::NombreVacio);
        }
        if p.sku.trim().is_empty() {
            return Err(ErrProd::SkuVacio);
        }
        if p.costo < 0 || p.precio < 0 || p.minimo < 0 || p.stock < 0 {
            return Err(ErrProd::Negativo);
        }
        if self.productos.iter().any(|o| o.id != p.id && o.sku.eq_ignore_ascii_case(p.sku.trim())) {
            return Err(ErrProd::SkuRepetido);
        }
        Ok(())
    }

    /// Crea el producto; si trae stock inicial deja su primera línea en el kardex.
    pub fn crear(&mut self, mut p: Producto, ahora: (String, String)) -> Result<u64, ErrProd> {
        p.id = 0;
        self.validar(&p)?;
        p.id = self.id_nuevo();
        p.sku = p.sku.trim().to_string();
        p.nombre = p.nombre.trim().to_string();
        p.categoria = p.categoria.trim().to_string();
        let (id, stock) = (p.id, p.stock);
        p.stock = 0;
        self.productos.push(p);
        if stock > 0 {
            self.mover(id, Tipo::Entrada, stock, MOTIVO_INICIAL, ahora).expect("alta con stock válido");
        }
        Ok(id)
    }

    /// Edita datos del producto (el stock solo cambia con movimientos).
    pub fn editar(&mut self, id: u64, nuevo: Producto) -> Result<(), ErrProd> {
        let actual = self.producto(id).ok_or(ErrProd::NoExiste)?.stock;
        let p = Producto { id, stock: actual, sku: nuevo.sku.trim().into(), nombre: nuevo.nombre.trim().into(), categoria: nuevo.categoria.trim().into(), ..nuevo };
        self.validar(&p)?;
        let i = self.productos.iter().position(|x| x.id == id).ok_or(ErrProd::NoExiste)?;
        self.productos[i] = p;
        Ok(())
    }

    pub fn eliminar(&mut self, id: u64) {
        self.productos.retain(|p| p.id != id);
        self.movimientos.retain(|m| m.producto != id);
    }

    /// Entrada (+cantidad), Salida (-cantidad, sin pasar de 0) o Ajuste (cantidad = conteo real nuevo).
    pub fn mover(&mut self, id: u64, tipo: Tipo, cantidad: i64, motivo: &str, ahora: (String, String)) -> Result<(), ErrMov> {
        let stock = self.producto(id).ok_or(ErrMov::NoExiste)?.stock;
        let delta = match tipo {
            Tipo::Entrada if cantidad > 0 => cantidad,
            Tipo::Salida if cantidad > 0 => {
                if cantidad > stock {
                    return Err(ErrMov::StockInsuficiente { disponible: stock });
                }
                -cantidad
            }
            Tipo::Ajuste if cantidad >= 0 && cantidad != stock => cantidad - stock,
            _ => return Err(ErrMov::CantidadInvalida),
        };
        let nuevo = stock.checked_add(delta).ok_or(ErrMov::CantidadInvalida)?;
        let mid = self.id_nuevo();
        if let Some(p) = self.productos.iter_mut().find(|p| p.id == id) {
            p.stock = nuevo;
        }
        self.movimientos.push(Movimiento { id: mid, producto: id, fecha: ahora.0, hora: ahora.1, tipo, delta, stock_tras: nuevo, motivo: motivo.trim().to_string() });
        Ok(())
    }

    /// Lo que una venta (al precio) o una compra (al costo) mueve en la caja. None si no mueve dinero.
    pub fn para_caja(&self, id: u64, tipo: Tipo, cantidad: i64, metodo: Metodo) -> Option<ACaja> {
        let p = self.producto(id)?;
        let (entrada, unidad, categoria) = match tipo {
            Tipo::Salida => (true, p.precio, "venta"),
            Tipo::Entrada => (false, p.costo, "inventario"),
            Tipo::Ajuste => return None,
        };
        let monto = unidad.checked_mul(cantidad).filter(|m| *m > 0)?;
        Some(ACaja { entrada, monto, metodo, categoria, concepto: format!("{cantidad} × {}", p.nombre) })
    }

    /// Kardex de un producto, lo más nuevo primero.
    pub fn kardex(&self, id: u64) -> Vec<&Movimiento> {
        self.movimientos.iter().rev().filter(|m| m.producto == id).collect()
    }

    pub fn valor_inventario(&self) -> i64 {
        self.productos.iter().fold(0i64, |a, p| a.saturating_add(p.costo.saturating_mul(p.stock.max(0))))
    }

    pub fn valor_venta(&self) -> i64 {
        self.productos.iter().fold(0i64, |a, p| a.saturating_add(p.precio.saturating_mul(p.stock.max(0))))
    }

    pub fn bajo_minimo(&self) -> Vec<&Producto> {
        self.productos.iter().filter(|p| estado(p) != Estado::Ok).collect()
    }

    pub fn movimientos_del_dia(&self, fecha: &str) -> usize {
        self.movimientos.iter().filter(|m| m.fecha == fecha).count()
    }

    pub fn categorias(&self) -> Vec<String> {
        let mut c: Vec<String> = self.productos.iter().map(|p| p.categoria.clone()).filter(|c| !c.is_empty()).collect();
        c.sort_by_key(|c| c.to_lowercase());
        c.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        c
    }

    /// Índices de productos que cumplen búsqueda (SKU, nombre o categoría), categoría y estado; ordenados por nombre.
    pub fn filtrar(&self, q: &str, cat: &str, est: FiltroEstado) -> Vec<usize> {
        let q = q.trim().to_lowercase();
        let mut v: Vec<usize> = (0..self.productos.len())
            .filter(|&i| {
                let p = &self.productos[i];
                (q.is_empty() || p.sku.to_lowercase().contains(&q) || p.nombre.to_lowercase().contains(&q) || p.categoria.to_lowercase().contains(&q))
                    && (cat.is_empty() || p.categoria.eq_ignore_ascii_case(cat))
                    && match est {
                        FiltroEstado::Todos => true,
                        FiltroEstado::Bajo => estado(p) == Estado::Bajo,
                        FiltroEstado::Agotado => estado(p) == Estado::Agotado,
                    }
            })
            .collect();
        v.sort_by_key(|&i| self.productos[i].nombre.to_lowercase());
        v
    }

    // ---- CSV ----

    pub fn productos_csv(&self, idioma: Idioma) -> String {
        let t = |a, b| idioma.t(a, b).to_string();
        let mut filas = vec![vec![t("SKU", "SKU"), t("Name", "Nombre"), t("Category", "Categoría"), t("Cost", "Costo"), t("Price", "Precio"), t("Stock", "Stock"), t("Minimum", "Mínimo")]];
        for p in &self.productos {
            filas.push(vec![p.sku.clone(), p.nombre.clone(), p.categoria.clone(), self.moneda.plano(p.costo), self.moneda.plano(p.precio), p.stock.to_string(), p.minimo.to_string()]);
        }
        csvx::escribir(&filas)
    }

    pub fn movimientos_csv(&self, idioma: Idioma) -> String {
        let t = |a, b| idioma.t(a, b).to_string();
        let mut filas = vec![vec![t("Date", "Fecha"), t("Time", "Hora"), t("SKU", "SKU"), t("Product", "Producto"), t("Type", "Tipo"), t("Quantity", "Cantidad"), t("Balance", "Saldo"), t("Reason", "Motivo")]];
        for m in self.movimientos.iter().rev() {
            let (sku, nombre) = self.producto(m.producto).map(|p| (p.sku.clone(), p.nombre.clone())).unwrap_or_default();
            let tipo = match m.tipo {
                Tipo::Entrada => t("In", "Entrada"),
                Tipo::Salida => t("Out", "Salida"),
                Tipo::Ajuste => t("Adjustment", "Ajuste"),
            };
            filas.push(vec![m.fecha.clone(), m.hora.clone(), sku, nombre, tipo, m.delta.to_string(), m.stock_tras.to_string(), motivo_texto(&m.motivo, idioma)]);
        }
        csvx::escribir(&filas)
    }

    /// Importa productos por SKU: los nuevos se crean, los existentes se actualizan (y si cambia el stock queda un ajuste en el kardex).
    pub fn importar_productos(&mut self, texto: &str, ahora: (String, String)) -> Result<ResumenImport, String> {
        let filas = csvx::leer(texto);
        let cab = filas.first().ok_or("empty")?;
        let col = |nombres: &[&str]| cab.iter().position(|c| nombres.contains(&c.trim().to_lowercase().as_str()));
        let (Some(c_sku), Some(c_nom)) = (col(&["sku", "código", "codigo", "code"]), col(&["name", "nombre", "product", "producto"])) else {
            return Err("columns".into());
        };
        let (c_cat, c_cos, c_pre, c_stk, c_min) = (
            col(&["category", "categoría", "categoria"]),
            col(&["cost", "costo"]),
            col(&["price", "precio"]),
            col(&["stock", "quantity", "cantidad"]),
            col(&["minimum", "mínimo", "minimo", "min"]),
        );
        let mut r = ResumenImport::default();
        for f in &filas[1..] {
            let g = |c: Option<usize>| c.and_then(|i| f.get(i)).map(|s| s.trim().to_string());
            let (sku, nombre) = (g(Some(c_sku)).unwrap_or_default(), g(Some(c_nom)).unwrap_or_default());
            let dinero = |c| g(c).filter(|s| !s.is_empty()).map(|s| self.moneda.parse(&s));
            let entero = |c| g(c).filter(|s| !s.is_empty()).map(|s| s.parse::<i64>().ok());
            // Un valor escrito pero ilegible descarta la fila entera (no se importa a medias).
            let (costo, precio, stock, minimo) = (dinero(c_cos), dinero(c_pre), entero(c_stk), entero(c_min));
            if sku.is_empty() || nombre.is_empty() || [costo, precio].contains(&Some(None)) || [stock, minimo].contains(&Some(None)) {
                r.omitidos += 1;
                continue;
            }
            let (costo, precio, stock, minimo) = (costo.flatten(), precio.flatten(), stock.flatten(), minimo.flatten());
            if let Some(ex) = self.por_sku(&sku).cloned() {
                let nuevo = Producto {
                    nombre,
                    categoria: g(c_cat).unwrap_or(ex.categoria.clone()),
                    costo: costo.unwrap_or(ex.costo),
                    precio: precio.unwrap_or(ex.precio),
                    minimo: minimo.unwrap_or(ex.minimo),
                    ..ex.clone()
                };
                if self.editar(ex.id, nuevo).is_err() {
                    r.omitidos += 1;
                    continue;
                }
                if let Some(s) = stock.filter(|&s| s != ex.stock && s >= 0) {
                    let _ = self.mover(ex.id, Tipo::Ajuste, s, MOTIVO_CSV, ahora.clone());
                }
                r.actualizados += 1;
            } else {
                let p = Producto { sku, nombre, categoria: g(c_cat).unwrap_or_default(), costo: costo.unwrap_or(0), precio: precio.unwrap_or(0), stock: stock.unwrap_or(0), minimo: minimo.unwrap_or(0), id: 0 };
                match self.crear(p, ahora.clone()) {
                    Ok(_) => r.nuevos += 1,
                    Err(_) => r.omitidos += 1,
                }
            }
        }
        Ok(r)
    }

    /// Datos de ejemplo para el primer arranque y las capturas.
    pub fn ejemplo(idioma: Idioma) -> Datos {
        let mut d = Datos { moneda: Moneda::Cop, idioma: Some(idioma), ..Default::default() };
        let hoy = hoy();
        let t = |a, b| idioma.t(a, b).to_string();
        let lista = [
            ("7701001", "Laptop 14\" i5", t("Computers", "Computadores"), 2_100_000, 2_690_000, 12, 5),
            ("7701002", "Wireless mouse", t("Accessories", "Accesorios"), 28_000, 49_900, 10, 10),
            ("7701003", "Mechanical keyboard", t("Accessories", "Accesorios"), 120_000, 189_000, 25, 8),
            ("7701004", "27\" monitor", t("Displays", "Pantallas"), 680_000, 899_000, 3, 3),
            ("7701005", "USB-C cable 1 m", t("Accessories", "Accesorios"), 6_500, 14_900, 80, 30),
            ("7701006", "Thermal printer", t("Printers", "Impresoras"), 410_000, 549_000, 3, 4),
            ("7701007", "Barcode scanner", t("Printers", "Impresoras"), 150_000, 219_000, 9, 4),
            ("7701008", "Laptop backpack", t("Accessories", "Accesorios"), 45_000, 79_900, 18, 6),
        ];
        for (sku, n, c, costo, precio, stock, minimo) in lista {
            let _ = d.crear(Producto { sku: sku.into(), nombre: n.into(), categoria: c, costo, precio, stock, minimo, id: 0 }, ("2020-01-01".into(), "08:00".into()));
        }
        for m in &mut d.movimientos {
            m.fecha = hoy.clone();
        }
        let (a, b) = (d.por_sku("7701002").map(|p| p.id).unwrap(), d.por_sku("7701004").map(|p| p.id).unwrap());
        let _ = d.mover(a, Tipo::Salida, 6, "Sale #1042", (hoy.clone(), "10:24".into()));
        let _ = d.mover(b, Tipo::Salida, 3, "Sale #1043", (hoy, "11:05".into()));
        d
    }
}

pub fn motivo_texto(m: &str, idioma: Idioma) -> String {
    match m {
        MOTIVO_INICIAL => idioma.t("Initial stock", "Stock inicial").into(),
        MOTIVO_CSV => idioma.t("CSV import", "Importación CSV").into(),
        otro => otro.into(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ahora() -> (String, String) {
        ("2026-12-05".into(), "09:00".into())
    }
    fn p(sku: &str, costo: i64, stock: i64, minimo: i64) -> Producto {
        Producto { sku: sku.into(), nombre: format!("Item {sku}"), costo, precio: costo * 2, stock, minimo, ..Default::default() }
    }

    #[test]
    fn entradas_salidas_y_ajustes_con_kardex() {
        let mut d = Datos::default();
        let id = d.crear(p("A1", 1000, 10, 3), ahora()).unwrap();
        assert_eq!(d.kardex(id).len(), 1, "el stock inicial deja una línea");
        d.mover(id, Tipo::Entrada, 5, "Compra", ahora()).unwrap();
        d.mover(id, Tipo::Salida, 12, "Venta", ahora()).unwrap();
        assert_eq!(d.producto(id).unwrap().stock, 3);
        assert_eq!(d.mover(id, Tipo::Salida, 4, "", ahora()), Err(ErrMov::StockInsuficiente { disponible: 3 }));
        assert_eq!(d.mover(id, Tipo::Salida, 0, "", ahora()), Err(ErrMov::CantidadInvalida));
        assert_eq!(d.mover(id, Tipo::Ajuste, 3, "", ahora()), Err(ErrMov::CantidadInvalida), "ajuste sin cambio");
        d.mover(id, Tipo::Ajuste, 7, "Conteo", ahora()).unwrap();
        let k = d.kardex(id);
        assert_eq!((k[0].delta, k[0].stock_tras), (4, 7));
        assert_eq!(k.last().unwrap().motivo, MOTIVO_INICIAL);
        // el saldo de cada línea es la suma de los cambios anteriores
        let suma: i64 = d.kardex(id).iter().map(|m| m.delta).sum();
        assert_eq!(suma, 7);
    }

    #[test]
    fn venta_y_compra_dicen_lo_que_mueven_en_caja() {
        let mut d = Datos::default();
        let id = d.crear(p("A1", 1000, 10, 3), ahora()).unwrap(); // precio 2000
        let v = d.para_caja(id, Tipo::Salida, 3, Metodo::Tarjeta).unwrap();
        assert_eq!((v.entrada, v.monto, v.categoria, v.metodo), (true, 6000, "venta", Metodo::Tarjeta));
        let c = d.para_caja(id, Tipo::Entrada, 3, Metodo::Efectivo).unwrap();
        assert_eq!((c.entrada, c.monto, c.categoria), (false, 3000, "inventario"));
        assert!(d.para_caja(id, Tipo::Ajuste, 3, Metodo::Efectivo).is_none());
        assert!(d.para_caja(id, Tipo::Salida, 0, Metodo::Efectivo).is_none());
        assert!(d.para_caja(id, Tipo::Salida, i64::MAX, Metodo::Efectivo).is_none(), "no desborda");
    }

    #[test]
    fn sku_unico_y_validaciones() {
        let mut d = Datos::default();
        d.crear(p("A1", 1, 0, 0), ahora()).unwrap();
        assert_eq!(d.crear(p("a1", 1, 0, 0), ahora()), Err(ErrProd::SkuRepetido));
        assert_eq!(d.crear(p(" ", 1, 0, 0), ahora()), Err(ErrProd::SkuVacio));
        assert_eq!(d.crear(p("B", -1, 0, 0), ahora()), Err(ErrProd::Negativo));
        let id = d.crear(p("B", 1, 0, 0), ahora()).unwrap();
        assert_eq!(d.editar(id, p("A1", 1, 0, 0)), Err(ErrProd::SkuRepetido));
        assert_eq!(d.editar(id, p("B", 1, 99, 0)), Ok(()));
        assert_eq!(d.producto(id).unwrap().stock, 0, "editar no toca el stock");
    }

    #[test]
    fn totales_y_alertas() {
        let mut d = Datos::default();
        d.crear(p("A", 1000, 10, 3), ahora()).unwrap(); // ok
        d.crear(p("B", 2500, 3, 3), ahora()).unwrap(); // bajo (<= mínimo)
        d.crear(p("C", 700, 0, 2), ahora()).unwrap(); // agotado
        assert_eq!(d.valor_inventario(), 10 * 1000 + 3 * 2500);
        assert_eq!(d.bajo_minimo().len(), 2);
        assert_eq!(d.movimientos_del_dia("2026-12-05"), 2);
        assert_eq!(d.movimientos_del_dia("2026-12-04"), 0);
        assert_eq!(d.filtrar("", "", FiltroEstado::Agotado).len(), 1);
        assert_eq!(d.filtrar("", "", FiltroEstado::Bajo).len(), 1);
    }

    #[test]
    fn busqueda_y_codigo_de_barras() {
        let mut d = Datos::default();
        let mut x = p("7701234", 1, 1, 0);
        x.nombre = "Cable USB".into();
        x.categoria = "Accesorios".into();
        d.crear(x, ahora()).unwrap();
        d.crear(p("999", 1, 1, 0), ahora()).unwrap();
        assert_eq!(d.filtrar("usb", "", FiltroEstado::Todos).len(), 1);
        assert_eq!(d.filtrar("", "accesorios", FiltroEstado::Todos).len(), 1);
        assert!(d.por_sku(" 7701234 ").is_some());
        assert!(d.por_sku("77012").is_none(), "el lector da el código completo");
    }

    #[test]
    fn csv_ida_y_vuelta_y_upsert() {
        let mut d = Datos::default();
        d.crear(p("A", 1500, 4, 2), ahora()).unwrap();
        let csv = d.productos_csv(Idioma::Es);
        let mut otro = Datos::default();
        let r = otro.importar_productos(&csv, ahora()).unwrap();
        assert_eq!(r, ResumenImport { nuevos: 1, actualizados: 0, omitidos: 0 });
        assert_eq!(otro.productos[0].costo, 1500);
        assert_eq!(otro.productos[0].stock, 4);
        let r = otro.importar_productos("sku;name;stock\nA;Renamed;9\nB;;1\nC;New;x\n", ahora()).unwrap();
        assert_eq!(r, ResumenImport { nuevos: 0, actualizados: 1, omitidos: 2 });
        let a = otro.por_sku("A").unwrap();
        assert_eq!((a.nombre.as_str(), a.stock, a.costo), ("Renamed", 9, 1500));
        assert_eq!(otro.kardex(a.id)[0].motivo, MOTIVO_CSV);
        assert!(otro.importar_productos("foo;bar\n1;2", ahora()).is_err());
    }

    #[test]
    fn dinero_no_desborda() {
        let mut d = Datos::default();
        d.crear(p("A", i64::MAX / 2, 10, 0), ahora()).unwrap();
        assert_eq!(d.valor_inventario(), i64::MAX);
    }
}
