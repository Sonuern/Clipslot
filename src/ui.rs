use crate::proto::{call, Request};
use gtk4::prelude::*;
use gtk4::{
    gdk, glib, pango, Align, Application, ApplicationWindow, Box as GBox, Button,
    EventControllerKey, Label, Orientation, ScrolledWindow, SearchEntry, TextView, Window,
    WrapMode,
};

/// Les éléments de la fenêtre dont on a besoin pour la rafraîchir.
#[derive(Clone)]
struct Ui {
    win: ApplicationWindow,
    slots: GBox,
    hist: GBox,
    search: SearchEntry,
}

pub fn run() -> glib::ExitCode {
    let app = Application::builder().application_id("org.clipslot.ui").build();
    app.connect_activate(activate);
    // Les arguments ont déjà été lus par clap : on ne les passe pas à GTK.
    app.run_with_args::<&str>(&[])
}

/// Appelée à chaque lancement de `clipslot ui` (y compris les clics répétés sur l'icône) :
/// une seule fenêtre, rafraîchie et ramenée au premier plan.
fn activate(app: &Application) {
    let existing = app
        .windows()
        .into_iter()
        .find_map(|w| w.downcast::<ApplicationWindow>().ok());
    let win = match existing {
        Some(w) => w,
        None => create_window(app),
    };
    fill(&win);
    win.present();
}

