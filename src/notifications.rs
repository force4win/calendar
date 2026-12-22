use super::*;
use biblioteca::{Mode, Physics, Rect as Bounds, Window};
use chrono::NaiveDateTime;
use std::collections::HashMap;

type Key = (String, String, String, usize, data::Reminder);

pub(super) struct Reminders {
    started: NaiveDateTime,
    decisions: HashMap<Key, Option<NaiveDateTime>>,
    animations: HashMap<Key, Option<Window>>,
    #[cfg(windows)]
    outline: Option<(isize, Vec<[i32; 4]>, i32)>,
}

impl Default for Reminders {
    fn default() -> Self {
        Self {
            started: Local::now()
                .naive_local()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap(),
            decisions: Default::default(),
            animations: HashMap::new(),
            #[cfg(windows)]
            outline: None,
        }
    }
}

use chrono::Timelike;

fn desktop_area(ctx: &Context) -> Rect {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SystemParametersInfoW(action: u32, param: u32, output: *mut i32, flags: u32) -> i32;
            fn GetDpiForSystem() -> u32;
        }
        let mut bounds = [0i32; 4];
        // SPI_GETWORKAREA writes a RECT for the primary monitor in physical pixels.
        if unsafe { SystemParametersInfoW(0x0030, 0, bounds.as_mut_ptr(), 0) } != 0 {
            let scale = unsafe { GetDpiForSystem() } as f32 / 96. * ctx.zoom_factor();
            return Rect::from_min_max(
                pos2(bounds[0] as f32 / scale, bounds[1] as f32 / scale),
                pos2(bounds[2] as f32 / scale, bounds[3] as f32 / scale),
            );
        }
    }
    Rect::from_min_size(
        Pos2::ZERO,
        ctx.input(|i| i.viewport().monitor_size)
            .unwrap_or(vec2(1024., 768.)),
    )
}

