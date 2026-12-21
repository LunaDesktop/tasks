//! Headless-podglądy `luna-tasks` do dokumentacji (bez kompozytora).
//!
//! Uruchom: `cargo run --bin preview`
//! → `docs/images/tasks-{list,search,charts,menu,context,confirm,about,privacy,details}.png`.

use std::cell::RefCell;
use std::error::Error;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use libluna_core::{Rect, Size, Theme};
use libluna_i18n::LunaI18n;
use libluna_render::gpu::GpuRenderer;
use libluna_render::{Renderer, Scene, SoftwareRenderer, TextEngine, TextLayout};
use luna_tasks::app::{App, Confirm};
use luna_tasks::prefs::Prefs;
use luna_tasks::procs::{IoStats, Process, Snapshot, SystemInfo, ThreadInfo};
use luna_tasks::security::{Activity, DecisionRow, Prompt, SecurityData, Status};
use luna_tasks::ui;

const SIZE: Size = Size {
    width: 980.0,
    height: 700.0,
};

fn main() -> Result<(), Box<dyn Error>> {
    let i18n = Rc::new(RefCell::new(luna_tasks::i18n::new("pl")));

    let text = TextEngine::system();
    let dark = Theme::dark();
    let light = Theme::light();

    let mut list = demo_app(&i18n);
    list.selected = Some(4210);
    save(&mut list, &dark, &text, "tasks-list.png")?;

    let mut search = demo_app(&i18n);
    search.activate_search();
    search.search.set_text("web");
    search.recompute();
    search.selected = Some(4312);
    save(&mut search, &light, &text, "tasks-search.png")?;

    let mut charts = demo_app(&i18n);
    charts.show_charts = true;
    charts.selected = Some(4210);
    seed_charts(&mut charts);
    save(&mut charts, &dark, &text, "tasks-charts.png")?;

    let mut menu = demo_app(&i18n);
    let anchor = ui::menu_anchor(&menu, SIZE, &dark, &text);
    menu.open_menu(anchor);
    save(&mut menu, &dark, &text, "tasks-menu.png")?;

    let mut context = demo_app(&i18n);
    context.open_context(4210, Rect::from_xywh(300.0, 170.0, 1.0, 1.0));
    save(&mut context, &dark, &text, "tasks-context.png")?;

    let mut confirm = demo_app(&i18n);
    confirm.selected = Some(4210);
    confirm.confirm = Some(Confirm {
        pid: 4210,
        start_jiffies: 900,
        name: "firefox".to_owned(),
        force: true,
    });
    save(&mut confirm, &dark, &text, "tasks-confirm.png")?;

    let mut about = demo_app(&i18n);
    about.show_about();
    save(&mut about, &light, &text, "tasks-about.png")?;

    let mut privacy = demo_app(&i18n);
    privacy.security = SecurityData {
        enabled: true,
        activities: vec![Activity {
            app: "firefox".into(),
            name: "Firefox".into(),
            caps: vec!["mic".into(), "network".into()],
            pids: vec![4210],
            remote: Some("1.1.1.1:443".into()),
            status: Status::Ask,
        }],
        prompts: vec![Prompt {
            id: "firefox:mic".into(),
            app: "firefox".into(),
            name: "Firefox".into(),
            cap: "mic".into(),
            remote: Some("meet.example.org".into()),
        }],
        decisions: vec![DecisionRow {
            app: "steam".into(),
            allow: false,
            caps: vec!["camera".into()],
        }],
        log: vec!["1796 prompt app=firefox cap=mic".into()],
    };
    privacy.set_tab(luna_tasks::app::Tab::Privacy);
    save(&mut privacy, &dark, &text, "tasks-privacy.png")?;

    let mut details = demo_app(&i18n);
    details.selected = Some(4210);
    details.open_details(4210);
    if let Some(state) = details.details.as_mut() {
        state.threads_total = 48;
        state.threads = [
            (4210, "firefox", 'S', 0, 7.8),
            (4211, "Gecko_IOThread", 'S', 0, 2.1),
            (4212, "TimerThread", 'S', 0, 0.4),
            (4213, "Socket Thread", 'S', 0, 0.9),
            (4214, "Compositor", 'R', 0, 1.6),
            (4215, "DOM Worker", 'S', 0, 0.2),
        ]
        .into_iter()
        .map(|(tid, name, state, nice, cpu)| ThreadInfo {
            tid,
            name: name.to_owned(),
            state,
            cpu_jiffies: 0,
            nice,
            cpu_percent: cpu,
        })
        .collect();
        state.io = Some(IoStats {
            read_bytes: 18_432_000,
            write_bytes: 4_915_200,
        });
    }
    save(&mut details, &dark, &text, "tasks-details.png")?;

    Ok(())
}

