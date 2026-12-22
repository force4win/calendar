use super::*;
use biblioteca::{Mode, Rect as Bounds, Window as Motion};

const NAMES: [&str; 6] = ["Menta", "Lavanda", "Naranja", "Azul", "Rosa", "Lima"];

#[derive(Default)]
pub(super) struct Calendar {
    pub(super) reminder: data::Reminder,
    pub(super) daily: bool,
    transition: Option<Motion>,
    color: usize,
}
fn index(e: &Event) -> usize {
    e.color
        .map(usize::from)
        .unwrap_or_else(|| e.title.bytes().map(usize::from).sum())
        % NAMES.len()
}
fn bounds(r: Rect) -> Bounds {
    Bounds::new(r.left(), r.top(), r.width(), r.height())
}
fn at(r: Rect, x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y), vec2(width, height))
}
fn first(day: NaiveDate) -> NaiveDate {
    day.with_day(1).unwrap()
}
fn offset(day: NaiveDate) -> u32 {
    first(day).weekday().num_days_from_monday()
}
fn weeks(day: NaiveDate) -> u32 {
    let days = shift(first(day), true).pred_opt().unwrap().day();
    (offset(day) + days).div_ceil(7).max(5)
}
pub(super) fn cell(r: Rect, day: NaiveDate, i: u32) -> Rect {
    let dx = (r.width() - 32.) / 7.;
    let dy = (r.height() - 104.) / weeks(day) as f32;
    at(
        r,
        16. + dx * (i % 7) as f32,
        90. + dy * (i / 7) as f32,
        dx,
        dy,
    )
    .shrink((dy * 0.05).clamp(4., 5.))
}
fn truncate(ui: &Ui, s: &str, width: f32, size: f32, color: C) -> std::sync::Arc<Galley> {
    let mut job =
        epaint::text::LayoutJob::simple_singleline(s.into(), FontId::proportional(size), color);
    job.wrap.max_width = width.max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts(|f| f.layout_job(job))
}
impl App {
    fn transition(&mut self, r: Rect, day: NaiveDate, open: bool, small: Rect) {
        let mut motion = Motion::new(bounds(small), bounds(r), bounds(small));
        if !open {
            motion = Motion::new(bounds(r), bounds(small), bounds(small));
        }
        motion.set_physics(self.chrome.physics());
        motion.animate_to(Mode::Maximized);
        motion.shake((r.center().x - small.center().x) * 0.95);
        self.calendar.transition = Some(motion);
        self.calendar.daily = open;
        self.day = day;
        self.reset();
    }
    pub(super) fn content(&mut self, ui: &mut Ui, r: Rect, today: NaiveDate) {
        let style = self.themes.palette();
        let ctx = ui.ctx().clone();
        if !self.calendar.daily || self.calendar.transition.is_some() {
            self.month(ui, r, today);
        }
        if let Some(mut motion) = self.calendar.transition.take() {
            let active = motion.tick(ctx.input(|i| i.stable_dt.min(0.033)) * 1.65);
            Chrome::animate_region(&ctx, ui.layer_id(), r, &motion, || {
                ui.push_id("zoom", |ui| {
                    ui.disable();
                    ui.set_opacity(1.);
                    ui.painter().add(grid(r, 24, 20, |_, _| style.bg));
                    self.daily(ui, r, today, false);
                });
            });
            if active {
                self.calendar.transition = Some(motion);
            }
            ctx.request_repaint();
        } else if self.calendar.daily {
            self.daily(ui, r, today, true);
        }
    }
    fn month(&mut self, ui: &mut Ui, r: Rect, today: NaiveDate) {
        let style = self.themes.palette();
        let w = r.width();
        let day = self.day;
        let busy = self.calendar.transition.is_some();
        let name = MONTH[day.month0() as usize];
        text(
            ui,
            r.min + vec2(22., 35.),
            format!("{name} {}", day.year()),
            29.,
            style.ink,
        );
        let mut next = day;
        if button(ui, at(r, w - 210., 18., 90., 34.), "Hoy", true) {
            next = today;
        }
        if Icon::Previous.button(ui, at(r, w - 110., 18., 40., 34.)) {
            next = shift(day, false);
        }
        if Icon::Next.button(ui, at(r, w - 62., 18., 40., 34.)) {
            next = shift(day, true);
        }
        for (i, label) in DAY.iter().enumerate() {
            let c = cell(r, day, i as u32);
            text(
                ui,
                pos2(c.left() + 10., r.top() + 74.),
                label.to_uppercase(),
                12.,
                if i >= 5 { style.accent } else { style.muted },
            );
        }
        let mut open = None;
        let mut total = 0;
        let mut dates = std::collections::HashMap::new();
        for e in &self.events {
            dates
                .entry(e.date.as_str())
                .or_insert_with(Vec::new)
                .push(e);
        }
        for i in 0..weeks(day) * 7 {
            let date = first(day) + chrono::Duration::days(i as i64 - offset(day) as i64);
            let c = cell(r, day, i);
            let response = ui.interact(c, Id::new(("day", i)), Sense::click());
            let here = date.month() == day.month();
            let hover = response.hovered() && !busy;
            if !busy && response.clicked() {
                open = Some((date, c));
            }
            let p = ui.painter_at(c.expand(2.));
            let fill = if hover {
                theme::mix(style.panel, style.accent, 0.16)
            } else if date == today {
                theme::mix(style.panel, style.accent, 0.12)
            } else if !here {
                theme::mix(style.bg, style.panel, 0.25)
            } else if i % 7 >= 5 {
                theme::mix(style.panel, style.accent, 0.06)
            } else {
                style.panel
            };
            style.card(&p, c, i, fill);
            if date == today || hover {
                p.rect_stroke(c, style.radius, Stroke::new(2.5_f32, style.accent));
            }
            let center = c.min + vec2(20., 16.);
            if date == today {
                p.circle_filled(center, 12., style.accent);
            }
            p.text(
                center,
                Align2::CENTER_CENTER,
                date.day(),
                style.font(16.),
                if date == today {
                    style.bg
                } else if !here {
                    style.muted
                } else {
                    style.ink
                },
            );
            let key = date.to_string();
            if self.physics.general.holidays.contains(&key) {
                p.text(
                    c.left_top() + vec2(38., 16.),
                    Align2::LEFT_CENTER,
                    "Festivo",
                    style.font(11.),
                    style.accent,
                );
            }
            let Some(events) = dates.get(key.as_str()) else {
                continue;
            };
            if here {
                total += events.len();
            }
            let cap = ((c.height() - 32.) / 22.).floor().max(1.) as usize;
            if events.len() > cap {
                p.text(
                    c.right_top() + vec2(-9., 16.),
                    Align2::RIGHT_CENTER,
                    format!("+{} más", events.len() - cap),
                    FontId::proportional(12.),
                    style.muted,
                );
            }
            for (j, e) in events.iter().take(cap).enumerate() {
                let stripe = at(c, 6., 30. + j as f32 * 22., c.width() - 12., 20.);
                let color = if e.done {
                    style.muted
                } else {
                    style.events[index(e)]
                };
                p.rect_filled(stripe, 5., theme::mix(style.panel, color, 0.10));
                p.rect_filled(Rect::from_min_size(stripe.min, vec2(3., 20.)), 2., color);
                let line = format!("{}  {}", e.time, e.title);
                p.galley(
                    stripe.min + vec2(7., 2.),
                    truncate(ui, &line, stripe.width() - 10., 12.5, color),
                    color,
                );
                if e.done {
                    p.hline(
                        stripe.x_range(),
                        stripe.center().y,
                        Stroke::new(1_f32, style.muted),
                    );
                }
            }
        }
        text(
            ui,
            r.min + vec2(312., 36.),
            format!("{total} actividades"),
            15.,
            style.muted,
        );
        if let Some((date, c)) = open {
            self.transition(r, date, true, c);
        } else if !busy && next != day {
            self.day = next;
            ui.ctx().request_repaint();
        }
    }

