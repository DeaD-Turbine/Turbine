//! AconteseNvidia: o launcher do VIctory (fusão trustno1 + o pacote do VIctory Brasil). Instalação, configurações (as
//! mesmas do menu F1 do jogo, no mesmo arquivo), DLSS e geração de quadros oficiais da NVIDIA e o jogo. A tela é
//! HTML/CSS embutido (WebView2); o resto é Rust.
//!
//! Sem argumentos: a tela. `--play`: abre o jogo direto (o "SAVE AND RESTART" do F1 usa). `--nvidia-para <pasta>`:
//! baixa os arquivos da NVIDIA para a pasta e grava o resultado em `<pasta>.resultado.txt` (teste e scripts).

#![windows_subsystem = "windows"]

mod config;
mod dialog;
mod install;
mod launch;
mod net;
mod nvidia;
mod settings;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

const UI: &str = include_str!("../ui/index.html");

enum UserEvent {
    /// Um pedido da tela.
    Ipc(String),
    /// Andamento ou fim de uma tarefa em segundo plano (`finished` no fim).
    Task(Value),
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cfg = config::Launcher::load();
    if args.iter().any(|a| a == "--play") {
        if let Err(e) = launch::play(&cfg) {
            message_box(&e);
        }
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--nvidia-para") {
        let Some(dir) = args.get(i + 1) else { return };
        let dest = PathBuf::from(dir);
        let result = install::nvidia_download(&dest, &mut |_, _, _| {});
        let text = match &result {
            Ok(t) => format!("ok\r\n{t}\r\n"),
            Err(e) => format!("erro\r\n{e}\r\n"),
        };
        let _ = std::fs::write(dest.with_extension("resultado.txt"), text);
        std::process::exit(i32::from(result.is_err()));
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
    let tasks = event_loop.create_proxy();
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
    // Os dados do WebView2 ficam no %LOCALAPPDATA%, não numa pasta ao lado do exe.
    let mut web_context = wry::WebContext::new(Some(config::webview_dir()));
    let webview = match WebViewBuilder::new_with_web_context(&mut web_context)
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
    // Uma tarefa longa por vez (download da NVIDIA ou preparo dos shaders).
    let mut busy: Option<&'static str> = None;
    event_loop.run(move |event, _, control_flow| {
        // O contexto do WebView2 vive enquanto a janela viver.
        let _ = &web_context;
        *control_flow = ControlFlow::Wait;
        let reply = match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
                None
            }
            Event::UserEvent(UserEvent::Task(t)) => {
                if t["finished"].as_bool() == Some(true) {
                    busy = None;
                    let toast = (t["ok"].as_bool() == Some(true), t["text"].as_str().unwrap_or("").to_owned());
                    Some(state(&cfg, Some(toast), busy))
                } else {
                    Some(t)
                }
            }
            Event::UserEvent(UserEvent::Ipc(text)) => {
                let msg: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                match msg["cmd"].as_str().unwrap_or("") {
                    "drag" => drop(window.drag_window()),
                    "min" => window.set_minimized(true),
                    "close" => *control_flow = ControlFlow::Exit,
                    "pick_game" => {
                        let toast = dialog::pick_folder(window.hwnd(), "Escolha a pasta do jogo (a que tem game_scarlett_master.exe)")
                            .map(|dir| {
                                cfg.game_dir = dir;
                                match cfg.save() {
                                    Ok(()) if cfg.game_exe().is_file() => (true, "Pasta do jogo salva.".to_owned()),
                                    Ok(()) => (false, format!("Nessa pasta não há {}", cfg.game_exe().display())),
                                    Err(e) => (false, e),
                                }
                            });
                        return reply_with(&webview, state(&cfg, toast, busy));
                    }
                    "nvidia_get" | "preload" if busy.is_some() => {
                        return reply_with(&webview, state(&cfg, Some((false, "Espere a tarefa em andamento terminar.".to_owned())), busy));
                    }
                    "nvidia_get" => {
                        busy = Some("nvidia");
                        start_nvidia(cfg.clone(), tasks.clone());
                    }
                    "preload" => {
                        busy = Some("preload");
                        start_preload(cfg.clone(), tasks.clone());
                    }
                    cmd => return reply_with(&webview, handle(cmd, &msg, &mut cfg, busy)),
                }
                Some(state(&cfg, None, busy))
            }
            _ => None,
        };
        if let Some(r) = reply {
            reply_with(&webview, r);
        }
    });
}

