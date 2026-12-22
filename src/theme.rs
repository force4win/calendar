use super::*;
use std::{fs, io, path::Path};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, serde::Serialize, serde::Deserialize)]
pub enum Theme {
    #[default]
    Midnight,
    Paper,
    Aurora,
    Matcha,
    Pop,
    Kids,
    Aero,
    Matrix,
}
use self::Theme::*;
const ALL: [Theme; 8] = [Midnight, Paper, Aurora, Matcha, Pop, Kids, Aero, Matrix];
pub fn rgb(n: u32) -> C {
    C::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn mix(a: C, b: C, t: f32) -> C {
    let f = |x: u8, y: u8| lerp(x as f32..=y as f32, t) as u8;
    C::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub theme: Theme,
    pub bg: C,
    pub panel: C,
    pub ink: C,
    pub muted: C,
    pub accent: C,
    pub light: bool,
    pub radius: f32,
    pub events: [C; 6],
}
impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Midnight => "Medianoche",
            Paper => "Papel",
            Aurora => "Aurora",
            Matcha => "Matcha",
            Pop => "Pop",
            Kids => "Kids",
            Aero => "Frutiger Aero",
            Matrix => "Matrix",
        }
    }
    pub fn palette(self) -> Palette {
        let (light, radius, colors) = match self {
            Midnight => (
                false,
                11.,
                [0x111525, 0x242a43, 0xf1f5ff, 0xadb7d2, 0x6febc9],
            ),
            Paper => (true, 3., [0xf0ede6, 0xfffefa, 0x282523, 0x695f53, 0x983e26]),
            Aurora => (
                false,
                16.,
                [0x181333, 0x352c5a, 0xfaf4ff, 0xcebee8, 0xe5afff],
            ),
            Matcha => (
                true,
                15.,
                [0xe2ebd8, 0xf8fcf1, 0x223f30, 0x526554, 0x246039],
            ),
            Pop => (true, 2., [0xffe775, 0xfffdf4, 0x1b182a, 0x51465d, 0x5220c0]),
            Kids => (
                true,
                19.,
                [0xffefd6, 0xfffdf7, 0x36265c, 0x604e74, 0x7424aa],
            ),
            Aero => (
                true,
                14.,
                [0x95dff9, 0xe5faff, 0x063958, 0x255675, 0x005584],
            ),
            Matrix => (
                false,
                1.,
                [0x010904, 0x052113, 0xcaffd5, 0x85d79b, 0x47ff7d],
            ),
        };
        let [bg, panel, ink, muted, accent] = colors.map(rgb);
        let events = if light {
            [0x006355, 0x6430a1, 0x903900, 0x104c9a, 0xa11952, 0x475c00]
        } else {
            [0x6febc9, 0xc7adff, 0xffbd86, 0x95d7ff, 0xff9eb5, 0xd8e473]
        };
        Palette {
            theme: self,
            bg,
            panel,
            ink,
            muted,
            accent,
            light,
            radius,
            events: events.map(rgb),
        }
    }
}
impl Palette {
    pub fn font(self, size: f32) -> FontId {
        if self.theme == Matrix {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        }
    }
    pub fn visuals(self) -> Visuals {
        let mut v = if self.light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.override_text_color = Some(self.ink);
        v.panel_fill = self.bg;
        v.window_fill = self.panel;
        v.extreme_bg_color = self.bg;
        v.selection.bg_fill = mix(self.panel, self.accent, 0.3);
        v.selection.stroke = Stroke::new(1_f32, self.accent);
        for (widget, t) in [
            (&mut v.widgets.inactive, 0.10),
            (&mut v.widgets.hovered, 0.20),
            (&mut v.widgets.active, 0.30),
        ] {
            widget.weak_bg_fill = mix(self.panel, self.accent, t);
            widget.bg_fill = widget.weak_bg_fill;
            widget.fg_stroke.color = self.ink;
            widget.rounding = Rounding::same(self.radius.min(10.));
        }
        v
    }
    pub fn background(self, u: f32, v: f32) -> C {
        match self.theme {
            Aurora => {
                let a = (1. - ((u - 0.16).powi(2) + (v - 0.17).powi(2)).sqrt() * 1.65).max(0.);
                let b = (1. - ((u - 0.85).powi(2) + (v - 0.72).powi(2)).sqrt() * 1.5).max(0.);
                mix(mix(self.bg, rgb(0x662b94), a), rgb(0x00676e), b)
            }
            Aero => {
                let horizon = 0.78 + 0.06 * (u * 6.).sin();
                if v > horizon {
                    mix(rgb(0xb7e958), rgb(0x51b649), ((v - horizon) * 4.).min(1.))
                } else {
                    mix(rgb(0x65c6ff), rgb(0xeaffff), v)
                }
            }
            Matcha => mix(self.bg, rgb(0xcadbb5), u * v),
            Kids => mix(self.bg, rgb(0xffdfef), u),
            _ => self.bg,
        }
    }
    fn day_border(self) -> C {
        match self.theme {
            Midnight => rgb(0x7785aa),
            Paper => rgb(0x8a7d6c),
            Aurora => rgb(0x9e8bcc),
            Matcha => rgb(0x678463),
            Pop => self.ink,
            Kids => rgb(0x8862a8),
            Aero => rgb(0x28759e),
            Matrix => rgb(0x208c48),
        }
    }
    pub fn card(self, p: &Painter, r: Rect, day: u32, base: C) {
        let mut fill = base;
        if self.theme == Kids && base == self.panel {
            fill = mix(
                base,
                [0xfbb4ca, 0x8fe9ff, 0xffdf60, 0xcab1ff, 0x87e9c2].map(rgb)[day as usize % 5],
                0.35,
            );
        }
        if self.theme == Pop {
            p.rect_filled(r.translate(vec2(2., 2.)), self.radius, self.ink);
        }
        if matches!(self.theme, Aero | Aurora | Matrix) {
            fill = fill.gamma_multiply(if self.theme == Aero { 0.86 } else { 0.90 });
        }
        p.rect_filled(r, self.radius, fill);
        let width = match self.theme {
            Pop | Kids => 2.0_f32,
            Paper | Matrix => 1.25,
            _ => 1.5,
        };
        p.rect_stroke(r, self.radius, Stroke::new(width, self.day_border()));
        if self.theme == Aero {
            p.rect_stroke(r.shrink(1.5), self.radius, Stroke::new(1_f32, C::WHITE));
            let shine = Rect::from_min_size(
                r.min + vec2(4., 3.),
                vec2(r.width() - 8., (r.height() * 0.29).min(22.)),
            );
            p.rect_filled(shine, 10., C::from_white_alpha(108));
        }
    }
}

