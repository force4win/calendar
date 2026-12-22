use eframe::egui::*;

#[derive(Clone, Copy)]
pub enum Icon {
    Settings,
    Minimize,
    Maximize,
    Restore,
    Close,
    Previous,
    Next,
    Pending,
    Done,
    Agenda,
}

impl Icon {
    fn png(self) -> (&'static str, &'static [u8]) {
        match self {
            Self::Settings => (
                "Configuración",
                include_bytes!("../assets/icons/settings/icon6.png"),
            ),
            Self::Minimize => (
                "Minimizar",
                include_bytes!("../assets/icons/minimize/icon5.png"),
            ),
            Self::Maximize => (
                "Maximizar",
                include_bytes!("../assets/icons/maximize/icon5.png"),
            ),
            Self::Restore => (
                "Restaurar",
                include_bytes!("../assets/icons/restore/icon5.png"),
            ),
            Self::Close => ("Cerrar", include_bytes!("../assets/icons/close/icon5.png")),
            Self::Previous => (
                "Anterior",
                include_bytes!("../assets/icons/previous/icon5.png"),
            ),
            Self::Next => (
                "Siguiente",
                include_bytes!("../assets/icons/next/icon5.png"),
            ),
            Self::Pending => (
                "Marcar como completada",
                include_bytes!("../assets/icons/pending/icon5.png"),
            ),
            Self::Done => (
                "Marcar como pendiente",
                include_bytes!("../assets/icons/done/icon5.png"),
            ),
            Self::Agenda => ("Ficha", include_bytes!("../assets/icons/icon5.png")),
        }
    }
    pub fn data(self) -> IconData {
        eframe::icon_data::from_png_bytes(self.png().1).expect("PNG de la agenda inválido")
    }
    pub fn texture(self, ctx: &Context) -> TextureHandle {
        let label = self.png().0;
        let id = Id::new(("ficha.icon5", label));

        ctx.data(|d| d.get_temp::<TextureHandle>(id))
            .unwrap_or_else(|| {
                let data = self.data();
                let image = ColorImage::from_rgba_unmultiplied(
                    [data.width as usize, data.height as usize],
                    &data.rgba,
                );
                let handle = ctx.load_texture(label, image, TextureOptions::LINEAR);
                ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
                handle
            })
    }
    pub fn button(self, ui: &mut Ui, rect: Rect) -> bool {
        let label = self.png().0;
        let texture = self.texture(ui.ctx());
        let status = matches!(self, Self::Pending | Self::Done);
        let image = Image::new((texture.id(), Vec2::splat(if status { 18. } else { 16. })));
        let image = if ui.visuals().dark_mode || matches!(self, Self::Done) {
            image
        } else {
            image.tint(ui.visuals().text_color())
        };
        let response = ui.put(rect, Button::image(image).frame(!status).rounding(8.));
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
        response.on_hover_text(label).clicked()
    }
}

#[test]
fn png_assets_decode() {
    use Icon::*;
    for icon in [
        Minimize, Maximize, Restore, Close, Previous, Next, Pending, Done, Agenda, Settings,
    ] {
        let image = icon.data();
        assert_eq!(image.rgba.len(), (4 * image.width * image.height) as usize);
        assert!(image.rgba.chunks_exact(4).any(|p| p[3] > 0));
    }
}

#[test]
fn icon_filenames_follow_policy() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    assert!(root.join("icon5.png").is_file());
    for entry in std::fs::read_dir(&root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            let name = if path == root.join("settings") {
                "icon6.png"
            } else {
                "icon5.png"
            };
            assert!(path.join(name).is_file(), "{}", path.display());
            for file in std::fs::read_dir(path).unwrap() {
                assert_eq!(file.unwrap().file_name(), name);
            }
        } else {
            assert_eq!(path.file_name().unwrap(), "icon5.png");
        }
    }
}
