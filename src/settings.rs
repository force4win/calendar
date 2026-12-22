use super::*;
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Default)]
pub struct General {
    pub holidays: BTreeSet<String>,
    date: String,
    message: String,
    folder: Option<String>,
    #[cfg(windows)]
    startup: bool,
}

impl General {
    fn archive(
        &mut self,
        file: &Path,
        path: &Path,
        chrome: &mut Chrome,
        themes: &mut theme::Themes,
        export: bool,
    ) -> std::io::Result<()> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Config {
            version: u8,
            tema: theme::Theme,
            festivos: BTreeSet<String>,
            rapidez: f32,
            amortiguacion: f32,
            elasticidad: f32,
            inicio_windows: bool,
        }
        if !file.is_absolute() {
            return Err(std::io::Error::other(
                "Indica una carpeta con ruta absoluta.",
            ));
        }
        let p = chrome.physics();
        if export {
            let config = Config {
                version: 1,
                tema: themes.chosen,
                festivos: self.holidays.clone(),
                rapidez: p.speed,
                amortiguacion: p.damping,
                elasticidad: p.elasticity,
                #[cfg(windows)]
                inicio_windows: startup::registered(),
                #[cfg(not(windows))]
                inicio_windows: false,
            };
            fs::create_dir_all(file.parent().unwrap())?;
            let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
            fs::write(&tmp, serde_json::to_vec_pretty(&config)?)?;
            return fs::rename(tmp, file);
        }
        let config: Config = serde_json::from_slice(&fs::read(file)?)?;
        let physics = biblioteca::Physics {
            speed: config.rapidez,
            damping: config.amortiguacion,
            elasticity: config.elasticidad,
        };
        if config.version != 1
            || physics != physics.clamped()
            || config.festivos.iter().any(|d| {
                NaiveDate::parse_from_str(d, "%Y-%m-%d").map_or(true, |date| date.to_string() != *d)
            })
        {
            return Err(std::io::Error::other(
                "Configuración incompatible o inválida.",
            ));
        }
        physics::save(path, physics)?;
        chrome.set_physics(physics);
        themes.save(path, config.tema)?;
        fs::write(
            path.with_extension("holidays"),
            serde_json::to_vec_pretty(&config.festivos)?,
        )?;
        self.holidays = config.festivos;
        #[cfg(windows)]
        if startup::registered() != config.inicio_windows {
            startup::set(config.inicio_windows)?;
            self.refresh_startup();
        }
        Ok(())
    }

    pub fn transfer(
        &mut self,
        ui: &mut Ui,
        path: &Path,
        chrome: &mut Chrome,
        themes: &mut theme::Themes,
    ) {
        ui.separator();
        ui.label("Carpeta de copia · ficha-config.json");
        let folder = self.folder.get_or_insert_with(|| {
            path.parent()
                .unwrap_or(Path::new("."))
                .display()
                .to_string()
        });
        ui.text_edit_singleline(folder);
        let file = Path::new(folder.trim()).join("ficha-config.json");
        ui.horizontal(|ui| {
            for (label, export) in [("Exportar", true), ("Importar", false)] {
                if ui.button(label).clicked() {
                    self.message = match self.archive(&file, path, chrome, themes, export) {
                        Ok(()) => if export {
                            "Configuración exportada."
                        } else {
                            "Configuración importada."
                        }
                        .into(),
                        Err(err) => format!("Error al {}: {err}", label.to_lowercase()),
                    };
                }
            }
        });
    }
    pub fn load(path: &Path) -> Self {
        let mut settings = Self::default();
        match fs::read(path.with_extension("holidays")) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(days) => settings.holidays = days,
                Err(_) => settings.message = "No se pudieron leer los festivos guardados.".into(),
            },
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => settings.message = e.to_string(),
            _ => {}
        }
        settings
    }

    pub fn refresh_startup(&mut self) {
        #[cfg(windows)]
        {
            self.startup = startup::registered();
        }
    }

    pub fn controls(&mut self, ui: &mut Ui, path: &Path) {
        #[cfg(windows)]
        if ui
            .checkbox(&mut self.startup, "Iniciar Ficha al entrar en Windows")
            .changed()
        {
            if let Err(e) = startup::set(self.startup) {
                self.refresh_startup();
                self.message = format!("No se pudo cambiar el inicio automático: {e}");
            }
        }
        ui.label("Días festivos");
        let mut change = None;
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.date)
                    .hint_text("AAAA-MM-DD")
                    .desired_width(110.),
            );
            if ui.button("Añadir festivo").clicked() {
                match NaiveDate::parse_from_str(self.date.trim(), "%Y-%m-%d") {
                    Ok(date) => change = Some((date.to_string(), true)),
                    Err(_) => {
                        self.message = "Escribe una fecha válida en formato AAAA-MM-DD.".into()
                    }
                }
            }
        });
        ScrollArea::vertical().max_height(92.).show(ui, |ui| {
            for date in &self.holidays {
                ui.horizontal(|ui| {
                    ui.label(date);
                    if ui.small_button("Quitar").clicked() {
                        change = Some((date.clone(), false));
                    }
                });
            }
        });
        if let Some((date, add)) = change {
            let mut next = self.holidays.clone();
            if add {
                next.insert(date);
            } else {
                next.remove(&date);
            }
            let file = path.with_extension("holidays");
            let result = (|| -> std::io::Result<()> {
                if let Some(parent) = file.parent() {
                    fs::create_dir_all(parent)?;
                }
                let tmp = path.with_extension(format!("holidays.{}.tmp", std::process::id()));
                fs::write(&tmp, serde_json::to_vec_pretty(&next)?)?;
                fs::rename(tmp, file)
            })();
            match result {
                Ok(()) => {
                    self.holidays = next;
                    self.date.clear();
                    self.message.clear();
                }
                Err(e) => self.message = format!("No se pudieron guardar los festivos: {e}"),
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
    }
}

#[cfg(windows)]
mod startup {
    use std::{io, os::windows::process::CommandExt, process::Command};
    const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    fn registry(action: &str) -> Command {
        let mut cmd = Command::new("reg.exe");
        cmd.creation_flags(0x08000000)
            .args([action, RUN, "/v", "Ficha"]);
        cmd
    }
    pub fn registered() -> bool {
        registry("query").output().is_ok_and(|r| r.status.success())
    }
    pub fn set(enabled: bool) -> io::Result<()> {
        let mut cmd = registry(if enabled { "add" } else { "delete" });
        if enabled {
            let path = std::env::current_exe()?;
            let mut quoted = std::ffi::OsString::from("\"");
            quoted.push(path);
            quoted.push("\"");
            cmd.args(["/t", "REG_SZ", "/d"]).arg(quoted);
        }
        let result = cmd.arg("/f").output()?;
        if result.status.success() {
            Ok(())
        } else {
            Err(io::Error::other("Windows rechazó el cambio"))
        }
    }
}