#[derive(Default)]
pub struct Themes {
    pub(super) chosen: Theme,
    preview: Option<Theme>,
    open: bool,
    applied: Option<Theme>,
    error: bool,
}
impl Themes {
    pub fn load(path: &Path) -> Self {
        let name = fs::read_to_string(path.with_extension("theme")).unwrap_or_default();
        let chosen = ALL
            .into_iter()
            .find(|t| t.name() == name.trim())
            .unwrap_or_default();
        Self {
            chosen,
            ..Default::default()
        }
    }
    pub(super) fn save(&mut self, path: &Path, t: Theme) -> io::Result<()> {
        let file = path.with_extension("theme");
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(file, t.name())?;
        self.chosen = t;
        Ok(())
    }
    pub fn palette(&self) -> Palette {
        self.preview.unwrap_or(self.chosen).palette()
    }
    pub fn apply(&mut self, ctx: &Context) {
        let p = self.palette();
        if self.applied != Some(p.theme) {
            ctx.set_visuals(p.visuals());
            self.applied = Some(p.theme);
        }
    }
    pub fn selector(&mut self, ui: &mut Ui, b: Rect, path: &Path) {
        let ctx = ui.ctx().clone();
        if button(ui, b, &format!("Temas · {}", self.chosen.name()), false) {
            self.open = !self.open;
            self.preview = None;
            ctx.request_repaint();
        }
        if !self.open {
            return;
        }
        let p = self.chosen.palette();
        let origin = pos2(b.right() - 448., b.bottom() + 8.);
        let mut hovered = None;
        let mut selected = None;
        let menu = Area::new(Id::new("ficha.themes"))
            .order(Order::Foreground)
            .fixed_pos(origin)
            .movable(false)
            .show(&ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(
                    vec2(448., if self.error { 295. } else { 265. }),
                    Sense::hover(),
                );
                let paint = ui.painter();
                paint.rect_filled(r, 14., p.panel);
                paint.rect_stroke(r, 14., Stroke::new(1_f32, p.muted));
                text(ui, r.min + vec2(15., 23.), "Temas", 18., p.ink);
                text(
                    ui,
                    r.min + vec2(112., 23.),
                    "Pasa el cursor para probar · Clic para guardar",
                    13.,
                    p.muted,
                );
                for (i, t) in ALL.into_iter().enumerate() {
                    let style = t.palette();
                    let tile = Rect::from_min_size(
                        r.min + vec2(14. + (i % 2) as f32 * 214., 46. + (i / 2) as f32 * 52.),
                        vec2(206., 45.),
                    );
                    let response = ui.interact(tile, Id::new(("theme", i)), Sense::click());
                    if response.hovered() {
                        hovered = Some(t);
                    }
                    if response.clicked() {
                        selected = Some(t);
                    }
                    paint.rect_filled(tile, 8., style.bg);
                    for (j, c) in [style.panel, style.muted, style.accent]
                        .into_iter()
                        .enumerate()
                    {
                        paint.rect_filled(
                            Rect::from_min_size(
                                tile.min + vec2(10. + j as f32 * 12., 10.),
                                vec2(10., 25.),
                            ),
                            3.,
                            c,
                        );
                    }
                    paint.text(
                        tile.left_center() + vec2(56., 0.),
                        Align2::LEFT_CENTER,
                        t.name(),
                        style.font(15.),
                        style.ink,
                    );
                    if t == self.chosen || response.hovered() {
                        paint.rect_stroke(
                            tile,
                            8.,
                            Stroke::new(2_f32, if response.hovered() { p.ink } else { p.accent }),
                        );
                    }
                }
                if self.error {
                    text(
                        ui,
                        r.min + vec2(14., 274.),
                        "No se pudo guardar el tema. Inténtalo de nuevo.",
                        14.,
                        p.ink,
                    );
                }
            });
        if let Some(t) = selected {
            self.error = self.save(path, t).is_err();
            self.open = self.error;
        }
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Escape)
                || i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pos| !menu.response.rect.contains(pos) && !b.contains(pos))
        }) {
            self.open = false;
        }
        if !self.open {
            hovered = None;
        }
        if self.preview != hovered || selected.is_some() {
            self.preview = hovered;
            ctx.request_repaint();
        }
    }
}

