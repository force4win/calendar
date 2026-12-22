use super::*;
#[test]
fn leap_month() {
    assert_eq!(
        shift(NaiveDate::from_ymd_opt(2028, 1, 31).unwrap(), true).to_string(),
        "2028-02-29"
    );
}
fn app(path: PathBuf) -> App {
    App {
        reminders: Default::default(),
        opaque_resize: false,
        themes: Default::default(),
        path,
        events: vec![],
        day: NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
        chrome: Chrome::default(),
        physics: Default::default(),
        calendar: Default::default(),
        title: "Reunión".into(),
        time: "10:15".into(),
        edit: None,
        delete: None,
        message: String::new(),
    }
}
#[test]
fn physics_panel_changes_and_saves() {
    let ctx = Context::default();
    let path = std::env::temp_dir().join(format!("ficha-panel-{}.json", std::process::id()));
    let file = path.with_extension("physics");
    let mut a = app(path);
    let frame = |app: &mut App, events: Vec<egui::Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(944., 624.))),
            events,
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| app.draw(ctx));
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some((t.galley.text().to_owned(), t.visual_bounding_rect())),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let press = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let click = |app: &mut App, pos: Pos2| {
        frame(app, vec![egui::Event::PointerMoved(pos)]);
        frame(app, vec![press(pos, true)]);
        frame(app, vec![press(pos, false)]);
    };
    let find = |texts: &[(String, Rect)], name: &str| {
        texts
            .iter()
            .find(|(s, _)| s == name)
            .unwrap_or_else(|| panic!("falta {name}"))
            .1
    };
    frame(&mut a, vec![]);
    click(&mut a, pos2(536., 45.));
    frame(&mut a, vec![]);
    let texts = frame(&mut a, vec![]);
    let row = find(&texts, "Rapidez");
    let at = pos2(row.left() + 220., row.center().y);
    frame(&mut a, vec![egui::Event::PointerMoved(at)]);
    frame(&mut a, vec![press(at, true)]);
    assert!(a.chrome.physics().speed > 1.2);
    assert!(!file.exists());
    frame(&mut a, vec![press(at, false)]);
    assert_eq!(physics::load(&a.path), a.chrome.physics());
    // Restablecer recupera y guarda los valores iniciales.
    let texts = frame(&mut a, vec![]);
    click(&mut a, find(&texts, "Restablecer").center());
    assert_eq!(a.chrome.physics(), Default::default());
    assert_eq!(physics::load(&a.path), Default::default());
    frame(
        &mut a,
        vec![egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let texts = frame(&mut a, vec![]);
    assert!(!texts.iter().any(|(s, _)| s == "Rapidez"));
    std::fs::remove_file(file).unwrap();
}
#[test]
fn agenda_interaction() {
    let ctx = Context::default();
    let path = std::env::temp_dir().join(format!("ficha-ui-{}.json", std::process::id()));
    let mut a = app(path);
    let frame = |app: &mut App, events: Vec<egui::Event>| {
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(944., 624.))),
                events,
                ..Default::default()
            },
            |ctx| app.draw(ctx),
        );
        assert!(!out.shapes.is_empty());
        out.viewport_output[&ViewportId::ROOT].commands.clone()
    };
    let click = |app: &mut App, pos: Pos2| {
        frame(app, vec![egui::Event::PointerMoved(pos)]);
        let mut commands = vec![];
        for pressed in [true, false] {
            commands.extend(frame(
                app,
                vec![egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            ));
        }
        commands
    };
    frame(&mut a, vec![]);
    let r = Rect::from_min_size(pos2(22., 68.), vec2(900., 534.));
    let day = a.day;
    click(&mut a, calendar::cell(r, day, 21).center());
    assert!(a.calendar.daily);
    assert_eq!(a.day, day);
    for _ in 0..55 {
        frame(&mut a, vec![]);
    }
    click(&mut a, pos2(91., 336.));
    assert_eq!(a.time, "03:00");
    a.title = "Reunión".into();
    click(&mut a, pos2(610., 164.));
    click(&mut a, pos2(840., 164.));
    assert_eq!(a.events.len(), 1);
    assert_eq!(a.events[0].color, Some(2));
    assert_eq!(data::load(&a.path).unwrap(), a.events);
    click(&mut a, pos2(121., 338.));
    assert!(a.events[0].done);
    std::fs::remove_file(&a.path).unwrap();
    click(&mut a, pos2(880., 103.));
    assert_eq!(a.day.day(), 22);
    click(&mut a, pos2(84., 103.));
    assert!(!a.calendar.daily);
    for _ in 0..55 {
        frame(&mut a, vec![]);
    }
    click(&mut a, pos2(673., 45.));
    frame(&mut a, vec![]);
    frame(&mut a, vec![egui::Event::PointerMoved(pos2(445., 137.))]);
    assert_eq!(a.themes.palette().theme, theme::Theme::Midnight);
    frame(&mut a, vec![egui::Event::PointerMoved(pos2(652., 137.))]);
    assert_eq!(a.themes.palette().theme, theme::Theme::Paper);
    assert!(!a.path.with_extension("theme").exists());
    click(&mut a, pos2(652., 292.));
    assert_eq!(
        theme::Themes::load(&a.path).palette().theme,
        theme::Theme::Matrix
    );
    std::fs::remove_file(a.path.with_extension("theme")).unwrap();
    let cmds = click(&mut a, pos2(846., 47.));
    assert!(cmds.contains(&ViewportCommand::Maximized(true)));
    click(&mut a, pos2(801., 47.));
    assert!((0..90).any(|_| frame(&mut a, vec![]).contains(&ViewportCommand::Minimized(true))));
    for _ in 0..80 {
        frame(&mut a, vec![]);
    }
    click(&mut a, pos2(891., 47.));
    assert!((0..90).any(|_| frame(&mut a, vec![]).contains(&ViewportCommand::Close)));
}
use eframe::egui;

