use gtk::prelude::*;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::unix::WindowExtUnix,
    window::WindowBuilder,
};
use webkit2gtk::{CacheModel, HardwareAccelerationPolicy, SettingsExt, WebContextExt, WebViewExt};
use wry::{
    dpi::{LogicalPosition, LogicalSize},
    Rect, WebView, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix,
};

const TOP: f64 = 48.0;
const TABS: f64 = 36.0;
const SIDE: f64 = 56.0;

#[derive(Debug)]
enum UserEvent {
    Go(String),
    Back,
    Forward,
    Reload,
    Theme,
    Dev,
    NewTab,
    Switch(u32),
    Close(u32),
    Title(u32, String),
    Relayout,
    Settings,
    Bookmarks,
    History,
    AddBookmark,
    DelBookmark(String),
    ClearHistory,
    Visited(String),
    Lock(u64),
    LockEnd,
    Blocked(String),
}

struct Tab {
    id: u32,
    title: String,
    view: WebView,
}

static LOCK_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);
const PAUSED: [&str; 9] = [
    "instagram.com", "facebook.com", "tiktok.com", "youtube.com", "twitter.com",
    "x.com", "netflix.com", "twitch.tv", "snapchat.com",
];

fn locked() -> bool {
    match LOCK_UNTIL.lock() {
        Ok(g) => g.map(|t| t > Instant::now()).unwrap_or(false),
        Err(_) => false,
    }
}

fn blocked_host(url: &str) -> Option<String> {
    if !locked() {
        return None;
    }
    let rest = url.split("://").nth(1)?;
    let host = rest
        .split(|c: char| c == '/' || c == '?' || c == ':')
        .next()?
        .trim_start_matches("www.");
    PAUSED
        .iter()
        .find(|d| host == **d || host.ends_with(&format!(".{}", d)))
        .map(|_| host.to_string())
}

fn toast(tabs: &[Tab], active: u32, msg: &str) {
    let m = serde_json::to_string(msg).unwrap();
    if let Some(t) = tabs.iter().find(|x| x.id == active) {
        let _ = t.view.evaluate_script(&format!("window.__toast&&__toast({})", m));
    }
}

fn data_file(n: &str) -> String {
    format!("{}/.orbit_{}.json", std::env::var("HOME").unwrap_or_default(), n)
}