fn reply_with(webview: &wry::WebView, value: Value) {
    let _ = webview.evaluate_script(&format!("window.__acontese({value})"));
}

/// Baixa os arquivos oficiais da NVIDIA numa thread, mandando o andamento para a tela.
fn start_nvidia(cfg: config::Launcher, tasks: EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || {
        let mut last = std::time::Instant::now() - std::time::Duration::from_secs(1);
        let result = install::nvidia_download(Path::new(&cfg.nvidia_dir), &mut |done, total, text| {
            if last.elapsed().as_millis() >= 120 || done == total {
                last = std::time::Instant::now();
                let _ = tasks.send_event(UserEvent::Task(json!({
                    "kind": "task", "name": "nvidia", "titulo": "Baixando os arquivos oficiais da NVIDIA",
                    "done": done, "total": total, "text": text,
                })));
            }
        });
        let (ok, text) = match result {
            Ok(t) => (true, t),
            Err(e) => (false, format!("Download da NVIDIA: {e}")),
        };
        let _ = tasks.send_event(UserEvent::Task(json!({ "kind": "task", "name": "nvidia", "finished": true, "ok": ok, "text": text })));
    });
}

/// Prepara os shaders pelo motor (`victory preload`) numa thread, mandando o andamento para a tela; no fim, anota no
/// cache que terminou.
fn start_preload(cfg: config::Launcher, tasks: EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || {
        let plan = launch::plan(&cfg);
        let logs = Path::new(&cfg.data_dir).join("logs");
        let _ = std::fs::create_dir_all(&logs);
        let _ = std::fs::create_dir_all(&cfg.cache_dir);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let (engine, cache) = (Path::new(&cfg.engine), Path::new(&cfg.cache_dir));
        let result = if launch::game_running() {
            Err("o motor já está aberto (o jogo ou outro preparo): feche e tente de novo".to_owned())
        } else {
            install::preload(&plan.vars, engine, &cfg.game_dir, cache, logs.join(format!("preload-{stamp}.log")), &mut |p, no_cache, tempo| {
                let _ = tasks.send_event(UserEvent::Task(andamento(p, no_cache, tempo)));
            })
        };
        let (ok, text) = match result {
            Ok((p, no_cache, tempo)) => {
                let (shaders, nao) = p.shaders.unwrap_or((no_cache, 0));
                let pipelines = p.pipelines.unwrap_or(0);
                let mut t = format!("Shaders preparados em {}: {} shaders", duracao(tempo), install::milhar(shaders));
                if nao > 0 {
                    t += &format!(" ({} o motor ainda não traduz)", install::milhar(nao));
                }
                if pipelines == 0 {
                    t += ". Depois da primeira partida, prepare de novo: o jogo anota as pipelines que usa e o preparo as monta antes.";
                } else {
                    t += &format!(" e {} pipelines montadas.", install::milhar(pipelines));
                }
                if let Err(e) = install::marcar_preparo(cache, engine, shaders, nao, pipelines) {
                    t += &format!(" (não deu para anotar o preparo no cache: {e})");
                }
                (true, t)
            }
            Err(e) => (false, format!("Shaders: {e}")),
        };
        let _ = tasks.send_event(UserEvent::Task(json!({ "kind": "task", "name": "preload", "finished": true, "ok": ok, "text": text })));
    });
}

