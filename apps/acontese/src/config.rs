//! Onde o launcher acha cada coisa: o jogo do usuário, o motor (`victory.exe`), dados, cache, os arquivos da NVIDIA e o
//! arquivo de configurações (o mesmo que o menu F1 do jogo grava). Fica em `%LOCALAPPDATA%\AconteseNvidia\launcher.toml`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Launcher {
    /// A pasta do jogo do usuário (a que tem `game_scarlett_master.exe`). Nunca distribuímos o jogo.
    pub game_dir: String,
    /// O motor: o `victory.exe` da fusão.
    pub engine: String,
    /// Saves e logs do jogo (`VICTORY_DATA_DIR`).
    pub data_dir: String,
    /// Shaders e pipelines traduzidos (`VICTORY_CACHE_DIR`).
    pub cache_dir: String,
    /// As 8 DLLs oficiais do NVIDIA Streamline (DLSS e frame gen).
    pub nvidia_dir: String,
    /// As configurações, linhas `VICTORY_X=valor`: o launcher e o menu F1 do jogo leem e gravam o mesmo arquivo.
    pub menu_file: String,
    /// Uma imagem escolhida para a capa; vazio = a arte da cópia do usuário (`xbs_splash.png` do pacote do Xbox), lida
    /// da pasta do jogo dele. Nada do jogo vai no launcher.
    pub capa: String,
}

impl Default for Launcher {
    fn default() -> Self {
        let base = exe_dir();
        let s = |p: PathBuf| p.to_string_lossy().into_owned();
        Self {
            game_dir: String::new(),
            engine: s(base.join("engine").join("victory.exe")),
            data_dir: s(base.join("data")),
            cache_dir: s(base.join("cache")),
            nvidia_dir: s(base.join("nvidia").join("bin").join("x64")),
            menu_file: s(base.join("config").join("acontese.txt")),
            capa: String::new(),
        }
    }
}

/// A pasta do próprio launcher.
pub fn exe_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."))
}

/// `%LOCALAPPDATA%\AconteseNvidia\launcher.toml`.
pub fn file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(exe_dir, PathBuf::from);
    base.join("AconteseNvidia").join("launcher.toml")
}

impl Launcher {
    pub fn load() -> Self {
        std::fs::read_to_string(file()).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = file();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("não deu para criar {}: {e}", dir.display()))?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("não deu para gravar {}: {e}", path.display()))
    }

    /// O executável do jogo dentro da pasta do usuário.
    pub fn game_exe(&self) -> PathBuf {
        Path::new(&self.game_dir).join("game_scarlett_master.exe")
    }
}
