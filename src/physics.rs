use super::*;
use biblioteca::{Physics, native::physics_panel};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Serialize, Deserialize)]
struct Saved {
    speed: f32,
    damping: f32,
    elasticity: f32,
}

/// Un archivo ausente o dañado equivale a los valores iniciales.
pub fn load(path: &Path) -> Physics {
    fs::read(path.with_extension("physics"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Saved>(&bytes).ok())
        .map(|s| Physics {
            speed: s.speed,
            damping: s.damping,
            elasticity: s.elasticity,
        })
        .unwrap_or_default()
        .clamped()
}
pub(super) fn save(path: &Path, p: Physics) -> io::Result<()> {
    let file = path.with_extension("physics");
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let saved = Saved {
        speed: p.speed,
        damping: p.damping,
        elasticity: p.elasticity,
    };
    fs::write(file, serde_json::to_vec_pretty(&saved)?)
}

#[derive(Default)]
pub struct Panel {
    pub general: settings::General,
    open: bool,
    unsaved: bool,
    error: bool,
}
impl Panel {
    pub fn load(path: &Path) -> Self {
        Self {
            general: settings::General::load(path),
            ..Default::default()
        }
    }
    pub fn selector(
        &mut self,
        ui: &mut Ui,
        b: Rect,
        chrome: &mut Chrome,
        themes: &mut theme::Themes,
        path: &Path,
    ) {
        let ctx = ui.ctx().clone();
        let p = themes.palette();
        if Icon::Settings.button(ui, b) {
            self.open = !self.open;
            if self.open {
                self.general.refresh_startup();
            }
            ctx.request_repaint();
        }
        if !self.open {
            return;
        }
        let menu = Area::new(Id::new("ficha.physics"))
            .order(Order::Foreground)
            .fixed_pos(pos2(b.right() - 360., b.bottom() + 8.))
            .movable(false)
            .show(&ctx, |ui| {
                Frame::none()
                    .fill(p.panel)
                    .stroke(Stroke::new(1_f32, p.muted))
                    .rounding(14.)
                    .inner_margin(15.)
                    .show(ui, |ui| {
                        ui.set_width(330.);
                        ui.spacing_mut().slider_width = 150.;
                        ui.heading("Configuración general");
                        ui.label(RichText::new("Física de Compiz").size(18.));
                        ui.add_space(6.);
                        let mut physics = chrome.physics();
                        if physics_panel(ui, &mut physics) {
                            chrome.set_physics(physics);
                            self.unsaved = true;
                        }
                        ui.add_space(4.);
                        if ui.button("Probar movimiento").clicked() {
                            chrome.shake(420.);
                            ctx.request_repaint();
                        }
                        if self.error {
                            ui.label("No se pudo guardar la física. Inténtalo de nuevo.");
                        }
                        ui.separator();
                        self.general.controls(ui, path);
                        self.general.transfer(ui, path, chrome, themes);
                    });
            });
        // Espera a que se suelte el control para no escribir en cada cuadro.
        if self.unsaved && !ctx.input(|i| i.pointer.any_down()) {
            self.error = save(path, chrome.physics()).is_err();
            self.unsaved = false;
        }
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Escape)
                || i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pos| !menu.response.rect.contains(pos) && !b.contains(pos))
        }) {
            self.open = false;
            ctx.request_repaint();
        }
    }
}

#[test]
fn damaged_preferences_use_defaults() {
    let path = std::env::temp_dir().join(format!("ficha-physics-{}.json", std::process::id()));
    assert_eq!(load(&path), Physics::default());
    let file = path.with_extension("physics");
    fs::write(&file, "{").unwrap();
    assert_eq!(load(&path), Physics::default());
    let chosen = Physics {
        speed: 1.7,
        damping: 0.4,
        elasticity: 0.3,
    };
    save(&path, chosen).unwrap();
    assert_eq!(load(&path), chosen);
    fs::remove_file(file).unwrap();
}
