//! Abrir o jogo: as variáveis que o `victory play` do fork põe (play.rs SETTINGS), o nosso pacote da thread de envio,
//! o que o usuário escolheu (o mesmo arquivo do menu F1), DLSS e geração de quadros oficiais da NVIDIA quando os 8
//! arquivos estão lá e assinados pela NVIDIA, e `victory.exe run <jogo> --execute`. Porte do `jogar_trustno1.ps1`.

use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::config::Launcher;
use crate::settings;

/// Sem janela de console para os processos que o launcher abre.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Os SETTINGS do `victory play` do fork (play.rs:55-103), as texturas a 86% (o que ele põe), o `UPLOAD_LOW=0`
/// (KNOWN_ISSUES Y), log só de avisos e o nosso pacote da thread de envio.
#[rustfmt::skip]
const DEFAULTS: &[(&str, &str)] = &[
    ("VICTORY_THIN", "1"), ("VICTORY_JOIN_PARTS", "8"), ("VICTORY_RELAY", "2"), ("VICTORY_RELAY_COPY", "1"),
    ("VICTORY_WIDE_BACK", "1"), ("VICTORY_CARD_REHASH_RUNS", "1"), ("VICTORY_JOIN_COPIES", "1"), ("VICTORY_CARD_STEPS", "2"),
    ("VICTORY_CARD_AWAKE", "1"), ("VICTORY_CARD_BUFFERS_MIN_KB", "64"), ("VICTORY_INDIRECT_WINDOW", "1"),
    ("VICTORY_INDIRECT_BATCH", "2"), ("VICTORY_UPLOAD_AHEAD", "1"), ("VICTORY_SHOW_AFTER", "1"), ("VICTORY_MAP_THREADS", "1"),
    ("VICTORY_WC_NO_BACK", "1"), ("VICTORY_WC_NO_BACK_MIN_KB", "1024"), ("VICTORY_SOFT_VIEWS", "copies"),
    ("VICTORY_TEXTURE_POOL", "1"), ("VICTORY_RIPE_BLOCKS", "0"), ("VICTORY_TEXTURE_NO_WAIT", "1"), ("VICTORY_TEXTURE_CATCHUP", "0"),
    ("VICTORY_TEXTURE_STAGE_MS", "16"), ("VICTORY_LEVELS_ON_DEMAND", "0"), ("VICTORY_PRELUDE_UPLOADS", "1"),
    ("VICTORY_SHOW_NEW_LATER", "1"), ("VICTORY_POOL_SMALL", "0"), ("VICTORY_TABLED_REREAD", "1"), ("VICTORY_QUEUE_HOST_TEXTURES", "0"),
    ("VICTORY_HEAP_SYNC_FIRST", "1"), ("VICTORY_SYNC_IN_PLACE", "1"), ("VICTORY_SPANS_QUICK", "1"), ("VICTORY_SYNC_FINE", "1"),
    ("VICTORY_HEAP_SYNC_AT_SUBMIT", "1"), ("VICTORY_AMBIENT", "0.8"), ("VICTORY_AMBIENT_AIR", "1.5"), ("VICTORY_AMBIENT_SPECULAR", "1"),
    ("VICTORY_EARLY_DEPTH", "1"), ("VICTORY_LEAVE_OUT", "02384a60fda6f2d0,731a39171b568298"), ("VICTORY_PIPELINE_BOOK", "1"),
    ("VICTORY_TEXTURE_ROOM_PERCENT", "86"), ("VICTORY_UPLOAD_LOW", "0"), ("VICTORY_LOG", "warn"),
    // A trava de 14 fps com a geração de quadros é o modo de baixa latência do Reflex dormindo no Present (10-19 ms
    // por quadro na RTX 4060 Ti); sem ele a geração segue (2x e 3x medidos). E o hash de texturas mais espaçado.
    ("VICTORY_REFLEX", "0"), ("VICTORY_TEXTURE_RARE_HASH", "1"),
    // Do `victory play` novo do VIctory-NVIDIA (f4608f0): as passadas de textura do quadro juntas, as threads
    // ajudantes acordadas no começo de cada envio e acima da prioridade normal, e a pilha de memória (skornuta):
    // slots de textura sem uso devolvidos, alocadores velhos trocados, buffers pequenos dividindo a memória da placa.
    ("VICTORY_TEXSPK_PASS_MS", "8"), ("VICTORY_PASSES_HOT", "1"), ("VICTORY_HELPER_PRIORITY", "1"),
    ("VICTORY_SLOT_EVICT", "1"), ("VICTORY_ALLOCATOR_TRIM", "1"), ("VICTORY_BUDGET_PACK", "1"),
    ("VICTORY_LAND_ASIDE", "1"), ("VICTORY_LIST_CLOSED_POOL", "1"),
];

