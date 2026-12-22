use super::*;

fn paint(ui: &Ui, r: Rect, p: theme::Palette) {
    let bar = Rect::from_min_size(r.min, vec2(r.width(), 46.));
    let body = Rect::from_min_max(bar.left_bottom(), r.max);
    let top = 46. / r.height();
    ui.painter().add(grid(bar, 32, 20, |_, _| p.panel));
    ui.painter().add(grid(body, 32, 20, |u, v| {
        p.background(u, lerp(top..=1., v))
    }));
    p.decoration(ui, body);
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        if self.opaque_resize {
            Rgba::from(self.themes.palette().bg).to_array()
        } else {
            [0.; 4]
        }
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
impl App {
    pub(super) fn draw(&mut self, ctx: &Context) {
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            self.reminders
                .show(ctx, &self.events, self.chrome.physics());
            return;
        }
        self.themes.apply(ctx);
        let p = self.themes.palette();
        let r = self.chrome.begin(ctx);
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        ctx.request_repaint_after(std::time::Duration::from_secs(30));
        let result = CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                paint(ui, r, p);
                let bar = Rect::from_min_size(r.min, vec2(r.width() - 478., 46.));
                self.chrome.title_bar(ui, bar);
                text(
                    ui,
                    bar.left_center() + vec2(24., 0.),
                    "F I C H A    /    Agenda diaria",
                    17.,
                    p.accent,
                );
                let control = |offset, width| {
                    Rect::from_center_size(
                        pos2(r.right() - offset, bar.center().y),
                        vec2(width, 31.),
                    )
                };
                self.physics.selector(
                    ui,
                    control(386., 40.),
                    &mut self.chrome,
                    &mut self.themes,
                    &self.path,
                );
                self.themes.selector(ui, control(246., 184.), &self.path);
                if Icon::Minimize.button(ui, control(121., 40.)) {
                    self.chrome.minimize(ctx);
                }
                if (if max { Icon::Restore } else { Icon::Maximize }).button(ui, control(76., 40.))
                {
                    self.chrome.toggle(ctx);
                }
                if Icon::Close.button(ui, control(31., 40.)) {
                    self.chrome.close(ctx);
                }
                self.content(
                    ui,
                    Rect::from_min_max(r.min + vec2(0., 46.), r.max),
                    Local::now().date_naive(),
                );
                ui.layer_id()
            });
        self.chrome.finish(ctx, result.inner, r);
        self.reminders
            .show(ctx, &self.events, self.chrome.physics());
        self.opaque_resize = max && !self.chrome.is_contracting();
    }
}