fn create_window(app: &Application) -> ApplicationWindow {
    let win = ApplicationWindow::builder()
        .application(app)
        .title("clipslot")
        .default_width(580)
        .default_height(560)
        .build();

    // Échap ferme la fenêtre.
    let key = EventControllerKey::new();
    let w = win.clone();
    key.connect_key_pressed(move |_, k, _, _| {
        if k == gdk::Key::Escape {
            w.close();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    win.add_controller(key);
    win
}

fn fill(win: &ApplicationWindow) {
    let root = GBox::new(Orientation::Vertical, 8);
    margins(&root, 12);

    let slots = GBox::new(Orientation::Vertical, 4);
    let hist = GBox::new(Orientation::Vertical, 4);

    let search = SearchEntry::new();
    search.set_hexpand(true);
    search.set_placeholder_text(Some("Rechercher dans l'historique"));
    let search_btn = Button::with_label("Rechercher");
    let bar = GBox::new(Orientation::Horizontal, 6);
    bar.append(&search);
    bar.append(&search_btn);

    root.append(&heading("Emplacements"));
    root.append(&slots);
    root.append(&heading("Historique"));
    root.append(&bar);
    root.append(&ScrolledWindow::builder().vexpand(true).child(&hist).build());
    win.set_child(Some(&root));

    let ui = Ui { win: win.clone(), slots, hist, search: search.clone() };
    refresh(&ui);

    // Recherche : au fil de la frappe, par Entrée, ou avec le bouton.
    let u = ui.clone();
    search.connect_search_changed(move |_| refresh(&u));
    let u = ui.clone();
    search.connect_activate(move |_| refresh(&u));
    let u = ui.clone();
    search_btn.connect_clicked(move |_| refresh(&u));

    search.grab_focus();
}

fn margins(b: &GBox, n: i32) {
    b.set_margin_top(n);
    b.set_margin_bottom(n);
    b.set_margin_start(n);
    b.set_margin_end(n);
}

fn heading(text: &str) -> Label {
    let l = Label::new(Some(&format!("<b>{text}</b>")));
    l.set_use_markup(true);
    l.set_xalign(0.0);
    l
}

fn preview(text: &str) -> Label {
    let first = text.lines().next().unwrap_or("");
    let l = Label::new(Some(if text.is_empty() { "(vide)" } else { first }));
    l.set_xalign(0.0);
    l.set_hexpand(true);
    l.set_max_width_chars(60);
    l.set_ellipsize(pango::EllipsizeMode::End);
    // Le texte complet (tronqué à 800 caractères) s'affiche au survol.
    let tip: String = text.chars().take(800).collect();
    if !tip.is_empty() {
        l.set_tooltip_text(Some(&tip));
    }
    l
}

fn clear(b: &GBox) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

/// Charge le texte dans le presse-papier, puis ferme la fenêtre.
/// C'est à vous de coller (Ctrl+V, ou Ctrl+Maj+V dans un terminal).
fn copy_and_close(win: &ApplicationWindow, req: Request) {
    if call(&req).is_ok() {
        win.close();
    }
}

/// Petite fenêtre pour saisir à la main le texte d'un emplacement.
fn edit_slot(ui: &Ui, slot: usize, current: &str) {
    let dlg = Window::builder()
        .transient_for(&ui.win)
        .modal(true)
        .title(format!("Emplacement {}", slot + 1))
        .default_width(420)
        .default_height(260)
        .build();

    let tv = TextView::new();
    tv.set_wrap_mode(WrapMode::WordChar);
    tv.buffer().set_text(current);
    let scroll = ScrolledWindow::builder().vexpand(true).child(&tv).build();

    let cancel = Button::with_label("Annuler");
    let save = Button::with_label("Enregistrer");
    let btns = GBox::new(Orientation::Horizontal, 6);
    btns.set_halign(Align::End);
    btns.append(&cancel);
    btns.append(&save);

    let root = GBox::new(Orientation::Vertical, 8);
    margins(&root, 12);
    root.append(&scroll);
    root.append(&btns);
    dlg.set_child(Some(&root));

    let d = dlg.clone();
    cancel.connect_clicked(move |_| d.close());

    let (d, u) = (dlg.clone(), ui.clone());
    save.connect_clicked(move |_| {
        let buf = tv.buffer();
        let text = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
        let _ = call(&Request::SetSlot { slot, text });
        d.close();
        refresh(&u);
    });

    dlg.present();
}

fn refresh(ui: &Ui) {
    clear(&ui.slots);
    clear(&ui.hist);

    let resp = match call(&Request::List) {
        Ok(r) => r,
        Err(e) => {
            ui.hist.append(&Label::new(Some(&format!("Démon injoignable : {e}"))));
            return;
        }
    };

    for (i, text) in resp.slots.iter().enumerate() {
        let row = GBox::new(Orientation::Horizontal, 6);
        row.append(&Label::new(Some(&format!("{}", i + 1))));
        row.append(&preview(text));

        let copy = Button::with_label("Copier");
        copy.set_sensitive(!text.is_empty());
        let w = ui.win.clone();
        copy.connect_clicked(move |_| copy_and_close(&w, Request::Paste { slot: i }));
        row.append(&copy);

        let edit = Button::with_label("Éditer");
        edit.set_tooltip_text(Some("Saisir ou modifier le texte à la main"));
        let (u, t) = (ui.clone(), text.clone());
        edit.connect_clicked(move |_| edit_slot(&u, i, &t));
        row.append(&edit);

        let capture = Button::with_label("Capturer");
        capture.set_tooltip_text(Some(
            "Remplacer par la dernière entrée de l'historique (le contenu actuel du presse-papier)",
        ));
        let u = ui.clone();
        capture.connect_clicked(move |_| {
            let _ = call(&Request::Pin { slot: i, index: 0 });
            refresh(&u);
        });
        row.append(&capture);

        ui.slots.append(&row);
    }

    // Filtre insensible à la casse. On garde l'indice d'origine (idx) de chaque entrée :
    // c'est lui que le démon attend pour Copier et Supprimer.
    let query = ui.search.text().to_string().to_lowercase();
    let mut shown = 0;
    for (idx, text) in resp.history.iter().enumerate() {
        if !query.is_empty() && !text.to_lowercase().contains(&query) {
            continue;
        }
        shown += 1;

        let row = GBox::new(Orientation::Horizontal, 6);
        row.append(&preview(text));

        let copy = Button::with_label("Copier");
        let w = ui.win.clone();
        copy.connect_clicked(move |_| copy_and_close(&w, Request::Load { index: idx }));
        row.append(&copy);

        let del = Button::with_label("✕");
        del.set_tooltip_text(Some("Supprimer cette entrée"));
        let u = ui.clone();
        del.connect_clicked(move |_| {
            let _ = call(&Request::Delete { index: idx });
            refresh(&u);
        });
        row.append(&del);

        ui.hist.append(&row);
    }

    if shown == 0 {
        let msg = if query.is_empty() { "Historique vide" } else { "Aucun résultat" };
        let l = Label::new(Some(msg));
        l.set_xalign(0.0);
        ui.hist.append(&l);
    }
}