/// Quantos segundos a primeira partida de um motor novo joga antes de reiniciar sozinha (o `WARMUP_SECONDS` do
/// play.rs do fork): com a geração de quadros pronta, a primeira partida de um exe novo fica presa em 14 fps
/// (#515, #574 do VIctory-NVIDIA), e as seguintes não.
const WARMUP_SECONDS: u32 = 10;

/// A marca de que este motor (o arquivo, pelo tamanho e pela data) já teve a partida de aquecimento:
/// `<dados>\warmed\<16 hex>`. `None`: o arquivo não pôde ser lido.
fn warmup_mark(data_dir: &Path, engine: &Path) -> Option<std::path::PathBuf> {
    use std::hash::{Hash, Hasher};
    let meta = std::fs::metadata(engine).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    meta.len().hash(&mut h);
    meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos().hash(&mut h);
    Some(data_dir.join("warmed").join(format!("{:016x}", h.finish())))
}

/// Onde o jogador põe o DLL do MFG Unlocker: `<dados>\mfg-unlocker\MFGUnlocker.dll`.
fn mfg_dll(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("mfg-unlocker").join("MFGUnlocker.dll")
}

/// Do arquivo de configurações nunca valem: o que baixa ou carrega coisa de terceiros (MFG Unlocker, FSR da AMD,
/// SDKs), o que só o launcher decide (DLSS, geração de quadros, pastas) e as escolhas do menu (`MENU_*`), tratadas à parte.
fn forbidden(var: &str) -> bool {
    let rest = var.trim_start_matches("VICTORY_");
    ["DLSS", "FRAMEGEN", "FSR_", "MFG_UNLOCKER", "WARMUP_", "MENU_"].iter().any(|p| rest.starts_with(p))
        || [
            "STREAMLINE_DIR", "FIDELITYFX_DIR", "PC_DXC", "LIGHT_PROBE", "TEXTURE_STORE", "RECORD", "PRELOAD", "GAME_DIR", "CACHE_DIR",
            "DATA_DIR", "KEYS",
        ]
        .contains(&rest)
}

pub struct Plan {
    pub vars: BTreeMap<String, String>,
    pub console: String,
    pub summary: String,
    pub notes: Vec<String>,
    /// DLSS e geração de quadros: `Ok` com os arquivos da NVIDIA conferidos, ou o motivo de estarem desligados.
    pub nvidia: Result<(), String>,
}

