//! La aguja de Fiel: se ladea con la diferencia del cajón y, solo cuando cuadra, el punto se pone verde.

use comun::eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, pos2, vec2};
use comun::{Paleta, egui::emath::Rot2};

/// Grados de la aguja: negativos si falta, positivos si sobra. Nunca 0 si hay diferencia.
pub fn inclinacion(diferencia: i64, esperado: i64) -> f32 {
    if diferencia == 0 {
        return 0.0;
    }
    let parte = diferencia.unsigned_abs() as f32 / esperado.unsigned_abs().max(1) as f32;
    (6.0 + parte.sqrt() * 80.0).min(58.0) * diferencia.signum() as f32
}

fn girada(puntos: &[(f32, f32)], pivote: (f32, f32), grados: f32, a_pantalla: impl Fn(f32, f32) -> Pos2) -> Vec<Pos2> {
    let pv = a_pantalla(pivote.0, pivote.1);
    let giro = Rot2::from_angle(grados.to_radians());
    puntos.iter().map(|&(x, y)| pv + giro * (a_pantalla(x, y) - pv)).collect()
}

fn animada(ui: &egui::Ui, id: &str, grados: f32) -> f32 {
    let t = if comun::menos_movimiento() { 0.0 } else { 0.8 };
    ui.ctx().animate_value_with_time(egui::Id::unique(id), grados, t)
}

/// La esfera grande del conteo (dibujo de 400 × 320).
pub fn esfera(ui: &mut egui::Ui, p: &Paleta, grados: f32, cuadra: bool, ancho: f32) {
    let k = ancho / 400.0;
    let (r, resp) = ui.allocate_exact_size(vec2(ancho, 312.0 * k), Sense::hover());
    let q = |x: f32, y: f32| r.min + vec2(x, y) * k;
    let pintor = ui.painter();
    for i in -12i32..=12 {
        if i == 0 {
            continue;
        }
        let a = (i as f32 * 5.2).to_radians();
        let corto = if i % 4 == 0 { 246.0 } else { 258.0 };
        let punto = |radio: f32| q(200.0 + radio * a.sin(), 300.0 - radio * a.cos());
        pintor.line_segment([punto(272.0), punto(corto)], Stroke::new(3.0 * k, p.texto2));
    }
    pintor.rect_filled(Rect::from_min_max(q(194.0, 20.0), q(206.0, 54.0)), 0.0, if cuadra { p.cuadra } else { p.separador });
    let g = animada(ui, "aguja-esfera", grados);
    let pts = girada(&[(195.5, 62.0), (204.5, 62.0), (211.0, 300.0), (189.0, 300.0)], (200.0, 300.0), g, q);
    pintor.add(Shape::convex_polygon(pts, p.texto, Stroke::NONE));
    let texto = if cuadra { "✓" } else if grados < 0.0 { "-" } else if grados > 0.0 { "+" } else { "0" };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, texto));
}

/// «fiel»: la aguja de la i es la de hoy. `letras` es la máscara de f, e y l (163,3 × 78 unidades desde y = 24).
pub fn logotipo(ui: &mut egui::Ui, p: &Paleta, letras: Option<&TextureHandle>, grados: f32, cuadra: bool, alto: f32) {
    let k = alto / 78.0;
    let (r, resp) = ui.allocate_exact_size(vec2(163.3 * k, alto), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Fiel"));
    if let Some(t) = letras {
        egui::Image::from_texture((t.id(), r.size())).tint(p.texto).paint_at(ui, r);
    }
    let q = |x: f32, y: f32| r.min + vec2(x, y - 24.0) * k;
    let pintor = ui.painter();
    pintor.rect_filled(Rect::from_min_max(q(53.55, 27.0), q(62.55, 40.0)), 0.0, if cuadra { p.cuadra } else { p.texto2 });
    // en el nombre la inclinación se acorta para no tocar la f
    let g = animada(ui, "aguja-nombre", grados.clamp(-9.0, 9.0));
    let pts = girada(&[(53.55, 47.0), (62.55, 47.0), (65.45, 100.0), (50.65, 100.0)], (58.05, 100.0), g, q);
    pintor.add(Shape::convex_polygon(pts, p.texto, Stroke::NONE));
}

/// Aguja pequeña para un renglón del historial.
pub fn mini(ui: &mut egui::Ui, grados: f32, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
    let q = |x: f32, y: f32| pos2(r.left() + x, r.top() + y);
    ui.painter().rect_filled(Rect::from_min_max(q(7.5, 0.0), q(10.5, 4.0)), 0.0, color);
    let pts = girada(&[(8.0, 6.0), (10.0, 6.0), (12.0, 20.0), (6.0, 20.0)], (9.0, 20.0), grados.clamp(-24.0, 24.0), q);
    ui.painter().add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

#[cfg(test)]
mod pruebas {
    use super::inclinacion;

    #[test]
    fn la_aguja_sigue_a_la_diferencia() {
        assert_eq!(inclinacion(0, 684_500), 0.0);
        let poco = inclinacion(-5_000, 684_500);
        assert!(poco < -6.0 && poco > -20.0, "{poco}");
        assert!(inclinacion(-50_000, 684_500) < poco);
        assert!(inclinacion(5_000, 684_500) > 0.0);
        assert_eq!(inclinacion(i64::MIN, 0), -58.0);
    }
}
