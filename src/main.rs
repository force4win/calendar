#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod data;
mod icons;
mod notifications;
mod physics;
mod settings;
mod theme;
#[cfg(windows)]
mod tray;
use Color32 as C;
use biblioteca::native::{Chrome, grid};
use chrono::{Datelike, Local, Months, NaiveDate};
use data::Event;
use eframe::egui::*;
use icons::Icon;
use std::path::PathBuf;

const MONTH: [&str; 12] = [
    "Enero",
    "Febrero",
    "Marzo",
    "Abril",
    "Mayo",
    "Junio",
    "Julio",
    "Agosto",
    "Septiembre",
    "Octubre",
    "Noviembre",
    "Diciembre",
];
const DAY: [&str; 7] = [
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
    "Domingo",
];

const SIZE: Vec2 = vec2(1000., 680.);

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        centered: true,

        viewport: Chrome::viewport()
            .with_icon(Icon::Agenda.data())
            .with_maximized(false)
            // Un punto menos: el tamaño definitivo se aplica tras el primer cuadro.
            .with_inner_size(SIZE - vec2(0., 1.))
            .with_min_inner_size([944., 624.]),
        ..Default::default()
    };
    eframe::run_native(
        "Ficha  |  Agenda diaria",
        opts,
        Box::new(|cc| {
            // Prepara ambos estados antes de que se pulse Maximizar por primera vez.
            for icon in [Icon::Maximize, Icon::Restore] {
                let _ = icon.texture(&cc.egui_ctx);
            }
            // Algunos controladores OpenGL (Intel UHD 600) se detienen unos 400 ms en el
            // primer cambio de tamaño de una ventana visible. Lo provocamos al abrir para
            // que no ocurra al pulsar Maximizar.
            cc.egui_ctx
                .send_viewport_cmd(ViewportCommand::InnerSize(SIZE));
            cc.egui_ctx.set_visuals(Visuals::dark());
            // Conserva el directorio original para abrir las agendas existentes.
            let path = directories::ProjectDirs::from("", "Brisa", "Agenda")
                .ok_or("No se encontró el directorio de usuario")?
                .data_local_dir()
                .join("agenda.json");
            let events = data::load(&path)?;
            #[cfg(windows)]
            tray::install(cc);
            Ok(Box::new(App {
                reminders: Default::default(),
                opaque_resize: false,
                themes: theme::Themes::load(&path),
                chrome: Chrome::default().with_physics(physics::load(&path)),
                physics: physics::Panel::load(&path),
                path,
                events,
                day: Local::now().date_naive(),
                calendar: Default::default(),
                title: String::new(),
                time: "09:00".into(),
                edit: None,
                delete: None,
                message: String::new(),
            }))
        }),
    )
}
struct App {
    reminders: notifications::Reminders,
    opaque_resize: bool,
    themes: theme::Themes,
    path: PathBuf,
    events: Vec<Event>,
    day: NaiveDate,
    chrome: Chrome,
    physics: physics::Panel,
    calendar: calendar::Calendar,
    title: String,
    time: String,
    edit: Option<usize>,
    delete: Option<usize>,
    message: String,
}
fn button(ui: &mut Ui, r: Rect, s: &str, accent: bool) -> bool {
    let (bg, fg) = if accent {
        (ui.visuals().selection.stroke.color, ui.visuals().panel_fill)
    } else {
        (
            ui.visuals().widgets.inactive.weak_bg_fill,
            ui.visuals().text_color(),
        )
    };
    ui.put(
        r,
        Button::new(RichText::new(s).color(fg).size(14.))
            .fill(bg)
            .rounding(ui.visuals().widgets.inactive.rounding),
    )
    .clicked()
}
fn text(ui: &Ui, pos: Pos2, s: impl ToString, size: f32, c: C) {
    ui.painter().text(
        pos,
        Align2::LEFT_CENTER,
        s.to_string(),
        FontId::proportional(size),
        c,
    );
}
fn shift(day: NaiveDate, forward: bool) -> NaiveDate {
    let m = Months::new(1);
    (if forward {
        day.checked_add_months(m)
    } else {
        day.checked_sub_months(m)
    })
    .unwrap_or(day)
}
impl App {
    fn reset(&mut self) {
        self.calendar.reminder = Default::default();
        self.title.clear();
        self.edit = None;
        self.delete = None;
        self.message.clear();
    }
    fn commit(&mut self, mut next: Vec<Event>) {
        next.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
        match data::save(&self.path, &next) {
            Ok(()) => {
                self.events = next;
                self.reset();
            }
            Err(e) => self.message = format!("Error al guardar: {e}"),
        }
    }
}
mod calendar;
#[cfg(test)]
mod tests;
mod view;