impl Reminders {
    pub(super) fn show(&mut self, ctx: &Context, events: &[Event], physics: Physics) {
        let now = Local::now().naive_local();
        let mut counts = HashMap::new();
        let desktop = desktop_area(ctx).shrink(16.);
        let available = desktop.height();
        let capacity = ((available + 8.) / 124.).floor().max(1.) as usize;
        let cards: Vec<_> = events
            .iter()
            .filter_map(|event| {
                let identity = (&event.date, &event.time, &event.title);
                let count = counts.entry(identity).or_insert(0);
                let key = (
                    event.date.clone(),
                    event.time.clone(),
                    event.title.clone(),
                    *count,
                    event.reminder.clone(),
                );
                *count += 1;
                if event.done {
                    return None;
                }
                let due = match self.decisions.get(&key) {
                    Some(value) => (*value)?,
                    None => event.reminder.due(&event.date, &event.time)?,
                };
                if due > now {
                    if let Ok(delay) = (due - now).to_std() {
                        ctx.request_repaint_after(delay);
                    }
                }
                (due >= self.started && due <= now).then_some(key)
            })
            .take(capacity)
            .collect();
        self.animations.retain(|key, _| cards.contains(key));
        if cards.is_empty() {
            #[cfg(windows)]
            {
                self.outline = None;
            }
            return;
        }
        let mut stack = |ctx: &Context, bottom: Pos2| {
            let mut shapes = Vec::with_capacity(cards.len());
            for (index, key) in cards.iter().enumerate() {
                shapes.push(self.card(
                    ctx,
                    key.clone(),
                    physics,
                    now,
                    bottom - vec2(0., index as f32 * 124.),
                ));
            }
            #[cfg(windows)]
            self.clip_popup(&shapes, ctx.pixels_per_point());
        };
        let height = cards.len() as f32 * 124. - 8.;
        let builder = ViewportBuilder::default()
            .with_title("Recordatorio de Ficha")
            .with_position(pos2(desktop.right() - 320., desktop.bottom() - height))
            .with_inner_size([320., height])
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_taskbar(false)
            .with_active(false)
            .with_always_on_top();
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("aviso-ficha"),
            builder,
            |popup, _| {
                stack(popup, popup.screen_rect().right_bottom());
            },
        );
    }

    fn card(
        &mut self,
        ctx: &Context,
        key: Key,
        physics: Physics,
        now: NaiveDateTime,
        corner: Pos2,
    ) -> Rect {
        let animation = self.animations.entry(key.clone()).or_insert_with(|| {
            let full = Bounds::new(0., 0., 320., 116.);
            let seed = Bounds::new(318., 114., 2., 2.);
            let mut motion = Window::new(seed, full, seed);
            motion.set_physics(physics);
            motion.animate_to(Mode::Maximized);
            Some(motion)
        });
        let mut fraction = 1.;
        if let Some(motion) = animation {
            if motion.tick(ctx.input(|i| i.stable_dt.min(0.033))) {
                let [left, _] = motion.sample(0., 0.);
                fraction = (1. - left / 320.).clamp(0., 1.);
                ctx.request_repaint();
            } else {
                *animation = None;
            }
        }
        let size = vec2(320., 116.) * (0.78 + 0.22 * fraction);
        Area::new(Id::new(("recordatorio", &key)))
            .order(Order::Foreground)
            .movable(false)
            .fixed_pos(corner - size)
            .show(ctx, |ui| {
                ui.set_opacity(0.45 + 0.55 * fraction);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                ui.painter().rect_filled(rect, 10., ui.visuals().panel_fill);
                ui.painter()
                    .rect_stroke(rect, 10., ui.visuals().selection.stroke);
                ui.allocate_new_ui(UiBuilder::new().max_rect(rect.shrink(12.)), |ui| {
                    ui.strong(format!("Actividad de las {}", key.1));
                    ui.add(Label::new(&key.2).truncate()).on_hover_text(&key.2);
                    ui.horizontal(|ui| {
                        if ui
                            .button("Snooze")
                            .on_hover_text("Posponer un minuto")
                            .clicked()
                        {
                            self.decisions
                                .insert(key.clone(), Some(now + chrono::Duration::minutes(1)));
                            ctx.request_repaint_of(ViewportId::ROOT);
                            ctx.request_repaint();
                        }
                        if ui.button("Voy").clicked() {
                            self.decisions.insert(key.clone(), None);
                            ctx.request_repaint_of(ViewportId::ROOT);
                            ctx.request_repaint();
                        }
                    });
                });
                rect
            })
            .inner
    }

    #[cfg(windows)]
    fn clip_popup(&mut self, cards: &[Rect], scale: f32) {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn FindWindowExW(
                parent: isize,
                after: isize,
                class: *const u16,
                title: *const u16,
            ) -> isize;
            fn GetWindowThreadProcessId(window: isize, process: *mut u32) -> u32;
            fn SetWindowRgn(window: isize, region: isize, redraw: i32) -> i32;
        }
        #[link(name = "gdi32")]
        unsafe extern "system" {
            fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> isize;
            fn CombineRgn(dst: isize, a: isize, b: isize, mode: i32) -> i32;
            fn DeleteObject(object: isize) -> i32;
        }
        let title: Vec<u16> = "Recordatorio de Ficha\0".encode_utf16().collect();
        let mut window = 0;
        let px = |v: f32| (v * scale).round() as i32;
        let boxes: Vec<_> = cards
            .iter()
            .map(|r| [px(r.left()), px(r.top()), px(r.right()), px(r.bottom())])
            .collect();
        let diameter = px(20.);
        // Limit the native window to the painted cards, including during the entrance animation.
        unsafe {
            loop {
                window = FindWindowExW(0, window, std::ptr::null(), title.as_ptr());
                if window == 0 {
                    return;
                }
                let mut process = 0;
                GetWindowThreadProcessId(window, &mut process);
                if process == std::process::id() {
                    break;
                }
            }
            let shape = (window, boxes, diameter);
            if self.outline.as_ref() == Some(&shape) {
                return;
            }
            let mut union = 0;
            for &[l, t, r, b] in &shape.1 {
                let region = CreateRoundRectRgn(l, t, r + 1, b + 1, diameter, diameter);
                if region == 0 {
                    if union != 0 {
                        DeleteObject(union);
                    }
                    return;
                }
                if union == 0 {
                    union = region;
                } else {
                    let combined = CombineRgn(union, union, region, 2); // RGN_OR
                    DeleteObject(region);
                    if combined == 0 {
                        DeleteObject(union);
                        return;
                    }
                }
            }
            // Windows owns the region after a successful SetWindowRgn.
            if SetWindowRgn(window, union, 1) != 0 {
                self.outline = Some(shape);
            } else {
                DeleteObject(union);
            }
        }
    }
}
