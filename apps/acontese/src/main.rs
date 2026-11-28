//! AconteseNvidia: o launcher do VIctory (fusão trustno1 + o pacote do VIctory Brasil). Instalação, configurações (as
//! mesmas do menu F1 do jogo, no mesmo arquivo), DLSS e geração de quadros oficiais da NVIDIA e o jogo. A tela é um app
//! nativo do Windows (Win32 + Direct2D, `ui`); o resto é o mesmo de sempre.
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
mod ui;

use std::path::PathBuf;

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
    ui::run(cfg);
}

pub(crate) fn message_box(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("AconteseNvidia"));
    // SAFETY: textos terminados em zero que vivem durante a chamada.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING) };
}
