//! Instalação: os arquivos oficiais do NVIDIA Streamline v2.14.16 tirados do zip da release no GitHub da NVIDIA sem
//! baixar o zip inteiro (só os 12 arquivos, ~35 MB dos 263), com CRC32 de cada um e a assinatura da NVIDIA das 8 DLLs
//! conferidos antes de ir para a pasta final; e o preparo dos shaders pelo motor (`victory preload`).

use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{net, nvidia};

pub const STREAMLINE_URL: &str =
    "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip";

/// Um membro do zip: nome, método, CRC32, tamanhos e onde começa o cabeçalho local.
struct Entry {
    name: String,
    method: u16,
    crc: u32,
    csize: u64,
    usize: u64,
    offset: u64,
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// CRC-32 (o do zip).
pub fn crc32(data: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (i, slot) in t.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            *slot = c;
        }
        t
    });
    !data.iter().fold(!0u32, |c, &b| table[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8))
}

/// Se o membro `name` é um dos que levamos: as 8 DLLs direto em `bin/x64` (não as de `development/`), as licenças de
/// `bin/x64` e a `license.txt` da raiz do zip (onde a v2.14.16 a põe).
fn wanted(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let file = lower.rsplit('/').next().unwrap_or("");
    let dir = lower.strip_suffix(file).unwrap_or("");
    let in_bin = dir.ends_with("bin/x64/") && !dir.contains("/development/");
    (in_bin && (nvidia::DLLS.contains(&file) || (file.contains("license") && file.ends_with(".txt"))))
        || (file == "license.txt" && dir.is_empty())
}

fn index(url: &str, total: u64) -> Result<Vec<Entry>, String> {
    let tail_from = total.saturating_sub(65_536);
    let tail = net::range(url, tail_from, total - 1, &mut |_| {})?;
    let i = tail.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or("fim do índice do zip não encontrado")?;
    let (n, cd_size, cd_off) = (u16_at(&tail, i + 10), u32_at(&tail, i + 12), u32_at(&tail, i + 16));
    if cd_size == u32::MAX || cd_off == u32::MAX {
        return Err("zip64 não esperado".to_owned());
    }
    let cd = net::range(url, u64::from(cd_off), u64::from(cd_off) + u64::from(cd_size) - 1, &mut |_| {})?;
    let mut entries = Vec::new();
    let mut p = 0usize;
    for _ in 0..n {
        if cd.get(p..p + 4) != Some(b"PK\x01\x02") {
            return Err("índice do zip inesperado".to_owned());
        }
        let (nlen, elen, clen) = (u16_at(&cd, p + 28) as usize, u16_at(&cd, p + 30) as usize, u16_at(&cd, p + 32) as usize);
        entries.push(Entry {
            method: u16_at(&cd, p + 10),
            crc: u32_at(&cd, p + 16),
            csize: u64::from(u32_at(&cd, p + 20)),
            usize: u64::from(u32_at(&cd, p + 24)),
            offset: u64::from(u32_at(&cd, p + 42)),
            name: String::from_utf8_lossy(&cd[p + 46..p + 46 + nlen]).into_owned(),
        });
        p += 46 + nlen + elen + clen;
    }
    Ok(entries)
}

