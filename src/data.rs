use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Hash, Eq, Default)]
pub enum Reminder {
    Off,
    AtEvent,
    #[default]
    OneBefore,
    TenBefore,
    At(String),
}

impl Reminder {
    fn legacy() -> Self {
        Self::AtEvent
    }

    pub fn due(&self, date: &str, time: &str) -> Option<chrono::NaiveDateTime> {
        let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
        let start = date.and_time(NaiveTime::parse_from_str(time, "%H:%M").ok()?);
        match self {
            Self::Off => None,
            Self::AtEvent => Some(start),
            Self::OneBefore => start.checked_sub_signed(chrono::Duration::minutes(1)),
            Self::TenBefore => start.checked_sub_signed(chrono::Duration::minutes(10)),
            Self::At(value) => {
                Some(date.and_time(NaiveTime::parse_from_str(value.trim(), "%H:%M").ok()?))
            }
        }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Event {
    #[serde(default = "Reminder::legacy")]
    pub reminder: Reminder,
    pub date: String,
    pub time: String,
    pub title: String,
    pub done: bool,
    #[serde(default)]
    pub color: Option<u8>,
}
impl Event {
    pub fn new(date: NaiveDate, time: &str, title: &str) -> Result<Self, String> {
        let t = NaiveTime::parse_from_str(time.trim(), "%H:%M")
            .map_err(|_| "Usa una hora válida, por ejemplo 09:30")?;
        if title.trim().is_empty() {
            return Err("Escribe el nombre de la actividad".into());
        }
        Ok(Self {
            reminder: Reminder::default(),
            date: date.to_string(),
            time: t.format("%H:%M").to_string(),
            title: title.trim().into(),
            done: false,
            color: None,
        })
    }
}
pub fn load(path: &Path) -> io::Result<Vec<Event>> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e),
    }
}
pub fn save(path: &Path, events: &[Event]) -> io::Result<()> {
    use io::Write;
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(&serde_json::to_vec_pretty(events)?)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, path)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation() {
        let day = NaiveDate::from_ymd_opt(2028, 2, 29).unwrap();
        assert!(Event::new(day, "25:01", "X").is_err());
        assert!(Event::new(day, "09:30", "  ").is_err());
        assert_eq!(Event::new(day, "9:05", " Café ").unwrap().time, "09:05");
    }
    #[test]
    fn roundtrip() {
        let path = std::env::temp_dir().join(format!("ficha-test-{}.json", std::process::id()));
        let events = vec![Event::new(NaiveDate::default(), "18:00", "Música").unwrap()];
        save(&path, &events).unwrap();
        assert_eq!(load(&path).unwrap(), events);
        save(&path, &[]).unwrap();
        assert!(load(&path).unwrap().is_empty());
        fs::remove_file(path).unwrap();
    }
}