    fn daily(&mut self, ui: &mut Ui, r: Rect, today: NaiveDate, interactive: bool) {
        let style = self.themes.palette();
        let w = r.width();
        let d = self.day;
        let key = d.to_string();
        let back = button(ui, at(r, 20., 18., 102., 34.), "Volver al mes", false);
        if interactive && (back || ui.input(|i| i.key_pressed(Key::Escape))) {
            self.transition(r, d, false, cell(r, d, offset(d) + d.day() - 1));
            ui.ctx().request_repaint();
            return;
        }
        text(
            ui,
            r.min + vec2(145., 35.),
            format!(
                "{}, {} de {} de {}",
                DAY[d.weekday().num_days_from_monday() as usize],
                d.day(),
                MONTH[d.month0() as usize].to_lowercase(),
                d.year()
            ),
            25.,
            style.ink,
        );
        let mut next = d;
        if button(ui, at(r, w - 210., 18., 90., 34.), "Hoy", true) {
            next = today;
        }
        if Icon::Previous.button(ui, at(r, w - 110., 18., 40., 34.)) {
            next = d.pred_opt().unwrap_or(d);
        }
        if Icon::Next.button(ui, at(r, w - 62., 18., 40., 34.)) {
            next = d.succ_opt().unwrap_or(d);
        }
        let editing = self.edit.is_some();
        ui.painter()
            .rect_filled(at(r, 19., 65., w - 38., 62.), 12., style.panel);
        ui.put(
            at(r, 32., 79., 73., 34.),
            TextEdit::singleline(&mut self.time)
                .char_limit(5)
                .hint_text("HH:MM")
                .vertical_align(Align::Center),
        );
        let title = ui.put(
            at(r, 116., 79., w - 507., 34.),
            TextEdit::singleline(&mut self.title)
                .char_limit(160)
                .hint_text("¿Qué tienes previsto?")
                .vertical_align(Align::Center),
        );
        for (i, c) in style.events.iter().enumerate() {
            let center = r.min + vec2(w - 366. + i as f32 * 27., 96.);
            let b = Rect::from_center_size(center, Vec2::splat(25.));
            let res = ui
                .interact(b, Id::new(("color", i)), Sense::click())
                .on_hover_text(NAMES[i]);
            if res.clicked() {
                self.calendar.color = i;
            }
            ui.painter().circle_filled(center, 8., *c);
            if self.calendar.color == i || res.hovered() {
                ui.painter()
                    .circle_stroke(center, 11., Stroke::new(1.5_f32, style.ink));
            }
        }
        use data::Reminder;
        let controls = at(r, w - 440., 132., 415., 32.);
        ui.allocate_new_ui(UiBuilder::new().max_rect(controls), |ui| {
            ui.horizontal(|ui| {
                ui.label("Recordatorio");
                let mode = &mut self.calendar.reminder;
                let label = match mode {
                    Reminder::Off => "Sin aviso",
                    Reminder::AtEvent => "Al comenzar",
                    Reminder::TenBefore => "10 min antes",
                    Reminder::OneBefore => "1 min antes",
                    Reminder::At(_) => "Hora específica",
                };
                ComboBox::from_id_salt("recordatorio-evento")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(mode, Reminder::Off, "Sin aviso");
                        ui.selectable_value(mode, Reminder::TenBefore, "10 min antes");
                        ui.selectable_value(mode, Reminder::OneBefore, "1 min antes");
                        ui.selectable_value(mode, Reminder::AtEvent, "Al comenzar");
                        if ui
                            .selectable_label(matches!(mode, Reminder::At(_)), "Hora específica")
                            .clicked()
                            && !matches!(mode, Reminder::At(_))
                        {
                            *mode = Reminder::At(self.time.clone());
                        }
                    });
                if let Reminder::At(value) = mode {
                    ui.add(
                        TextEdit::singleline(value)
                            .desired_width(55.)
                            .char_limit(5)
                            .hint_text("HH:MM"),
                    );
                }
            });
        });
        let submit = button(
            ui,
            at(r, w - 128., 79., 96., 34.),
            if editing { "Guardar" } else { "Añadir" },
            true,
        ) || title.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if editing && button(ui, at(r, w - 212., 79., 78., 34.), "Cancelar", false) {
            self.reset();
        }
        if interactive && submit {
            match Event::new(d, &self.time, &self.title) {
                Ok(mut e) => {
                    e.reminder = self.calendar.reminder.clone();
                    if matches!(e.reminder, Reminder::At(_))
                        && !e.reminder.due(&e.date, &e.time).is_some_and(|due| {
                            due <= d.and_time(
                                chrono::NaiveTime::parse_from_str(&e.time, "%H:%M").unwrap(),
                            )
                        })
                    {
                        self.message = "Usa una hora válida hasta el inicio de la actividad".into();
                        return;
                    }
                    e.color = Some(self.calendar.color as u8);
                    let mut events = self.events.clone();
                    if let Some(i) = self.edit {
                        e.done = events[i].done;
                        events[i] = e;
                    } else {
                        events.push(e);
                    }
                    self.commit(events);
                    if !editing && self.message.is_empty() {
                        self.calendar.color = (self.calendar.color + 1) % NAMES.len();
                    }
                }
                Err(error) => {
                    self.message = error;
                    self.chrome.shake(220.);
                }
            }
            ui.ctx().request_repaint();
        }
        let mut hours: [Vec<usize>; 24] = Default::default();
        let mut count = 0;
        let mut done = 0;
        for (i, e) in self
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.date == key)
        {
            let hour = e
                .time
                .split(':')
                .next()
                .and_then(|h| h.parse::<usize>().ok())
                .unwrap_or(0)
                .min(23);
            hours[hour].push(i);
            count += 1;
            done += usize::from(e.done);
        }
        text(
            ui,
            r.min + vec2(23., 149.),
            format!("{done} de {count} completadas"),
            14.,
            style.muted,
        );
        let bar = at(r, 185., 147., 125., 5.);
        ui.painter().rect_filled(bar, 3., style.panel);
        if done > 0 {
            ui.painter().rect_filled(
                at(bar, 0., 0., 125. * done as f32 / count as f32, 5.),
                3.,
                style.accent,
            );
        }
        text(
            ui,
            r.min + vec2(23., 178.),
            &self.message,
            14.,
            style.events[4],
        );
        let mut change = None;
        let mut removed = None;
        let mut pick = None;
        let extra = if self.message.is_empty() { 0. } else { 28. };
        let list = at(r, 19., 170. + extra, w - 38., r.height() - 184. - extra);
        let h = (list.height() / 12.).floor().max(29.);
        ui.allocate_new_ui(UiBuilder::new().max_rect(list), |ui| {
            ScrollArea::vertical()
                .id_salt(("hours", d))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let width = (ui.available_width() - 20.) / 2.;
                    let origin = ui.cursor().min;
                    let mut extent = 0_f32;
                    for col in 0..2 {
                        let mut y = 0.;
                        for hour in col * 12..col * 12 + 12 {
                            let entries = &hours[hour];
                            let height = h * entries.len().max(1) as f32;
                            let row = Rect::from_min_size(
                                origin + vec2(col as f32 * (width + 14.), y),
                                vec2(width, height - 3.),
                            );
                            y += height;
                            ui.painter().rect_filled(
                                row,
                                7.,
                                if hour % 2 == 0 {
                                    style.panel
                                } else {
                                    theme::mix(style.panel, style.bg, 0.65)
                                },
                            );
                            let hour_btn = Rect::from_min_size(
                                row.min,
                                vec2(if entries.is_empty() { width } else { 61. }, h - 3.),
                            );
                            let res =
                                ui.interact(hour_btn, Id::new(("slot", hour)), Sense::click());
                            if res.clicked() {
                                pick = Some(format!("{hour:02}:00"));
                            }
                            text(
                                ui,
                                row.min + vec2(11., (h - 3.) / 2.),
                                format!("{hour:02}:00"),
                                14.,
                                if res.hovered() {
                                    style.accent
                                } else {
                                    style.muted
                                },
                            );
                            if entries.is_empty() && res.hovered() {
                                text(
                                    ui,
                                    row.min + vec2(75., (h - 3.) / 2.),
                                    "Nueva actividad",
                                    14.,
                                    style.accent,
                                );
                            }
                            for (j, &i) in entries.iter().enumerate() {
                                let e = &self.events[i];
                                let center = row.min + vec2(0., h * j as f32 + (h - 3.) / 2.);
                                let c = style.events[index(e)];
                                let card = at(row, 62., j as f32 * h + 2., width - 67., h - 7.);
                                ui.painter().rect_filled(
                                    card,
                                    6.,
                                    theme::mix(style.panel, c, 0.10),
                                );
                                ui.painter().rect_filled(
                                    Rect::from_min_size(card.min, vec2(3., card.height())),
                                    2.,
                                    c,
                                );
                                let status = if e.done { Icon::Done } else { Icon::Pending };
                                if status.button(
                                    ui,
                                    Rect::from_center_size(
                                        center + vec2(80., 0.),
                                        Vec2::splat(20.),
                                    ),
                                ) {
                                    let mut events = self.events.clone();
                                    events[i].done = !e.done;
                                    change = Some(events);
                                }
                                text(ui, center + vec2(96., 0.), &e.time, 13., c);
                                let title_area = Rect::from_center_size(
                                    center + vec2((width + 5.) / 2., 0.),
                                    vec2(width - 279., 26.),
                                );
                                let label = RichText::new(&e.title).size(14.).color(if e.done {
                                    style.muted
                                } else {
                                    style.ink
                                });
                                ui.put(
                                    title_area,
                                    Label::new(if e.done { label.strikethrough() } else { label })
                                        .truncate(),
                                )
                                .on_hover_text(&e.title);
                                let confirm = self.delete == Some(i);
                                let action = |x, width| {
                                    Rect::from_center_size(center + vec2(x, 0.), vec2(width, 26.))
                                };
                                if button(
                                    ui,
                                    action(width - 103., 58.),
                                    if confirm { "Volver" } else { "Editar" },
                                    false,
                                ) {
                                    if confirm {
                                        self.delete = None;
                                    } else {
                                        self.edit = Some(i);
                                        self.title = e.title.clone();
                                        self.time = e.time.clone();
                                        self.calendar.reminder = e.reminder.clone();
                                        self.calendar.color = index(e);
                                        self.message.clear();
                                        self.delete = None;
                                    }
                                }
                                if button(
                                    ui,
                                    action(width - 41., 62.),
                                    if confirm { "Borrar" } else { "Eliminar" },
                                    false,
                                ) {
                                    if confirm {
                                        let mut events = self.events.clone();
                                        events.remove(i);
                                        removed = Some(i);
                                        change = Some(events);
                                    } else {
                                        self.delete = Some(i);
                                    }
                                }
                            }
                        }
                        extent = extent.max(y);
                    }
                    ui.expand_to_include_rect(Rect::from_min_size(
                        origin,
                        vec2(width * 2. + 14., extent),
                    ));
                });
        });
        if let Some(time) = pick {
            self.time = time;
            title.request_focus();
        }
        if let Some(events) = change {
            let draft = self.title.clone();
            let edit = self.edit;
            self.commit(events);
            if self.message.is_empty() && (removed.is_none() || removed != edit) {
                self.title = draft;
                self.edit = edit.map(|i| {
                    if removed.is_some_and(|j| j < i) {
                        i - 1
                    } else {
                        i
                    }
                });
            }
        }
        if next != d {
            self.day = next;
            self.reset();
            ui.ctx().request_repaint();
        }
    }
}
