use crate::proto::{socket_path, Request, Response, SLOTS};
use arboard::Clipboard;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const MAX_HISTORY: usize = 50;
const MAX_LEN: usize = 100_000; // on ignore les copies énormes

struct State {
    history: Vec<String>,
    slots: Vec<String>,
    /// Texte que nous venons d'écrire nous-mêmes : à ne pas réinjecter dans l'historique.
    skip: Option<String>,
}

fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("XDG_DATA_HOME") {
        return PathBuf::from(d).join("clipslot");
    }
    let home = std::env::var("HOME").expect("HOME non défini");
    PathBuf::from(home).join(".local/share/clipslot")
}

/// Écrit un fichier lisible uniquement par l'utilisateur (0600).
fn write_private(name: &str, data: &[u8]) {
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(mut f) = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(dir.join(name))
    {
        let _ = f.write_all(data);
    }
}

fn read_json(name: &str) -> Vec<String> {
    fs::read(data_dir().join(name))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

impl State {
    fn load() -> Self {
        let mut slots = read_json("slots.json");
        slots.resize(SLOTS, String::new());
        State { history: read_json("history.json"), slots, skip: None }
    }
    fn save_history(&self) {
        write_private("history.json", &serde_json::to_vec(&self.history).unwrap());
    }
    fn save_slots(&self) {
        write_private("slots.json", &serde_json::to_vec(&self.slots).unwrap());
    }
    fn push(&mut self, text: String) {
        if text.trim().is_empty() || text.len() > MAX_LEN {
            return;
        }
        self.history.retain(|h| h != &text);
        self.history.insert(0, text);
        self.history.truncate(MAX_HISTORY);
        self.save_history();
    }
}

fn load_into_clipboard(
    s: &mut State,
    clip: &Mutex<Clipboard>,
    text: String,
) -> Result<(), String> {
    s.skip = Some(text.clone());
    clip.lock().unwrap().set_text(text).map_err(|e| e.to_string())
}

fn fail(msg: &str) -> Response {
    Response { ok: false, error: Some(msg.into()), ..Default::default() }
}

fn exec(req: Request, st: &Mutex<State>, clip: &Mutex<Clipboard>) -> Response {
    let mut s = st.lock().unwrap();
    match req {
        Request::List => {}
        Request::Paste { slot } => match s.slots.get(slot).cloned() {
            Some(t) if !t.is_empty() => {
                if let Err(e) = load_into_clipboard(&mut s, clip, t) {
                    return fail(&e);
                }
            }
            _ => return fail("slot vide ou inexistant"),
        },
        Request::Load { index } => match s.history.get(index).cloned() {
            Some(t) => {
                // L'entrée remonte en tête : "Capturer" la prendra ensuite.
                s.history.remove(index);
                s.history.insert(0, t.clone());
                s.save_history();
                if let Err(e) = load_into_clipboard(&mut s, clip, t) {
                    return fail(&e);
                }
            }
            None => return fail("entrée d'historique inexistante"),
        },
        Request::Pin { slot, index } => {
            if slot >= SLOTS {
                return fail("slot inexistant");
            }
            match s.history.get(index).cloned() {
                Some(t) => {
                    s.slots[slot] = t;
                    s.save_slots();
                }
                None => return fail("entrée d'historique inexistante"),
            }
        }
        Request::SetSlot { slot, text } => {
            if slot >= SLOTS {
                return fail("slot inexistant");
            }
            if text.len() > MAX_LEN {
                return fail("texte trop long");
            }
            s.slots[slot] = text;
            s.save_slots();
        }
        Request::Delete { index } => {
            if index >= s.history.len() {
                return fail("entrée d'historique inexistante");
            }
            s.history.remove(index);
            s.save_history();
        }
        Request::Clear => {
            s.history.clear();
            s.save_history();
        }
    }
    Response { ok: true, error: None, history: s.history.clone(), slots: s.slots.clone() }
}

fn handle(stream: UnixStream, st: &Mutex<State>, clip: &Mutex<Clipboard>) {
    let mut line = String::new();
    if BufReader::new(&stream).read_line(&mut line).is_err() {
        return;
    }
    let resp = match serde_json::from_str::<Request>(&line) {
        Ok(req) => exec(req, st, clip),
        Err(e) => fail(&format!("requête invalide : {e}")),
    };
    let mut out = serde_json::to_string(&resp).unwrap();
    out.push('\n');
    let _ = (&stream).write_all(out.as_bytes());
}

pub fn run() {
    let state = Arc::new(Mutex::new(State::load()));
    // Ce Clipboard doit rester vivant : sous X11 c'est lui qui sert les données aux autres applis.
    let clip = Arc::new(Mutex::new(Clipboard::new().expect("impossible d'ouvrir le presse-papier")));

    let path = socket_path();
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path).expect("impossible de créer le socket");
    {
        let (state, clip) = (state.clone(), clip.clone());
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                handle(stream, &state, &clip);
            }
        });
    }

    let mut last = clip.lock().unwrap().get_text().ok();
    eprintln!("clipslot : démon démarré ({})", path.display());
    crate::tray::spawn();
    loop {
        thread::sleep(Duration::from_millis(300));
        let cur = clip.lock().unwrap().get_text().ok();
        if cur != last {
            if let Some(text) = &cur {
                let mut s = state.lock().unwrap();
                if s.skip.as_ref() == Some(text) {
                    s.skip = None;
                } else {
                    s.push(text.clone());
                }
            }
            last = cur;
        }
    }
}