/// As variáveis e o console desta partida.
/// O arquivo de configurações de uma instalação nova: o que a RTX 4060 Ti 8 GB joga (DLSS desempenho, geração de
/// quadros 3x pelo MFG Unlocker, Series S de 1080 para 1440).
const STARTER: &[(&str, &str)] = &[
    ("VICTORY_MENU_DLSS", "performance"), ("VICTORY_FULLSCREEN", "1"), ("VICTORY_MENU_FG_TYPE", "dlss"),
    ("VICTORY_MENU_RES", "1080to1440"), ("VICTORY_MENU_CONSOLE", "series-s"), ("VICTORY_LOG", "info"),
    ("VICTORY_TEXTURE_ROOM_PERCENT", "80"), ("VICTORY_AMBIENT", "0.5"), ("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "1536"),
    ("VICTORY_SAMPLED_MARKS", "1"), ("VICTORY_SAMPLED_EVICT", "0"), ("VICTORY_PRELOAD_JOBS", "28"),
    ("VICTORY_TEXTURE_RARE_HASH", "1"), ("VICTORY_REFLEX", "0"), ("VICTORY_MFG_UNLOCKER", "1"), ("VICTORY_DLSS_PRESET", ""),
    ("VICTORY_MENU_FRAMEGEN", "3"), ("VICTORY_AMBIENT_AIR", "1"), ("VICTORY_WATER_LIGHT", "0"),
];

pub fn plan(cfg: &Launcher) -> Plan {
    let menu = Path::new(&cfg.menu_file);
    if !menu.exists() {
        for (k, x) in STARTER {
            let _ = settings::write(menu, k, x);
        }
    }
    let lines = settings::read(menu);
    let get = |k: &str| settings::saved(&lines, k);
    let mut v: BTreeMap<String, String> = DEFAULTS.iter().map(|(k, x)| ((*k).to_owned(), (*x).to_owned())).collect();
    let set = |v: &mut BTreeMap<String, String>, k: &str, x: &str| drop(v.insert(k.to_owned(), x.to_owned()));
    let mut notes = Vec::new();
    let console = if get("VICTORY_MENU_CONSOLE") == Some("series-x") { "series-x" } else { "series-s" };
    let fps = get("VICTORY_MENU_FPS").and_then(|f| f.parse::<u32>().ok()).filter(|f| (1..=1000).contains(f)).unwrap_or(1000);
    set(&mut v, "VICTORY_FRAME_INTERVAL_US", &((1_000_000.0 / f64::from(fps)).round() as u64).to_string());
    let res = get("VICTORY_MENU_RES").filter(|r| ["1440", "1080to1440", "4k"].contains(r)).unwrap_or("1440");
    if console == "series-x" {
        match res {
            "1440" => set(&mut v, "VICTORY_NATIVE_1440P", "1"),
            "1080to1440" => set(&mut v, "VICTORY_RENDER_1080P", "1"),
            _ => {}
        }
    }
    // DLSS e geração de quadros oficiais (como o play.rs:288-309 do fork).
    let nvidia = crate::nvidia::check(Path::new(&cfg.nvidia_dir));
    let (mut dlss, mut fg, mut fg_type) = ("off", 0u32, "auto");
    if nvidia.is_ok() {
        dlss = get("VICTORY_MENU_DLSS")
            .filter(|d| ["quality", "balanced", "performance", "dlaa", "ultraperformance", "off"].contains(d))
            .unwrap_or("quality");
        // 2x a 6x, como o F1 do jogo: o motor pede à placa o máximo que ela gera e usa no máximo isso
        // (`streamline.rs` `num_frames_to_generate_max`: 2x numa RTX 40, até 6x numa RTX 50).
        fg = get("VICTORY_MENU_FRAMEGEN").and_then(|f| f.parse::<u32>().ok()).unwrap_or(2).min(6);
        if fg == 1 {
            fg = 2;
        }
        match get("VICTORY_MENU_FG_TYPE") {
            Some("fsr") => notes.push("FSR 3 pede arquivos da AMD, que não estão instalados: usando o da NVIDIA".to_owned()),
            Some("dlss") => fg_type = "dlss",
            _ => {}
        }
        if dlss == "off" {
            fg = 0;
        } else {
            set(&mut v, "VICTORY_DLSS", "1");
            set(&mut v, "VICTORY_DLSS_MODE", dlss);
            set(&mut v, "VICTORY_STREAMLINE_DIR", &cfg.nvidia_dir);
            set(&mut v, "VICTORY_FRAMEGEN", "1");
            set(&mut v, "VICTORY_FRAMEGEN_X", &fg.to_string());
            // O frame gen ocupa 1,5–2 GB de VRAM.
            set(&mut v, "VICTORY_TEXTURE_ROOM_PERCENT", if fg >= 2 { "80" } else { "86" });
        }
    }
    // As chaves da camada que o arquivo tem, por cima dos padrões.
    let mut mfg = false;
    for (k, x) in &lines {
        if k.starts_with("VICTORY_MENU_") {
            continue;
        }
        if k == "VICTORY_DLSS_PRESET" {
            if dlss != "off" && ["", "j", "k", "l", "m"].contains(&x.as_str()) {
                if x.is_empty() { v.remove(k) } else { v.insert(k.clone(), x.clone()) };
            }
            continue;
        }
        if k == "VICTORY_TEXTURE_ROOM_PERCENT" {
            if x.parse::<u32>().is_ok_and(|p| (50..=97).contains(&p)) {
                v.insert(k.clone(), x.clone());
            }
            continue;
        }
        // MFG Unlocker (o mod de github.com/dashdogy/MFG-Unlocker, que libera mais de 2x numa RTX 40): só o DLL
        // que o jogador pôs na pasta de dados, nunca baixado nem ao lado do motor; o arquivo não escolhe o caminho.
        if k == "VICTORY_MFG_UNLOCKER" {
            if x == "1" && fg >= 2 {
                let dll = mfg_dll(Path::new(&cfg.data_dir));
                if dll.is_file() {
                    set(&mut v, "VICTORY_MFG_UNLOCKER_DLL", &dll.to_string_lossy());
                    mfg = true;
                } else {
                    notes.push(format!(
                        "MFG Unlocker ligado, mas falta {}: baixe o MFGUnlocker-v1.7.2.zip em github.com/dashdogy/MFG-Unlocker/releases e ponha o MFGUnlocker.dll ali",
                        dll.display()
                    ));
                }
            }
            continue;
        }
        if forbidden(k) {
            notes.push(format!("{k} gravada no arquivo, mas bloqueada"));
            continue;
        }
        if x.is_empty() { v.remove(k) } else { v.insert(k.clone(), x.clone()) };
    }
    // A primeira partida deste motor com a geração de quadros pronta: joga um pouco e reinicia sozinha uma vez
    // (o motor grava a marca antes de reiniciar pelo `--play`, que então não aquece de novo).
    if v.get("VICTORY_FRAMEGEN").is_some_and(|x| x == "1")
        && let Some(mark) = warmup_mark(Path::new(&cfg.data_dir), Path::new(&cfg.engine))
    {
        if mark.exists() {
            v.remove("VICTORY_WARMUP_RESTART");
        } else {
            if let Some(dir) = mark.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            set(&mut v, "VICTORY_WARMUP_RESTART", &WARMUP_SECONDS.to_string());
            set(&mut v, "VICTORY_WARMUP_MARK", &mark.to_string_lossy());
            notes.push(format!("primeira partida deste motor: reinicia sozinha {WARMUP_SECONDS} s depois de entrar no mundo"));
        }
    }
    // Para o menu F1: onde gravar, como reiniciar (este launcher, `--play`) e o que mostrar como escolha atual.
    let me = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let (fg_text, fps_text) = (fg.to_string(), fps.to_string());
    for (k, x) in [
        ("VICTORY_MENU_FILE", cfg.menu_file.as_str()),
        ("VICTORY_MENU_PLAY", me.as_str()),
        ("VICTORY_MENU_ARGS", "--play"),
        ("VICTORY_MENU_CONSOLE", console),
        ("VICTORY_MENU_RES", res),
        ("VICTORY_MENU_DLSS", dlss),
        ("VICTORY_MENU_FRAMEGEN", fg_text.as_str()),
        ("VICTORY_MENU_FG_TYPE", fg_type),
        ("VICTORY_MENU_FPS", fps_text.as_str()),
        ("VICTORY_GAME_DIR", cfg.game_dir.as_str()),
        ("VICTORY_CACHE_DIR", cfg.cache_dir.as_str()),
        ("VICTORY_DATA_DIR", cfg.data_dir.as_str()),
    ] {
        set(&mut v, k, x);
    }
    let console_name = if console == "series-x" { "Series X" } else { "Series S" };
    let summary = match (&nvidia, dlss) {
        (Ok(()), "off") => format!("{console_name} · DLSS desligado"),
        (Ok(()), mode) => format!(
            "{console_name} · DLSS {} · {}",
            mode.to_uppercase(),
            match fg {
                0 => "geração de quadros pronta (F1 liga)".to_owned(),
                2 => "geração de quadros 2x".to_owned(),
                n if mfg => format!("geração de quadros {n}x (MFG Unlocker)"),
                n => format!("geração de quadros até {n}x (acima de 2x só na RTX 50)"),
            }
        ),
        (Err(_), _) => format!("{console_name} · sem DLSS (arquivos da NVIDIA ausentes)"),
    };
    Plan { vars: v, console: console.to_owned(), summary, notes, nvidia }
}

/// Se há um `victory.exe` rodando.
pub fn game_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq victory.exe", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains("victory.exe"))
}