impl Palette {
    pub fn decoration(self, ui: &Ui, r: Rect) {
        let paint = ui.painter_at(r);
        match self.theme {
            Matrix => {
                let (time, focused) = ui.input(|i| (i.time, i.focused));
                if focused {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(120));
                }
                for i in 0..(r.width() / 35.) as usize {
                    let x = r.left() + 14. + i as f32 * 35.;
                    let head = ((time as f32 * (35. + (i % 7) as f32 * 6.) + (i * 173) as f32)
                        % (r.height() + 170.))
                        - 12.;
                    for j in 0..10 {
                        let y = r.top() + head - 14. * j as f32;
                        if y < r.top() || y > r.bottom() {
                            continue;
                        }
                        let glyph = if (i * 13 + j * 5 + (head / 16.) as usize) % 7 < 3 {
                            "0"
                        } else {
                            "1"
                        };
                        paint.text(
                            pos2(x, y),
                            Align2::CENTER_CENTER,
                            glyph,
                            FontId::monospace(12.),
                            self.accent.gamma_multiply(0.29 - j as f32 * 0.027),
                        );
                    }
                }
            }
            Aero => {
                for i in 0..26 {
                    let center = r.min
                        + vec2(
                            ((i * 317 + 58) as f32) % r.width(),
                            ((i * 83 + 36) as f32) % r.height(),
                        );
                    let radius = 8. + (i * 17 % 39) as f32;
                    paint.circle_filled(center, radius, C::from_white_alpha(32));
                    paint.circle_stroke(
                        center,
                        radius,
                        Stroke::new(1.6_f32, C::from_white_alpha(156)),
                    );
                    paint.circle_filled(
                        center - Vec2::splat(radius * 0.42),
                        radius * 0.18,
                        C::from_white_alpha(190),
                    );
                }
            }
            Kids => {
                for i in 0..(r.width() / 15.) as usize {
                    let x = r.left() + 8. + 15. * i as f32;
                    paint.circle_filled(
                        pos2(x, r.bottom() - 7.),
                        3.5,
                        self.events[i % 6].gamma_multiply(0.58),
                    );
                }
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_roundtrip() {
        let path = std::env::temp_dir().join(format!("ficha-theme-{}.json", std::process::id()));
        let mut themes = Themes::default();
        for theme in ALL {
            themes.save(&path, theme).unwrap();
            assert_eq!(Themes::load(&path).chosen, theme);
        }
        fs::write(path.with_extension("theme"), "desconocido").unwrap();
        assert_eq!(Themes::load(&path).chosen, Midnight);
        fs::remove_file(path.with_extension("theme")).unwrap();
    }
}

#[test]
fn contrast_for_events_and_controls() {
    fn luminance(c: C) -> f32 {
        let linear = |v: u8| {
            let x = v as f32 / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        linear(c.r()) * 0.2126 + linear(c.g()) * 0.7152 + linear(c.b()) * 0.0722 + 0.05
    }
    for theme in ALL {
        let p = theme.palette();
        let check = |a: C, b: C| {
            let ratio = luminance(a) / luminance(b);
            assert!(ratio.max(1. / ratio) >= 4.5, "{} {a:?} {b:?}", theme.name());
        };
        check(p.ink, p.panel);
        let border_ratio = luminance(p.day_border()) / luminance(p.panel);
        assert!(
            border_ratio.max(1. / border_ratio) >= 3.,
            "Borde de {}",
            theme.name()
        );
        check(p.accent, p.bg);
        check(p.ink, mix(p.panel, p.accent, 0.1));
        for c in p.events {
            check(c, mix(p.panel, c, 0.1));
        }
    }
}