fn process(
    pid: u32,
    name: &str,
    user: &str,
    uid: u32,
    cpu: f32,
    rss_kib: u64,
    threads: u32,
) -> Process {
    Process {
        pid,
        ppid: 1,
        name: name.to_owned(),
        cmdline: format!("/usr/bin/{name} --session luna"),
        state: if cpu > 1.0 { 'R' } else { 'S' },
        uid,
        user: user.to_owned(),
        cpu_jiffies: 0,
        start_jiffies: 900,
        rss_kib,
        threads,
        cpu_percent: cpu,
    }
}

fn demo_app(i18n: &Rc<RefCell<LunaI18n>>) -> App {
    let processes = vec![
        process(4210, "firefox", "patryk", 1000, 12.4, 3_600_000, 48),
        process(4312, "Web Content", "patryk", 1000, 6.8, 512_000, 22),
        process(4410, "luna-tasks", "patryk", 1000, 2.1, 48_000, 6),
        process(4477, "luna-shell", "patryk", 1000, 1.4, 96_000, 12),
        process(4021, "selene", "patryk", 1000, 3.6, 148_000, 14),
        process(1201, "pipewire", "patryk", 1000, 0.4, 12_000, 5),
        process(980, "NetworkManager", "root", 0, 0.3, 18_000, 3),
        process(760, "systemd-journald", "root", 0, 0.2, 24_000, 2),
        process(1, "systemd", "root", 0, 0.1, 14_000, 1),
    ];
    let snapshot = Snapshot {
        processes,
        system: SystemInfo {
            cpu_percent: 23.0,
            cpu_count: 8,
            memory_total_kib: 15_980_000,
            memory_available_kib: 9_640_000,
            uptime: Duration::from_secs(38_520),
            load: [0.82, 0.67, 0.54],
        },
        // Przykładowe obciążenie rdzeni — podgląd kolorowych pasków.
        per_core: vec![18.0, 44.0, 6.0, 72.0, 31.0, 9.0, 55.0, 23.0],
        ..Snapshot::default()
    };
    let mut app = App::with_i18n(snapshot, Prefs::default(), Rc::clone(i18n));
    // Długa ścieżka jak w realnym edytorze — podgląd pokazuje łamanie i clip.
    if let Some(firefox) = app
        .snapshot
        .processes
        .iter_mut()
        .find(|process| process.pid == 4210)
    {
        firefox.cmdline = "/home/patryks/.local/zed.app/libexec/zed-editor --existing zed-cli:///tmp/.tmp8y5mUY/socket".to_owned();
    }
    app.uid = 1000;
    app
}

fn seed_charts(app: &mut App) {
    for i in 0..60 {
        let t = i as f32;
        app.charts
            .system_cpu
            .push(0.30 + 0.16 * (t * 0.22).sin() + 0.05 * (t * 0.57).cos());
        app.charts
            .system_memory
            .push(0.36 + 0.03 * (t * 0.11).sin());
        app.charts
            .selected_cpu
            .push(0.10 + 0.07 * (t * 0.31).sin() + 0.03 * (t * 0.9).cos());
    }
    // Kolorowe linie rdzeni w karcie CPU (podgląd dokumentacji).
    app.charts.per_core = (0..8)
        .map(|core| {
            let mut history = luna_tasks::app::ChartHistory::default();
            for i in 0..60 {
                let t = i as f32;
                let phase = core as f32 * 0.9;
                history.push(
                    0.12 + 0.22 * (t * 0.18 + phase).sin().abs()
                        + 0.10 * (t * 0.5 + phase).cos().abs(),
                );
            }
            history
        })
        .collect();
    app.charts.pid = Some(4210);
}

fn save(
    app: &mut App,
    theme: &Theme,
    text: &dyn TextLayout,
    name: &str,
) -> Result<(), Box<dyn Error>> {
    let mut scene = Scene::new();
    ui::paint(app, &mut scene, SIZE, theme, text);

    let width = SIZE.width.round() as u32;
    let height = SIZE.height.round() as u32;
    let png = if std::env::var_os("LUNA_PREVIEW_GPU").is_some() {
        let mut renderer = GpuRenderer::new(width, height)?;
        renderer.draw(&scene, 1.0, theme.colors.window_bg);
        renderer.encode_png().ok_or("nie udało się zakodować PNG")?
    } else {
        let mut renderer = SoftwareRenderer::new(width, height);
        renderer.draw(&scene, 1.0, theme.colors.window_bg);
        renderer.encode_png().ok_or("nie udało się zakodować PNG")?
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/images")
        .join(name);
    std::fs::write(&path, png)?;
    println!("saved {}", path.display());
    Ok(())
}