/// Abre o jogo; o texto que volta diz o que foi aberto e onde fica o log.
pub fn play(cfg: &Launcher) -> Result<String, String> {
    let game = cfg.game_exe();
    if !game.is_file() {
        return Err(format!("não achei o jogo em {} (Instalação > pasta do jogo)", game.display()));
    }
    let engine = Path::new(&cfg.engine);
    if !engine.is_file() {
        return Err(format!("não achei o motor em {}", engine.display()));
    }
    let engine_dir = engine.parent().unwrap_or(Path::new("."));
    // Nada ao lado do motor que o faça carregar DLL de terceiro (Agility SDK, FSR, Streamline, MFG, DLLs de proxy).
    for name in [
        "D3D12", "fidelityfx", "nvidia-sdk", "streamline", "mfg-unlocker", "MFGUnlocker.dll", "winmm.dll", "version.dll", "dxgi.dll",
        "d3d12.dll", "xinput1_4.dll", "dinput8.dll", "winhttp.dll",
    ] {
        if engine_dir.join(name).exists() {
            return Err(format!("não pode existir ao lado do motor: {}", engine_dir.join(name).display()));
        }
    }
    // Um jogo por vez: o reinício pelo F1 chega aqui logo depois de o jogo anterior fechar.
    let began = std::time::Instant::now();
    while game_running() {
        if began.elapsed() > std::time::Duration::from_secs(30) {
            return Err("já há um jogo (victory.exe) aberto".to_owned());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    for dir in [&cfg.data_dir, &cfg.cache_dir] {
        std::fs::create_dir_all(dir).map_err(|e| format!("não deu para criar {dir}: {e}"))?;
    }
    // O F1 grava as configurações sem criar a pasta: ela já tem que existir.
    if let Some(pasta) = Path::new(&cfg.menu_file).parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pasta).map_err(|e| format!("não deu para criar {}: {e}", pasta.display()))?;
    }
    let plan = plan(cfg);
    let logs = Path::new(&cfg.data_dir).join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("não deu para criar {}: {e}", logs.display()))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let log_path = logs.join(format!("turbine-{stamp}.log"));
    let log = std::fs::File::create(&log_path).map_err(|e| format!("não deu para criar o log: {e}"))?;
    let log2 = log.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(engine);
    // VICTORY_* herdadas (do terminal ou do jogo que se reiniciou pelo F1) não vazam para esta partida.
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    cmd.envs(&plan.vars)
        .arg("run")
        .arg(&game)
        .arg("--execute")
        .arg("--console")
        .arg(&plan.console)
        .current_dir(engine_dir)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log2)
        .creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| format!("o motor não abriu: {e}"))?;
    Ok(format!("{} — log em {}", plan.summary, log_path.display()))
}
