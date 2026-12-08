use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

pub const SLOTS: usize = 5;

pub fn socket_path() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(dir).join("clipslot.sock")
}

/// Tous les indices sont en base 0 dans le protocole.
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "cmd")]
pub enum Request {
    List,
    /// Charge le contenu d'un slot dans le presse-papier.
    Paste { slot: usize },
    /// Charge une entrée de l'historique dans le presse-papier.
    Load { index: usize },
    /// Copie une entrée de l'historique (0 = la plus récente) dans un slot.
    Pin { slot: usize, index: usize },
    /// Écrit directement un texte dans un slot (texte vide = vider le slot).
    SetSlot { slot: usize, text: String },
    /// Supprime une entrée de l'historique.
    Delete { index: usize },
    /// Vide l'historique (les slots sont conservés).
    Clear,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Response {
    pub ok: bool,
    pub error: Option<String>,
    pub history: Vec<String>,
    pub slots: Vec<String>,
}

pub fn call(req: &Request) -> Result<Response, String> {
    let mut stream = UnixStream::connect(socket_path())
        .map_err(|e| format!("{e} (le démon tourne-t-il ? `clipslot daemon`)"))?;
    let mut line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    line.push('\n');
    stream.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(|e| e.to_string())?;
    let resp: Response = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
    if resp.ok {
        Ok(resp)
    } else {
        Err(resp.error.unwrap_or_else(|| "erreur inconnue".into()))
    }
}