fn read_list(n: &str) -> Vec<serde_json::Value> {
    std::fs::read_to_string(data_file(n))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_list(n: &str, l: &[serde_json::Value]) {
    let _ = std::fs::write(data_file(n), serde_json::to_string(l).unwrap());
}

fn list_page(tpl: &str, n: &str) -> String {
    let data = serde_json::to_string(&read_list(n)).unwrap().replace("</", "<\\/");
    let inner = data.trim_start_matches('[').trim_end_matches(']').to_string();
    tpl.replace("/*DATA*/", &inner)
}

fn normalize(input: &str) -> String {
    let s = input.trim();
    if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("file://") {
        return s.to_string();
    }
    if !s.contains(' ') && (s.contains('.') || s.starts_with("localhost")) {
        return format!("https://{}", s);
    }
    format!("https://duckduckgo.com/?q={}", encode(s))
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn theme_file() -> String {
    format!("{}/.orbit_theme", std::env::var("HOME").unwrap_or_default())
}

fn init_script(dark: bool, dev: bool) -> String {
    format!(
        "window.__orbit={{theme:'{}',dev:{}}};{}",
        if dark { "dark" } else { "light" },
        dev,
        include_str!("../ui/theme.js")
    )
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
    }
}

fn make_tab(
    fixed: &gtk::Fixed,
    id: u32,
    dark: bool,
    dev: bool,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<Tab> {
    let tp = proxy.clone();
    let tq = proxy.clone();
    let tn = proxy.clone();
    let tv = proxy.clone();
    let view = WebViewBuilder::new()
        .with_html(include_str!("../ui/newtab.html"))
        .with_initialization_script(&init_script(dark, dev))
        .with_bounds(rect(SIDE, TOP + TABS, 800.0, 600.0))
        .with_ipc_handler(move |req| {
            let m = req.body().as_str();
            let ev = if m == "dev" {
                Some(UserEvent::Dev)
            } else if m == "theme" {
                Some(UserEvent::Theme)
            } else if let Some(u) = m.strip_prefix("delbm:") {
                Some(UserEvent::DelBookmark(u.to_string()))
            } else if m == "clearhist" {
                Some(UserEvent::ClearHistory)
            } else if let Some(n) = m.strip_prefix("lock:") {
                n.parse().ok().map(UserEvent::Lock)
            } else {
                None
            };
            if let Some(ev) = ev {
                let _ = tq.send_event(ev);
            }
        })
        .with_navigation_handler(move |url| {
            if let Some(h) = blocked_host(&url) {
                let _ = tn.send_event(UserEvent::Blocked(h));
                false
            } else {
                let _ = tv.send_event(UserEvent::Visited(url));
                true
            }
        })
        .with_document_title_changed_handler(move |t| {
            let _ = tp.send_event(UserEvent::Title(id, t));
        })
        .build_gtk(fixed)?;
    let wk = view.webview();
    if let Some(s) = WebViewExt::settings(&wk) {
        s.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Always);
        s.set_enable_webgl(true);
        s.set_enable_page_cache(true);
        s.set_enable_smooth_scrolling(true);
        s.set_enable_developer_extras(dev);
    }
    if let Some(ctx) = WebViewExt::context(&wk) {
        ctx.set_cache_model(CacheModel::WebBrowser);
    }
    Ok(Tab { id, title: "New tab".into(), view })
}

fn place(v: &WebView, x: f64, y: f64, w: f64, h: f64) {
    let _ = v.set_bounds(rect(x, y, w, h));
    let wk = v.webview();
    wk.set_size_request(w.max(1.0) as i32, h.max(1.0) as i32);
    if let Some(parent) = wk.parent() {
        if let Ok(f) = parent.downcast::<gtk::Fixed>() {
            f.move_(&wk, x as i32, y as i32);
        }
    }
}

fn layout(tabs: &[Tab], active: u32, bar: &WebView, side: &WebView, strip: &WebView, w: f64, h: f64) {
    let _ = bar.set_bounds(rect(0.0, 0.0, w, TOP));
    let _ = strip.set_bounds(rect(SIDE, TOP, w - SIDE, TABS));
    let _ = side.set_bounds(rect(0.0, TOP, SIDE, h - TOP));
    for t in tabs {
        place(&t.view, SIDE, TOP + TABS, w - SIDE, h - TOP - TABS);
        let _ = t.view.set_visible(t.id == active);
    }
}

fn push_tabs(strip: &WebView, tabs: &[Tab], active: u32) {
    let list: Vec<serde_json::Value> = tabs
        .iter()
        .map(|t| serde_json::json!({"id": t.id, "title": t.title}))
        .collect();
    let js = format!(
        "window.setTabs&&setTabs({},{})",
        serde_json::to_string(&list).unwrap(),
        active
    );
    let _ = strip.evaluate_script(&js);
}

fn main() -> wry::Result<()> {
    gtk::init().expect("gtk failed to start");
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut dark = std::fs::read_to_string(theme_file()).map(|s| s.trim() != "light").unwrap_or(true);
    let mut dev = false;

    let window = WindowBuilder::new()
        .with_title("Orbit")
        .with_inner_size(tao::dpi::LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .unwrap();

    let fixed = gtk::Fixed::new();
    window.default_vbox().unwrap().pack_start(&fixed, true, true, 0);
    fixed.show_all();

    let init = init_script(dark, dev);

    let p = proxy.clone();
    let bar = WebViewBuilder::new()
        .with_html(include_str!("../ui/toolbar.html"))
        .with_initialization_script(&init)
        .with_bounds(rect(0.0, 0.0, 1200.0, TOP))
        .with_ipc_handler(move |req| {
            let m = req.body().as_str();
            let ev = match m {
                "back" => Some(UserEvent::Back),
                "fwd" => Some(UserEvent::Forward),
                "reload" => Some(UserEvent::Reload),
                "theme" => Some(UserEvent::Theme),
                "bookmark" => Some(UserEvent::AddBookmark),
                "dev" => Some(UserEvent::Dev),
                m if m.starts_with("go:") => Some(UserEvent::Go(m[3..].to_string())),
                _ => None,
            };
            if let Some(ev) = ev {
                let _ = p.send_event(ev);
            }
        })
        .build_gtk(&fixed)?;

    let p2 = proxy.clone();
    let side = WebViewBuilder::new()
        .with_html(include_str!("../ui/sidebar.html"))
        .with_initialization_script(&init)
        .with_bounds(rect(0.0, TOP, SIDE, 752.0))
        .with_ipc_handler(move |req| {
            let ev = match req.body().as_str() {
                "newtab" => Some(UserEvent::NewTab),
                "dev" => Some(UserEvent::Dev),
                "settings" => Some(UserEvent::Settings),
                "bookmarks" => Some(UserEvent::Bookmarks),
                "history" => Some(UserEvent::History),
                _ => None,
            };
            if let Some(ev) = ev {
                let _ = p2.send_event(ev);
            }
        })
        .build_gtk(&fixed)?;

    let p3 = proxy.clone();
    let strip = WebViewBuilder::new()
        .with_html(include_str!("../ui/tabs.html"))
        .with_initialization_script(&init)
        .with_bounds(rect(SIDE, TOP, 1144.0, TABS))
        .with_ipc_handler(move |req| {
            let m = req.body().as_str();
            let ev = if m == "newtab" {
                Some(UserEvent::NewTab)
            } else if let Some(n) = m.strip_prefix("tab:") {
                n.parse().ok().map(UserEvent::Switch)
            } else if let Some(n) = m.strip_prefix("close:") {
                n.parse().ok().map(UserEvent::Close)
            } else {
                None
            };
            if let Some(ev) = ev {
                let _ = p3.send_event(ev);
            }
        })
        .build_gtk(&fixed)?;

    let mut next_id: u32 = 1;
    let mut tabs: Vec<Tab> = vec![make_tab(&fixed, next_id, dark, dev, &proxy)?];
    let mut active: u32 = next_id;

    let rp = proxy.clone();
    std::thread::spawn(move || {
        for ms in [100u64, 250, 500, 1000] {
            std::thread::sleep(Duration::from_millis(ms));
            let _ = rp.send_event(UserEvent::Relayout);
        }
    });

    let first = window.inner_size().to_logical::<f64>(window.scale_factor());
    let mut w = first.width;
    let mut h = first.height;
    layout(&tabs, active, &bar, &side, &strip, w, h);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => {
                *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(150));
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                let l = window.inner_size().to_logical::<f64>(window.scale_factor());
                w = l.width;
                h = l.height;
                layout(&tabs, active, &bar, &side, &strip, w, h);
                push_tabs(&strip, &tabs, active);
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit
            }
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let l = size.to_logical::<f64>(window.scale_factor());
                w = l.width;
                h = l.height;
                layout(&tabs, active, &bar, &side, &strip, w, h);
                push_tabs(&strip, &tabs, active);
            }
            Event::UserEvent(ev) => match ev {
                UserEvent::Go(t) => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.load_url(&normalize(&t));
                    }
                }
                UserEvent::Back => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.evaluate_script("history.back()");
                    }
                }
                UserEvent::Forward => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.evaluate_script("history.forward()");
                    }
                }
                UserEvent::Reload => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.evaluate_script("location.reload()");
                    }
                }
                UserEvent::Relayout => {
                    let l = window.inner_size().to_logical::<f64>(window.scale_factor());
                    w = l.width;
                    h = l.height;
                    layout(&tabs, active, &bar, &side, &strip, w, h);
                    push_tabs(&strip, &tabs, active);
                }
                UserEvent::Lock(mins) => {
                    if locked() {
                        toast(&tabs, active, "Focus lock is already on");
                    } else {
                        if let Ok(mut g) = LOCK_UNTIL.lock() {
                            *g = Some(Instant::now() + Duration::from_secs(mins * 60));
                        }
                        let lp = proxy.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_secs(mins * 60));
                            let _ = lp.send_event(UserEvent::LockEnd);
                        });
                        toast(&tabs, active, &format!("Focus lock is on for {} min", mins));
                    }
                }
                UserEvent::LockEnd => {
                    if let Ok(mut g) = LOCK_UNTIL.lock() {
                        *g = None;
                    }
                    toast(&tabs, active, "Focus lock is over");
                }
                UserEvent::Blocked(host) => {
                    toast(&tabs, active, &format!("{} is paused", host));
                }
                UserEvent::Bookmarks => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.load_html(&list_page(include_str!("../ui/bookmarks.html"), "bookmarks"));
                    }
                }
                UserEvent::History => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.load_html(&list_page(include_str!("../ui/history.html"), "history"));
                    }
                }
                UserEvent::AddBookmark => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let url = tab.view.url().unwrap_or_default();
                        if url.starts_with("http") {
                            let mut l = read_list("bookmarks");
                            if l.iter().any(|b| b["url"] == url) {
                                toast(&tabs, active, "Already in bookmarks");
                            } else {
                                l.push(serde_json::json!({"title": tab.title, "url": url}));
                                write_list("bookmarks", &l);
                                toast(&tabs, active, "Bookmark saved");
                            }
                        } else {
                            toast(&tabs, active, "Open a website first");
                        }
                    }
                }
                UserEvent::DelBookmark(u) => {
                    let mut l = read_list("bookmarks");
                    l.retain(|b| b["url"] != u.as_str());
                    write_list("bookmarks", &l);
                }
                UserEvent::ClearHistory => {
                    write_list("history", &[]);
                }
                UserEvent::Visited(u) => {
                    if u.starts_with("http") {
                        let mut l = read_list("history");
                        if l.last().map(|e| e["url"] != u.as_str()).unwrap_or(true) {
                            let t = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);
                            l.push(serde_json::json!({"url": u, "t": t}));
                            if l.len() > 500 {
                                l.remove(0);
                            }
                            write_list("history", &l);
                        }
                    }
                }
                UserEvent::Settings => {
                    if let Some(tab) = tabs.iter().find(|x| x.id == active) {
                        let _ = tab.view.load_html(include_str!("../ui/settings.html"));
                    }
                }
                UserEvent::NewTab => {
                    next_id += 1;
                    if let Ok(t) = make_tab(&fixed, next_id, dark, dev, &proxy) {
                        tabs.push(t);
                        active = next_id;
                        let rp = proxy.clone();
                        std::thread::spawn(move || {
                            for ms in [30u64, 80, 200, 400] {
                                std::thread::sleep(Duration::from_millis(ms));
                                let _ = rp.send_event(UserEvent::Relayout);
                            }
                        });
                        layout(&tabs, active, &bar, &side, &strip, w, h);
                        push_tabs(&strip, &tabs, active);
                    }
                }
                UserEvent::Switch(id) => {
                    if tabs.iter().any(|t| t.id == id) {
                        active = id;
                        layout(&tabs, active, &bar, &side, &strip, w, h);
                        push_tabs(&strip, &tabs, active);
                    }
                }
                UserEvent::Close(id) => {
                    if tabs.len() > 1 {
                        if let Some(pos) = tabs.iter().position(|t| t.id == id) {
                            let _ = tabs[pos].view.set_visible(false);
                            tabs.remove(pos);
                            if active == id {
                                active = tabs[pos.min(tabs.len() - 1)].id;
                            }
                            layout(&tabs, active, &bar, &side, &strip, w, h);
                            push_tabs(&strip, &tabs, active);
                        }
                    }
                }
                UserEvent::Title(id, title) => {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                        t.title = title;
                        push_tabs(&strip, &tabs, active);
                    }
                }
                UserEvent::Theme => {
                    dark = !dark;
                    let t = if dark { "dark" } else { "light" };
                    let _ = std::fs::write(theme_file(), t);
                    let js = format!("window.setTheme&&setTheme('{}')", t);
                    let _ = bar.evaluate_script(&js);
                    let _ = side.evaluate_script(&js);
                    let _ = strip.evaluate_script(&js);
                    for tab in &tabs {
                        let _ = tab.view.evaluate_script(&js);
                    }
                }
                UserEvent::Dev => {
                    dev = !dev;
                    let rp = proxy.clone();
                    std::thread::spawn(move || {
                        for ms in [100u64, 300, 700, 1200] {
                            std::thread::sleep(Duration::from_millis(ms));
                            let _ = rp.send_event(UserEvent::Relayout);
                        }
                    });
                    let js = format!("window.setDev&&setDev({})", dev);
                    toast(&tabs, active, if dev { "Developer mode is on" } else { "Developer mode is off" });
                    let _ = bar.evaluate_script(&js);
                    let _ = side.evaluate_script(&js);
                    let _ = strip.evaluate_script(&js);
                    for tab in &tabs {
                        if let Some(s) = WebViewExt::settings(&tab.view.webview()) {
                            s.set_enable_developer_extras(dev);
                        }
                        let _ = tab.view.evaluate_script(&js);
                    }

                }
            },
            _ => {}
        }
    });
}