#[test]
fn desktop_drag_deforms_and_settles() {
    let ctx = Context::default();
    let mut chrome = Chrome::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(944., 624.));
    let mut frame = |events: Vec<egui::Event>, origin: Pos2| {
        let mut input = RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .outer_rect = Some(Rect::from_min_size(origin, screen.size()));
        let out = ctx.run(input, |ctx| {
            let r = chrome.begin(ctx);
            let panel = CentralPanel::default()
                .frame(Frame::none())
                .show(ctx, |ui| {
                    chrome.title_bar(ui, Rect::from_min_size(r.min, vec2(660., 45.)));
                    ui.painter().rect_filled(r, 0., C::WHITE);
                    ui.layer_id()
                });
            chrome.finish(ctx, panel.inner, r);
        });
        let jobs = ctx.tessellate(out.shapes, ctx.pixels_per_point());
        let left = jobs
            .iter()
            .filter_map(|p| match &p.primitive {
                epaint::Primitive::Mesh(m) => Some(m.calc_bounds().left()),
                _ => None,
            })
            .fold(f32::INFINITY, f32::min);
        (
            out.viewport_output[&ViewportId::ROOT].commands.clone(),
            left,
        )
    };
    let start = pos2(100., 100.);
    let p = pos2(200., 45.);
    let press = |pressed| egui::Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let (_, rest) = frame(vec![egui::Event::PointerMoved(p)], start);
    frame(vec![press(true)], start);
    let end = pos2(140., 100.);
    let (commands, left) = frame(vec![egui::Event::PointerMoved(p + vec2(40., 0.))], start);
    assert!(commands.contains(&ViewportCommand::OuterPosition(end)));
    assert!(left < rest - 5.);
    assert!(
        !frame(vec![], end)
            .0
            .iter()
            .any(|c| matches!(c, ViewportCommand::OuterPosition(_)))
    );
    frame(vec![press(false)], end);
    for _ in 0..90 {
        frame(vec![], end);
    }
    assert!((frame(vec![], end).1 - rest).abs() < 0.1);
}

#[test]
fn old_events_load() {
    let e: Event =
        serde_json::from_str(r#"{"date":"2026-12-21","time":"11:00","title":"Café","done":true}"#)
            .unwrap();
    assert_eq!(e.color, None);
    assert!(e.done);
}
