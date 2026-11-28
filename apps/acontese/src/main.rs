//! AconteseNvidia: o launcher do VIctory (fusão trustno1 + o pacote do VIctory Brasil). Instalação, configurações (as
//! mesmas do menu F1 do jogo, no mesmo arquivo), DLSS e geração de quadros oficiais da NVIDIA e o jogo. A tela é
//! HTML/CSS embutido (WebView2); o resto é Rust. `--play` abre o jogo direto, sem a tela (o reinício pelo F1 usa).

#![windows_subsystem = "windows"]

mod config;
mod launch;
mod nvidia;
mod settings;

use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

const UI: &str = include_str!("../ui/index.html");

enum UserEvent {
    Ipc(String),
}

fn main() {
    let cfg = config::Launcher::load();
    if std::env::args().any(|a| a == "--play") {
        if let Err(e) = launch::play(&cfg) {
            message_box(&e);
        }
        return;
    }
    run_ui(cfg);
}

fn message_box(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("AconteseNvidia"));
    // SAFETY: textos terminados em zero que vivem durante a chamada.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING) };
}

fn run_ui(mut cfg: config::Launcher) {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = match WindowBuilder::new()
        .with_title("AconteseNvidia")
        .with_inner_size(LogicalSize::new(1280.0, 760.0))
        .with_min_inner_size(LogicalSize::new(1060.0, 660.0))
        .with_decorations(false)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => return message_box(&format!("a janela não abriu: {e}")),
    };
    let webview = match WebViewBuilder::new()
        .with_html(UI)
        .with_background_color((7, 4, 13, 255))
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .build(&window)
    {
        Ok(w) => w,
        Err(e) => return message_box(&format!("o WebView2 não abriu ({e}): instale o Microsoft Edge WebView2 Runtime")),
    };
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::UserEvent(UserEvent::Ipc(text)) => {
                let msg: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                match msg["cmd"].as_str().unwrap_or("") {
                    "drag" => drop(window.drag_window()),
                    "min" => window.set_minimized(true),
                    "close" => *control_flow = ControlFlow::Exit,
                    cmd => {
                        let reply = handle(cmd, &msg, &mut cfg);
                        let _ = webview.evaluate_script(&format!("window.__acontese({reply})"));
                    }
                }
            }
            _ => {}
        }
    });
}

/// Um pedido da tela; a resposta é sempre o estado inteiro, com um aviso quando há.
fn handle(cmd: &str, msg: &Value, cfg: &mut config::Launcher) -> Value {
    let toast = match cmd {
        "set" => {
            let (var, value) = (msg["var"].as_str().unwrap_or(""), msg["value"].as_str().unwrap_or(""));
            settings::write(std::path::Path::new(&cfg.menu_file), var, value).err().map(|e| (false, e))
        }
        "reset" => {
            let _ = std::fs::remove_file(&cfg.menu_file);
            Some((true, "Configurações de volta ao padrão.".to_owned()))
        }
        "paths" => {
            let p = &msg["paths"];
            let field = |name: &str, slot: &mut String| {
                if let Some(s) = p[name].as_str() {
                    *slot = s.trim().trim_matches('"').to_owned();
                }
            };
            field("game_dir", &mut cfg.game_dir);
            field("engine", &mut cfg.engine);
            field("data_dir", &mut cfg.data_dir);
            field("cache_dir", &mut cfg.cache_dir);
            field("nvidia_dir", &mut cfg.nvidia_dir);
            field("menu_file", &mut cfg.menu_file);
            Some(match cfg.save() {
                Ok(()) => (true, "Pastas salvas.".to_owned()),
                Err(e) => (false, e),
            })
        }
        "play" => Some(match launch::play(cfg) {
            Ok(text) => (true, format!("Jogo aberto: {text}")),
            Err(e) => (false, e),
        }),
        "open" => {
            if let Some(path) = msg["path"].as_str() {
                let _ = std::process::Command::new("explorer").arg(path).spawn();
            }
            None
        }
        _ => None,
    };
    state(cfg, toast)
}

/// Tudo o que a tela mostra.
fn state(cfg: &config::Launcher, toast: Option<(bool, String)>) -> Value {
    let lines = settings::read(std::path::Path::new(&cfg.menu_file));
    let plan = launch::plan(cfg);
    let groups: Vec<Value> = settings::GROUPS
        .iter()
        .map(|g| {
            let items: Vec<Value> = g
                .items
                .iter()
                .map(|i| {
                    let value = settings::saved(&lines, i.var).unwrap_or(i.values[0].0);
                    json!({ "var": i.var, "label": i.label, "help": i.help, "values": i.values, "value": value })
                })
                .collect();
            json!({ "name": g.name, "items": items })
        })
        .collect();
    let game = cfg.game_exe();
    let engine = std::path::Path::new(&cfg.engine);
    json!({
        "kind": "state",
        "version": env!("CARGO_PKG_VERSION"),
        "paths": cfg,
        "config_file": config::file().to_string_lossy(),
        "checks": {
            "game": [game.is_file(), if game.is_file() { "jogo encontrado".to_owned() } else { format!("falta {}", game.display()) }],
            "engine": [engine.is_file(), if engine.is_file() { "motor pronto".to_owned() } else { format!("falta {}", engine.display()) }],
            "nvidia": [plan.nvidia.is_ok(), match &plan.nvidia { Ok(()) => "DLSS e geração de quadros da NVIDIA (assinados)".to_owned(), Err(e) => e.clone() }],
            "running": launch::game_running(),
        },
        "summary": plan.summary,
        "notes": plan.notes,
        "groups": groups,
        "toast": toast,
    })
}
