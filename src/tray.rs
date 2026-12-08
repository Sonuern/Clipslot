use crate::proto::{call, socket_path, Request};
use ksni::menu::StandardItem;
use ksni::{MenuItem, Tray, TrayService};
use std::process::Command;

struct ClipTray;

fn open_ui() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe).arg("ui").spawn();
    }
}

impl Tray for ClipTray {
    fn id(&self) -> String {
        "clipslot".into()
    }
    fn title(&self) -> String {
        "clipslot".into()
    }
    fn icon_name(&self) -> String {
        "edit-paste".into()
    }
    // Clic gauche sur l'icône : ouvre la fenêtre.
    fn activate(&mut self, _x: i32, _y: i32) {
        open_ui();
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Ouvrir clipslot".into(),
                activate: Box::new(|_| open_ui()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Vider l'historique".into(),
                activate: Box::new(|_| {
                    let _ = call(&Request::Clear);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quitter le démon".into(),
                activate: Box::new(|_| {
                    let _ = std::fs::remove_file(socket_path());
                    std::process::exit(0);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn spawn() {
    TrayService::new(ClipTray).spawn();
}