/// O andamento do preparo como a tela mostra: etapa, porcentagem, contagem, tempo e quanto falta. A barra vai em
/// milésimos da etapa; sem fração conhecida (`total` 0), corre sem fim.
fn andamento(p: &install::Preparo, no_cache: u64, tempo: std::time::Duration) -> Value {
    let de = |feitos: u64, total: u64| format!("{} de {} pipelines", install::milhar(feitos), install::milhar(total));
    let (titulo, texto) = match p.fase {
        2 => (
            "Etapa 2 de 3 · montando as pipelines anotadas pelas partidas",
            if p.total == 0 { "nenhuma anotada ainda: a primeira partida anota".to_owned() } else { de(p.feitos, p.total) },
        ),
        3 => (
            "Etapa 3 de 3 · guardando na biblioteca de pipelines",
            if p.total == 0 { "nada para guardar ainda".to_owned() } else { de(p.feitos, p.total) },
        ),
        _ => {
            let shaders = format!("{} shaders no cache", install::milhar(p.feitos.max(no_cache)));
            let texto = if p.a_ler > 0 {
                format!("{shaders} · {} de {} lidos da pasta do jogo", gb(p.lidos.min(p.a_ler)), gb(p.a_ler))
            } else {
                format!("{shaders} · medindo a pasta do jogo…")
            };
            ("Etapa 1 de 3 · traduzindo os shaders do jogo", texto)
        }
    };
    let (done, total) = p.fracao().map_or((0, 0), |f| ((f * 1000.0) as u64, 1000));
    json!({
        "kind": "task", "name": "preload", "titulo": titulo, "text": texto,
        "done": done, "total": total, "segundos": tempo.as_secs(), "resta": p.resta,
    })
}

/// 31.987.654.321 bytes → "29,8 GB" (em GiB, como o Explorador do Windows mostra).
fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1_073_741_824.0).replace('.', ",")
}

/// 845 s → "14 min 05 s".
fn duracao(t: std::time::Duration) -> String {
    let s = t.as_secs();
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min", s / 3600, s / 60 % 60),
    }
}

/// Um pedido da tela; a resposta é sempre o estado inteiro, com um aviso quando há.
fn handle(cmd: &str, msg: &Value, cfg: &mut config::Launcher, busy: Option<&'static str>) -> Value {
    let toast = match cmd {
        "set" => {
            let (var, value) = (msg["var"].as_str().unwrap_or(""), msg["value"].as_str().unwrap_or(""));
            settings::write(Path::new(&cfg.menu_file), var, value).err().map(|e| (false, e))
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
    state(cfg, toast, busy)
}

/// Tudo o que a tela mostra.
fn state(cfg: &config::Launcher, toast: Option<(bool, String)>, busy: Option<&'static str>) -> Value {
    let lines = settings::read(Path::new(&cfg.menu_file));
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
    let engine = Path::new(&cfg.engine);
    // Durante o preparo, a contagem fica com a tarefa (ela já conta a pasta).
    let cache = if busy == Some("preload") {
        (false, "preparando agora…".to_owned())
    } else {
        install::estado_cache(Path::new(&cfg.cache_dir), engine)
    };
    json!({
        "kind": "state",
        "version": env!("CARGO_PKG_VERSION"),
        "paths": cfg,
        "config_file": config::file().to_string_lossy(),
        "busy": busy,
        "checks": {
            "game": [game.is_file(), if game.is_file() { "jogo encontrado".to_owned() } else { format!("falta {}", game.display()) }],
            "engine": [engine.is_file(), if engine.is_file() { "motor pronto".to_owned() } else { format!("falta {}", engine.display()) }],
            "nvidia": [plan.nvidia.is_ok(), match &plan.nvidia { Ok(()) => "DLSS e geração de quadros da NVIDIA (assinados)".to_owned(), Err(e) => e.clone() }],
            "cache": [cache.0, cache.1],
            "running": launch::game_running(),
        },
        "summary": plan.summary,
        "notes": plan.notes,
        "groups": groups,
        "toast": toast,
    })
}