/// Baixa os arquivos da NVIDIA para `dest` (a pasta das DLLs). `progress(bytes, total, texto)`.
pub fn nvidia_download(dest: &Path, progress: &mut dyn FnMut(u64, u64, &str)) -> Result<String, String> {
    progress(0, 0, "procurando a release oficial no GitHub da NVIDIA…");
    let (url, total) = net::resolve(STREAMLINE_URL)?;
    let entries = index(&url, total)?;
    let chosen: Vec<&Entry> = entries.iter().filter(|e| wanted(&e.name)).collect();
    for dll in nvidia::DLLS {
        if !chosen.iter().any(|e| e.name.to_ascii_lowercase().ends_with(&format!("bin/x64/{dll}"))) {
            return Err(format!("{dll} não está no zip da NVIDIA"));
        }
    }
    let all: u64 = chosen.iter().map(|e| e.csize).sum();
    // Tudo numa pasta ao lado; só vai para `dest` depois de conferido.
    let staging = dest.with_extension("baixando");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| format!("não deu para criar {}: {e}", staging.display()))?;
    let mut done = 0u64;
    for e in &chosen {
        let file = e.name.rsplit('/').next().unwrap_or(&e.name);
        let text = format!("baixando {file}");
        let header = net::range(&url, e.offset, e.offset + 29, &mut |_| {})?;
        if &header[..4] != b"PK\x03\x04" {
            return Err(format!("cabeçalho local inesperado em {}", e.name));
        }
        let start = e.offset + 30 + u64::from(u16_at(&header, 26)) + u64::from(u16_at(&header, 28));
        let packed = net::range(&url, start, start + e.csize - 1, &mut |n| progress(done + n, all, &text))?;
        done += e.csize;
        let data = match e.method {
            0 => packed,
            8 => {
                let mut out = vec![0u8; e.usize as usize];
                let (got, rc) = zlib_rs::decompress_slice(&mut out, &packed, zlib_rs::InflateConfig { window_bits: -15 });
                if rc != zlib_rs::ReturnCode::Ok || got.len() as u64 != e.usize {
                    return Err(format!("{file}: não descompactou ({rc:?})"));
                }
                out
            }
            m => return Err(format!("{file}: método {m} não suportado")),
        };
        if data.len() as u64 != e.usize || crc32(&data) != e.crc {
            return Err(format!("{file}: tamanho ou CRC32 não batem com o índice do zip"));
        }
        let name = if file.eq_ignore_ascii_case("license.txt") && !e.name.to_ascii_lowercase().contains("bin/x64/") {
            "streamline-license.txt"
        } else {
            file
        };
        std::fs::write(staging.join(name), &data).map_err(|err| format!("não deu para gravar {name}: {err}"))?;
    }
    progress(all, all, "conferindo as assinaturas da NVIDIA…");
    nvidia::check(&staging).map_err(|e| format!("arquivos baixados recusados: {e}"))?;
    // Troca a pasta final pela conferida.
    if dest.exists() {
        let old = dest.with_extension("antiga");
        let _ = std::fs::remove_dir_all(&old);
        std::fs::rename(dest, &old).map_err(|e| format!("não deu para trocar {}: {e}", dest.display()))?;
        let _ = std::fs::remove_dir_all(&old);
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&staging, dest).map_err(|e| format!("não deu para pôr os arquivos em {}: {e}", dest.display()))?;
    Ok(format!(
        "{} arquivos oficiais da NVIDIA ({:.1} MB baixados de um zip de {:.0} MB), assinaturas conferidas, em {}",
        chosen.len(),
        all as f64 / 1_048_576.0,
        total as f64 / 1_048_576.0,
        dest.display()
    ))
}

/// Prepara os shaders e as pipelines antes de jogar (`victory preload`, o mesmo do "PRELOAD SHADERS" do F1), com o
/// mesmo ambiente de uma partida. `line` recebe cada linha que o motor escreve.
pub fn preload(vars: &std::collections::BTreeMap<String, String>, engine: &Path, game_dir: &str, log: PathBuf, line: &mut dyn FnMut(&str)) -> Result<String, String> {
    let mut cmd = Command::new(engine);
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    let mut child = cmd
        .envs(vars)
        .arg("preload")
        .arg(game_dir)
        .current_dir(engine.parent().unwrap_or(Path::new(".")))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|e| format!("o motor não abriu: {e}"))?;
    let stderr = child.stderr.take();
    // O que vai para o stderr vai para o log, numa thread à parte.
    let log2 = log.clone();
    let side = std::thread::spawn(move || {
        if let Some(err) = stderr {
            let mut file = std::fs::File::create(&log2).ok();
            for l in BufReader::new(err).lines().map_while(Result::ok) {
                if let Some(f) = file.as_mut() {
                    use std::io::Write;
                    let _ = writeln!(f, "{l}");
                }
            }
        }
    });
    if let Some(out) = child.stdout.take() {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if !l.trim().is_empty() {
                line(l.trim());
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = side.join();
    if status.success() {
        Ok("shaders e pipelines preparados".to_owned())
    } else {
        Err(format!("o preparo parou ({status}); detalhes em {}", log.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::{crc32, wanted};

    #[test]
    fn crc32_matches_the_zip_one() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn only_the_runtime_files_are_taken_from_the_zip() {
        assert!(wanted("bin/x64/sl.interposer.dll"));
        assert!(wanted("streamline-sdk/bin/x64/nvngx_dlssg.dll"));
        assert!(wanted("bin/x64/nvngx_dlss.license.txt"));
        assert!(wanted("license.txt"));
        assert!(!wanted("bin/x64/development/sl.interposer.dll"));
        assert!(!wanted("bin/x64/sl.deepdvc.dll"));
        assert!(!wanted("docs/license.txt"));
        assert!(!wanted("include/sl.h"));
    }
}
