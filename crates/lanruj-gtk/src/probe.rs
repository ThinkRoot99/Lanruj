// SPDX-License-Identifier: GPL-3.0-or-later
//! Doar la dezvoltare: pornirile de probă (LANRUJ_START), testul mare (LANRUJ_SELFTEST) și capturile.

use super::*;

/// Pornirea de probă cerută prin LANRUJ_START (capturi, clicuri simulate).
pub fn start(state: &Rc<App>) {
    match std::env::var("LANRUJ_START").as_deref() {
        Ok("luna") => {
            let t = state.today.get();
            state.go_month(t.year(), t.month());
        }
        Ok("test-taste") => {
            let s = state.clone();
            glib::idle_add_local_once(move || {
                let q = s.right.quick.clone().expect("câmp");
                q.grab_focus();
                for t in [". Unu", ". Doi", "- Trei"] {
                    q.set_text(t);
                    q.emit_activate();
                }
                // #1: rândul de scris e în pagină, după ultima intrare, și cursorul rămâne în el după Enter
                let in_page = q.parent().is_some_and(|p| p.has_css_class("lista-pagina") || p.last_child().as_ref() == Some(q.upcast_ref()));
                eprintln!(
                    "selftest-taste: rândul de scris e ultimul în pagină={} și are cursorul={}",
                    in_page && q.next_sibling().is_none(),
                    q.has_focus() || q.focus_child().is_some()
                );
                q.grab_focus();
                let none = gdk::ModifierType::empty();
                s.entry_key(gdk::Key::Up, none);
                eprintln!("selftest-taste: ↑ din câmp → {:?}", s.selected.get().map(|(_, i)| i));
                s.entry_key(gdk::Key::Up, none);
                eprintln!("selftest-taste: ↑ → {:?}", s.selected.get().map(|(_, i)| i));
                s.entry_key(gdk::Key::Return, gdk::ModifierType::CONTROL_MASK);
                s.entry_key(gdk::Key::Up, none);
                s.entry_key(gdk::Key::Delete, none);
                eprintln!("selftest-taste: după Delete, ales {:?}", s.selected.get().map(|(_, i)| i));
                s.entry_key(gdk::Key::Down, none);
                s.entry_key(gdk::Key::Return, none);
                eprintln!("selftest-taste: Enter → editare {:?}", s.editing.get().map(|(_, i)| i));
                s.finish_edit(None);
                s.entry_key(gdk::Key::Down, none);
                s.entry_key(gdk::Key::Down, none);
                eprintln!(
                    "selftest-taste: ↓ de pe ultima → ales {:?}, focus în câmp={}",
                    s.selected.get().map(|(_, i)| i),
                    gtk::prelude::GtkWindowExt::focus(&s.window).is_some_and(|w| w.is_ancestor(&q))
                );
                s.window.close();
            });
        }
        Ok("test-bara") => {
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(800), move || {
                eprintln!("selftest-bara: la pornire lățimea={} strânsă={}", s.bara.side.width(), s.bara.compact());
                gtk::prelude::WidgetExt::activate_action(&s.window, "win.sidebar", None).ok();
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                    eprintln!("selftest-bara: după F9 lățimea={} strânsă={}", s2.bara.side.width(), s2.bara.compact());
                    let (_, nat, _, _) = s2.bara.side.measure(gtk::Orientation::Horizontal, -1);
                    eprintln!("selftest-bara: strânsă, lățimea dorită={nat}");
                    if std::env::var("LANRUJ_BARA_RAMANE").is_err() {
                        gtk::prelude::WidgetExt::activate_action(&s2.window, "win.sidebar", None).ok();
                        let s3 = s2.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                            eprintln!("selftest-bara: din nou F9 lățimea={} strânsă={}", s3.bara.side.width(), s3.bara.compact());
                        });
                    }
                });
            });
        }
        Ok("test-cautare") => {
            let s = state.clone();
            glib::idle_add_local_once(move || {
                gtk::prelude::WidgetExt::activate_action(&s.window, "win.search", None).ok();
                s.cautare.entry.set_text("sedinta");
                s.cautare.run(&s);
                eprintln!("selftest-cautare: titlu={} vizibil={:?}", s.title.title(), s.content_stack.visible_child_name());
                if let Ok(p) = std::env::var("LANRUJ_PNG") {
                    let w = s.window.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || save_png(&w, &p));
                }
                if std::env::var("LANRUJ_CAUTARE_RAMANE").is_err() {
                    let s2 = s.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                        // primul rezultat din lista (rândul 1, după titlul paginii)
                        let t = s2.cautare_first_target();
                        eprintln!("selftest-cautare: primul rezultat {:?}", t.map(|(r, i)| (format!("{r:?}"), i)));
                        if let Some((r, i)) = t {
                            s2.open_result(r, i);
                        }
                        eprintln!("selftest-cautare: după clic titlu={} ales={:?}", s2.title.title(), s2.selected.get().map(|(_, i)| i));
                        s2.window.close();
                    });
                }
            });
        }
        Ok("test-meniu") => {
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                fn find(w: &gtk::Widget) -> Option<gtk::MenuButton> {
                    if let Some(m) = w.downcast_ref::<gtk::MenuButton>()
                        && m.is_primary()
                    {
                        return Some(m.clone());
                    }
                    let mut c = w.first_child();
                    while let Some(ch) = c {
                        if let Some(m) = find(&ch) {
                            return Some(m);
                        }
                        c = ch.next_sibling();
                    }
                    None
                }
                if let Some(m) = find(s.window.upcast_ref()) {
                    m.popup();
                    if std::env::var("LANRUJ_F10").is_ok() {
                        let m2 = m.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                            let pop = m2.popover().expect("meniul");
                            eprintln!("selftest-meniu: deschis={}", pop.is_visible());
                            for c in pop.observe_controllers().into_iter().flatten() {
                                if let Ok(k) = c.downcast::<gtk::EventControllerKey>() {
                                    let _: bool = k.emit_by_name("key-pressed", &[&gdk::Key::F10.into_glib(), &0u32, &gdk::ModifierType::empty()]);
                                }
                            }
                            eprintln!("selftest-meniu: după F10 deschis={}", pop.is_visible());
                        });
                    }
                }
                if let Ok(p) = std::env::var("LANRUJ_PNG") {
                    let w = s.window.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                        let path = p;
                        // Meniul e o fereastră separată (popover): capturăm popover-ul.
                        fn pop(w: &gtk::Widget) -> Option<gtk::Widget> {
                            if w.is::<gtk::PopoverMenu>() && w.is_visible() {
                                return Some(w.clone());
                            }
                            let mut c = w.first_child();
                            while let Some(ch) = c {
                                if let Some(p) = pop(&ch) {
                                    return Some(p);
                                }
                                c = ch.next_sibling();
                            }
                            None
                        }
                        match pop(w.upcast_ref()) {
                            Some(m) => save_png(&m, &path),
                            None => eprintln!("selftest-meniu: nu găsesc meniul deschis"),
                        }
                    });
                }
            });
        }
        Ok("test-f11") => {
            let w = state.window.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                eprintln!("selftest-f11: la început mărită={}", w.is_maximized());
                gtk::prelude::WidgetExt::activate_action(&w, "win.maximize", None).ok();
                let w2 = w.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                    eprintln!("selftest-f11: după F11 mărită={}", w2.is_maximized());
                    gtk::prelude::WidgetExt::activate_action(&w2, "win.maximize", None).ok();
                    let w3 = w2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                        eprintln!("selftest-f11: din nou F11 mărită={}", w3.is_maximized());
                    });
                });
            });
        }
        Ok("captura") => {
            // Doar o captură (LANRUJ_PNG), apoi ieșire; LANRUJ_ZI=2026-11-24 deschide întâi ziua,
            // LANRUJ_SAPT=1 apoi săptămâna ei.
            if let Ok(z) = std::env::var("LANRUJ_ZI")
                && let Ok(d) = NaiveDate::parse_from_str(&z, "%Y-%m-%d")
            {
                state.go(d);
                if std::env::var("LANRUJ_SAPT").is_ok() {
                    state.go_week(d.iso_week().year(), d.iso_week().week());
                }
            }
            if std::env::var_os("LANRUJ_MARIT").is_some() {
                state.window.maximize();
            }
            // LANRUJ_RAND: un rând început pe rândul de scris (pentru capturile site-ului)
            if let Ok(t) = std::env::var("LANRUJ_RAND")
                && let Some(q) = &state.right.quick
            {
                q.set_text(&t);
                // după ce pornirea pune cursorul în câmp (și selectează tot), cursorul trece la sfârșit
                let q = q.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                    q.grab_focus_without_selecting();
                    q.select_region(-1, -1);
                    q.set_position(-1);
                });
            }
            if std::env::var_os("LANRUJ_ECRAN").is_some() {
                state.window.fullscreen();
            }
            // LANRUJ_VEDERE: alt ecran înainte de captură (pentru site).
            let t = state.today.get();
            match std::env::var("LANRUJ_VEDERE").as_deref() {
                Ok("luna") => state.go_month(t.year(), t.month()),
                Ok("saptamana") => state.go_week(t.iso_week().year(), t.iso_week().week()),
                Ok("planuri") => {
                    let (y, m) = state.future_start();
                    state.go_future(y, m);
                }
                Ok("index") => state.go_index(),
                Ok("jurnal") => state.go_diary(t),
                Ok("migrare") => {
                    gtk::prelude::WidgetExt::activate_action(&state.window, "win.migrate", None).ok();
                }
                Ok("monitorizare") => {
                    state.tracking_tab.set(match std::env::var("LANRUJ_FILA").as_deref() {
                        Ok("somn") => monitorizare::Tab::Sleep,
                        Ok("serviciu") => monitorizare::Tab::Work,
                        _ => monitorizare::Tab::Activities,
                    });
                    // LANRUJ_GRUP: fila de activități aleasă
                    state.tracking_group.replace(std::env::var("LANRUJ_GRUP").ok());
                    state.go_tracking(t.year(), t.month());
                }
                Ok("ghid") => {
                    gtk::prelude::WidgetExt::activate_action(&state.window, "win.guide", None).ok();
                }
                // pagina unei intrări din Index (pagina:2026-11-20-1)
                Ok(v) if v.starts_with("pagina:") => {
                    if let Some((d, n)) = v["pagina:".len()..].rsplit_once('-')
                        && let (Ok(d), Ok(n)) = (NaiveDate::parse_from_str(d, "%Y-%m-%d"), n.parse())
                    {
                        state.go_page(PageRef::Topic { date: d, n });
                    }
                }
                // primul loc din jurnal legat de o intrare din Index, deschis exact acolo
                Ok("primul-loc") => {
                    let first = state.all_diary_links().into_iter().find(|l| matches!(l.target, lanruj_core::diary::Target::Page(PageRef::Topic { .. })));
                    if let Some(l) = first {
                        state.open_diary_link(&l);
                        let buf = state.diary.view.buffer();
                        let sel = buf.selection_bounds().map(|(a, b)| buf.text(&a, &b, false).to_string()).unwrap_or_default();
                        eprintln!("PROBA loc deschis: {} rândul {} → selectat „{sel}” (așteptat „{}”)", l.diary, l.line, l.text);
                    }
                }
                Ok(v) if v.starts_with("cauta:") => {
                    state.open_search();
                    state.cautare.entry.set_text(&v["cauta:".len()..]);
                }
                _ => {}
            }
            if let Ok(p) = std::env::var("LANRUJ_PNG") {
                let w = state.window.clone();
                let st = state.clone();
                // LANRUJ_DUPA: după câte milisecunde (cât se dau clicurile de probă)
                let ms = std::env::var("LANRUJ_DUPA").ok().and_then(|v| v.parse().ok()).unwrap_or(1500);
                glib::timeout_add_local_once(std::time::Duration::from_millis(ms), move || {
                    if std::env::var_os("LANRUJ_MASOARA").is_some() {
                        st.right.debug_heights();
                    }
                    save_png(&w, &p);
                    w.close();
                });
            }
        }
        Ok("test-index") => {
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                gtk::prelude::WidgetExt::activate_action(&s.window, "win.index-add", None).ok();
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                    fn find(w: &gtk::Widget) -> Option<gtk::Entry> {
                        if let Some(e) = w.downcast_ref::<gtk::Entry>()
                            && e.has_css_class("index-form-titlu")
                        {
                            return Some(e.clone());
                        }
                        let mut c = w.first_child();
                        while let Some(ch) = c {
                            if let Some(e) = find(&ch) {
                                return Some(e);
                            }
                            c = ch.next_sibling();
                        }
                        None
                    }
                    match find(s2.left.root.upcast_ref()) {
                        Some(e) => {
                            e.set_text("Prezentarea proiectului");
                            e.emit_activate();
                            let s4 = s2.clone();
                            glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                                // Clic pe primul rând: deschide pagina lui (creată acum); scrie ceva în ea.
                                s4.open_index_item(0);
                                let q = s4.left.quick.clone().expect("câmp");
                                q.set_text("- Cazare la Hotel Delta");
                                q.emit_activate();
                                eprintln!("selftest-index: pagina: {} / {}", s4.title.title(), s4.title.subtitle());
                                s4.index_edit(0, "Concediu la mare", NaiveDate::from_ymd_opt(2026, 11, 23).unwrap(), NaiveDate::from_ymd_opt(2026, 11, 30));
                                if let Ok(p) = std::env::var("LANRUJ_PNG3") {
                                    let w = s4.window.clone();
                                    glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || save_png(&w, &p));
                                }
                            });
                        }
                        None => eprintln!("selftest-index: nu găsesc formularul"),
                    }
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                        eprintln!("selftest-index: titlu={} / {}", s3.title.title(), s3.title.subtitle());
                        eprintln!("selftest-index: fișier:\n{}", std::fs::read_to_string(s3.journal.index_path()).unwrap_or_default());
                        let r = s3.journal.search("sanatate", lanruj_core::Filter::default(), 50);
                        eprintln!("selftest-index: căutare „sanatate”: {} pagini", r.len());
                        if let Ok(p) = std::env::var("LANRUJ_PNG") {
                            save_png(&s3.window, &p);
                        }
                    });
                });
            });
        }
        Ok("test-legaturi") => {
            let s = state.clone();
            glib::idle_add_local_once(move || {
                let q = s.right.quick.clone().expect("câmp");
                for t in ["- Harta: https://www.openstreetmap.org/#map=12/44.1/28.6", ". Rezervă la Delfinariu"] {
                    q.set_text(t);
                    q.emit_activate();
                }
                let date = s.shown.get();
                let r = PageRef::Day(date);
                let base = s.journal.load(date).expect("zi").items.len() - 1;
                s.start_edit(r, base);
                let s2 = s.clone();
                glib::idle_add_local_once(move || {
                    fn find<T: IsA<gtk::Widget>>(w: &gtk::Widget, class: &str) -> Vec<T> {
                        let mut out = Vec::new();
                        if w.has_css_class(class) && let Ok(t) = w.clone().downcast::<T>() {
                            out.push(t);
                        }
                        let mut c = w.first_child();
                        while let Some(ch) = c {
                            out.extend(find::<T>(&ch, class));
                            c = ch.next_sibling();
                        }
                        out
                    }
                    let root = s2.right.root.clone().upcast::<gtk::Widget>();
                    let v: gtk::TextView = find::<gtk::TextView>(&root, "editare").pop().expect("câmpul");
                    let buf = v.buffer();
                    let t = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
                    let a = t.find("Delfinariu").map(|b| t[..b].chars().count() as i32).expect("cuvântul");
                    buf.select_range(&buf.iter_at_offset(a), &buf.iter_at_offset(a + 10));
                    let mb: gtk::MenuButton = find::<gtk::MenuButton>(&root, "buton-legatura").pop().expect("butonul de legătură");
                    mb.popup();
                    let pop = mb.popover().expect("fereastra mică");
                    let e: gtk::Entry = find::<gtk::Entry>(pop.upcast_ref(), "adresa-legatura").pop().expect("adresa");
                    e.set_text("delfinariu-constanta.ro");
                    e.emit_activate();
                    eprintln!("selftest-legaturi: se salvează: {}", page::serialize_colored(&buf));
                    s2.finish_edit(Some(page::serialize_colored(&buf)));
                    let text = std::fs::read_to_string(s2.journal.day_path(date)).unwrap_or_default();
                    for l in text.lines().filter(|l| l.contains("http")) {
                        eprintln!("selftest-legaturi: fișier: {l}");
                    }
                    if let Ok(p) = std::env::var("LANRUJ_PNG") {
                        let w = s2.window.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || save_png(&w, &p));
                    }
                });
            });
        }
        Ok("test-deschide") => {
            // Legăturile din ziua arătată: activate-link pe etichete și „Deschide…” din meniu.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                fn all<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                    if let Ok(t) = w.clone().downcast::<T>() {
                        out.push(t);
                    }
                    let mut c = w.first_child();
                    while let Some(ch) = c {
                        all::<T>(&ch, out);
                        c = ch.next_sibling();
                    }
                }
                let mut labels: Vec<gtk::Label> = Vec::new();
                all(s.right.root.upcast_ref(), &mut labels);
                for l in labels.iter().filter(|l| l.label().contains("<a href")) {
                    eprintln!("selftest-deschide: etichetă: {}", l.label());
                    let _: bool = l.emit_by_name("activate-link", &[&"https://example.org/"]);
                }
                let mut buttons: Vec<gtk::Button> = Vec::new();
                all(s.right.root.upcast_ref(), &mut buttons);
                for b in buttons.iter().filter(|b| b.has_css_class("deschide-legatura")) {
                    eprintln!("selftest-deschide: meniu: {}", b.label().unwrap_or_default());
                    b.emit_clicked();
                }
                if let Ok(p) = std::env::var("LANRUJ_PNG") {
                    save_png(&s.window, &p);
                }
            });
        }
        Ok("test-export") => {
            // Exportul fără ferestre de salvare: pagina, o săptămână de zile ca PDF, arhiva.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(800), move || {
                let out = std::path::PathBuf::from(std::env::var("LANRUJ_IESIRE").unwrap_or_else(|_| "/tmp".into()));
                for (name, r) in [
                    ("pagina.pdf", s.test_export_current(&out.join("pagina.pdf"))),
                    ("zile.pdf", s.test_export_days(&out.join("zile.pdf"))),
                ] {
                    eprintln!("selftest-export: {name}: {r:?}");
                }
                eprintln!("selftest-export: arhiva: {:?}", export::write_zip(s.journal.root(), &out.join("jurnal.zip")));
                if let Some(app) = s.window.application() {
                    app.quit();
                }
            });
        }
        Ok("test-vim") => {
            // Tastele Vim pe ziua arătată: j j x (bifează a doua), j >> (sub cea de deasupra), dd (șterge), apoi fișierul.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                s.settings.borrow_mut().vim = true;
                gtk::prelude::GtkWindowExt::set_focus(&s.window, None::<&gtk::Widget>);
                let path = s.journal.day_path(s.shown.get());
                eprintln!("selftest-vim: înainte:\n{}", std::fs::read_to_string(&path).unwrap_or_default());
                let none = gdk::ModifierType::empty();
                for k in ["j", "j", "x", "j", "greater", "greater", "j", "d", "d"] {
                    let key = gdk::Key::from_name(k).expect("tastă");
                    let r = s.entry_key(key, none);
                    eprintln!("selftest-vim: {k} -> {r:?}, aleasă {:?}", s.selected.get().map(|(_, i)| i));
                }
                eprintln!("selftest-vim: după:\n{}", std::fs::read_to_string(&path).unwrap_or_default());
                if let Some(app) = s.window.application() {
                    app.quit();
                }
            });
        }
        Ok("test-bilet") => {
            // Bilet nou, scris și apoi fereastra închisă (ca la × sau Esc): biletul trebuie să rămână.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                s.quick_idea();
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                    fn find<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                        if let Some(x) = w.downcast_ref::<T>() {
                            out.push(x.clone());
                        }
                        let mut c = w.first_child();
                        while let Some(ch) = c {
                            find(&ch, out);
                            c = ch.next_sibling();
                        }
                    }
                    let mut tvs: Vec<gtk::TextView> = Vec::new();
                    find(s2.window.upcast_ref(), &mut tvs);
                    if let Some(tv) = tvs.iter().find(|t| t.has_css_class("bilet-nou")) {
                        tv.buffer().set_text("Bilet de probă, închis cu ×");
                    }
                    let mut ds: Vec<adw::Dialog> = Vec::new();
                    find(s2.window.upcast_ref(), &mut ds);
                    if let Some(d) = ds.first() {
                        d.close();
                    }
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                        let n = s3.journal.load_notes().unwrap_or_default();
                        eprintln!("selftest-bilet: {:?}", n.iter().map(|x| x.text.clone()).collect::<Vec<_>>());
                        if let Some(app) = s3.window.application() {
                            app.quit();
                        }
                    });
                });
            });
        }
        Ok("test-jurnal") => {
            // Jurnalul: scris, formatat, ora, listă, legătură spre un rând; apoi fișierul de pe disc.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                let t = s.today.get();
                let _ = s.journal.add(t, lanruj_core::parse_quick("o 11:00 Piața cu mama").expect("rând"), s.lang);
                s.go_diary(t);
                let buf = s.diary.view.buffer();
                let type_text = |txt: &str| {
                    let mut at = buf.iter_at_mark(&buf.get_insert());
                    buf.insert(&mut at, txt);
                };
                gtk::prelude::WidgetExt::activate_action(&s.window, "win.today", None).ok();
                s.diary.view.grab_focus();
                type_text("Azi a fost o zi ");
                gtk::prelude::WidgetExt::activate_action(&s.diary.view, "nimic", None).ok();
                s.diary_test_toggle("bold");
                type_text("foarte bună");
                s.diary_test_toggle("bold");
                type_text(", iar dimineața am fost la piață.");
                s.diary_test_time();
                type_text("Seara am citit ");
                s.diary_test_toggle("italic");
                type_text("o carte veche");
                s.diary_test_toggle("italic");
                type_text(".\n");
                s.diary_test_list("• ");
                type_text("pâine");
                s.diary_test_enter();
                type_text("lapte");
                s.diary_test_link_entry(t);
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(900), move || {
                    if let Ok(p) = std::env::var("LANRUJ_PNG") {
                        save_png(&s2.window, &p);
                    }
                    let text = std::fs::read_to_string(s2.journal.diary_path(s2.today.get())).unwrap_or_default();
                    eprintln!("selftest-jurnal-fisier:\n{text}");
                    s2.go(s2.today.get());
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                        if let Ok(p) = std::env::var("LANRUJ_PNG2") {
                            save_png(&s3.window, &p);
                        }
                        if let Some(app) = s3.window.application() {
                            app.quit();
                        }
                    });
                });
            });
        }
        Ok("test-jurnal2") => {
            // Listele pe niveluri, legăturile automate și căutarea.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                use gtk::gdk::{Key, ModifierType};
                let t = s.today.get();
                s.go_diary(t);
                let buf = s.diary.view.buffer();
                buf.set_text("");
                let none = ModifierType::empty();
                let typ = |txt: &str| {
                    for c in txt.chars() {
                        let mut at = buf.iter_at_mark(&buf.get_insert());
                        buf.insert(&mut at, &c.to_string());
                    }
                };
                let paste = |txt: &str| {
                    let mut at = buf.iter_at_mark(&buf.get_insert());
                    buf.insert(&mut at, txt);
                };
                let key = |k: Key, m: ModifierType| {
                    if s.diary_key(k, m) == glib::Propagation::Proceed && k == Key::Return {
                        let mut at = buf.iter_at_mark(&buf.get_insert());
                        buf.insert(&mut at, "\n");
                    }
                };
                paste("Vezi https://thinkroot.xyz/proiecte și www.exemplu.ro azi.");
                typ(" Scrie la ana@exemplu.ro mâine");
                key(Key::Return, none);
                s.diary_test_list("1. ");
                typ("unu");
                key(Key::Return, none);
                typ("doi");
                key(Key::Return, none);
                key(Key::Tab, none);
                typ("doi-unu");
                key(Key::Return, none);
                key(Key::Tab, none);
                typ("adânc");
                key(Key::Return, none);
                key(Key::Return, none);
                typ("doi-doi");
                key(Key::Return, none);
                key(Key::ISO_Left_Tab, ModifierType::SHIFT_MASK);
                typ("trei");
                key(Key::Return, none);
                key(Key::Return, none);
                typ("gata cu lista");
                key(Key::Return, none);
                s.diary_test_list("• ");
                typ("a");
                key(Key::Return, none);
                key(Key::Tab, none);
                typ("b");
                key(Key::Return, none);
                key(Key::BackSpace, none);
                typ("c");
                s.flush_diary();
                let text = std::fs::read_to_string(s.journal.diary_path(t)).unwrap_or_default();
                eprintln!("selftest-jurnal2-fisier:\n{text}");
                let q = lanruj_core::search::Query::parse("doi-unu");
                eprintln!("selftest-cauta-jurnal: {:?}", s.journal.search_diary(&q, 10));
                s.open_search();
                s.cautare.entry.set_text("proiecte");
                s.cautare.run(&s);
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                    if let Ok(p) = std::env::var("LANRUJ_PNG2") {
                        save_png(&s2.window, &p);
                    }
                    s2.close_search();
                    s2.go_diary(s2.today.get());
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                        if let Ok(p) = std::env::var("LANRUJ_PNG") {
                            save_png(&s3.window, &p);
                        }
                        if let Some(app) = s3.window.application() {
                            app.quit();
                        }
                    });
                });
            });
        }
        Ok("test-jurnal3") => {
            // Fonturi pe rânduri și jurnalul ca PDF.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                let t = s.today.get();
                s.go_diary(t);
                let buf = s.diary.view.buffer();
                buf.set_text("");
                let put = |txt: &str| {
                    let mut at = buf.iter_at_mark(&buf.get_insert());
                    buf.insert(&mut at, txt);
                };
                put("Primul rând, scris de mână cu Caveat.");
                s.diary_test_font(Some("Caveat"));
                put("\nAl doilea rând, cu Lora, un font cu serife.");
                s.diary_test_font(Some("Lora"));
                put("\nUn titlu cu Patrick Hand");
                s.diary_test_font(Some("Patrick Hand"));
                s.diary_test_title();
                put("\nUn subtitlu");
                s.diary_test_line("r:subtitlu");
                put("\nUn rând foarte mare.");
                s.diary_test_size(Some(150), 2);
                put("\nTextul obișnuit, cu fontul din setări, **nu** se schimbă.\n");
                for k in 1..=40 {
                    put(&format!("Rândul {k}: o zi lungă, cu multe de povestit, ca să se vadă cum trece textul pe foaia a doua.\n"));
                }
                s.flush_diary();
                let text = std::fs::read_to_string(s.journal.diary_path(t)).unwrap_or_default();
                eprintln!("selftest-jurnal3-fisier:\n{}", text.lines().take(8).collect::<Vec<_>>().join("\n"));
                if let Ok(p) = std::env::var("LANRUJ_PDF") {
                    let r = s.diary_print().expect("jurnal").write_pdf(std::path::Path::new(&p));
                    eprintln!("selftest-jurnal3-pdf: {r:?}");
                }
                buf.place_cursor(&buf.start_iter());
                s.diary.view.scroll_to_iter(&mut buf.start_iter(), 0.0, false, 0.0, 0.0);
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                    if let Ok(p) = std::env::var("LANRUJ_PNG") {
                        save_png(&s2.window, &p);
                    }
                    if let Some(app) = s2.window.application() {
                        app.quit();
                    }
                });
            });
        }
        Ok("test-despre") => {
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                if let Some(app) = s.window.application() {
                    app.activate_action("about", None);
                }
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(1500), move || {
                    if let Ok(p) = std::env::var("LANRUJ_PNG") {
                        save_png(&s2.window, &p);
                    }
                    if let Some(app) = s2.window.application() {
                        app.quit();
                    }
                });
            });
        }
        Ok("test-tipar") => {
            // Foile de tipar ale Monitorizării, direct în LANRUJ_IESIRE/monitorizare.pdf.
            let s = state.clone();
            glib::idle_add_local_once(move || {
                let t = s.today.get();
                let out = std::path::PathBuf::from(std::env::var("LANRUJ_IESIRE").unwrap_or_else(|_| "/tmp".into())).join("monitorizare.pdf");
                eprintln!("selftest-tipar: {:?}", tiparire::Sheet::new(&s, t.year(), t.month()).write_pdf(&out));
                if let Some(app) = s.window.application() {
                    app.quit();
                }
            });
        }
        Ok("test-monitorizare") => {
            // Clic pe ziua de 3, apoi „Tură extra” din meniul ei; apoi fișierul lunii.
            fn all<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                if let Some(x) = w.downcast_ref::<T>() {
                    out.push(x.clone());
                }
                let mut c = w.first_child();
                while let Some(ch) = c {
                    all(&ch, out);
                    c = ch.next_sibling();
                }
            }
            let s = state.clone();
            let t = s.today.get();
            s.tracking_tab.set(monitorizare::Tab::Work);
            s.go_tracking(t.year(), t.month());
            glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                let mut bs: Vec<gtk::Button> = Vec::new();
                all(s.window.upcast_ref(), &mut bs);
                let day = bs.iter().find(|b| b.has_css_class("zi-serviciu") && b.tooltip_text().is_some_and(|t| t.contains(" 3 ")));
                let Some(day) = day else { eprintln!("selftest-monitorizare: ziua 3 lipsește"); return };
                day.emit_clicked();
                let mut items: Vec<gtk::Button> = Vec::new();
                all(day.upcast_ref(), &mut items);
                let mut labels: Vec<gtk::Label> = Vec::new();
                eprintln!("selftest-monitorizare: {} butoane în zi", items.len());
                if let Some(b) = items.iter().filter(|b| b.has_css_class("flat")).find(|b| { labels.clear(); all(b.upcast_ref(), &mut labels); labels.iter().any(|l| l.label() == "Concediu") }) {
                    eprintln!("selftest-monitorizare: apăs „Concediu”");
                    b.emit_clicked();
                }
                // Ziua de 4: ore suplimentare 08:00-12:00, din formularul meniului.
                let s3 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                    let mut bs: Vec<gtk::Button> = Vec::new();
                    all(s3.window.upcast_ref(), &mut bs);
                    let Some(day) = bs.iter().find(|b| b.has_css_class("zi-serviciu") && b.tooltip_text().is_some_and(|t| t.contains(" 5 "))) else { return };
                    let mut es: Vec<gtk::Entry> = Vec::new();
                    all(day.upcast_ref(), &mut es);
                    let ph = |e: &gtk::Entry, t: &str| e.placeholder_text().as_deref() == Some(t);
                    if let (Some(from), Some(to)) = (es.iter().find(|e| ph(e, "08:00")), es.iter().find(|e| ph(e, "12:00"))) {
                        from.set_text("09:00");
                        to.set_text("11:00");
                        if let Some(n) = es.iter().find(|e| e.placeholder_text().is_some_and(|p| p.starts_with("notă"))) {
                            n.set_text("probă");
                        }
                        to.emit_activate();
                    }
                    eprintln!("selftest-monitorizare: {} câmpuri de ore", es.len());
                });
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(900), move || {
                    let t = s2.today.get();
                    eprintln!("selftest-monitorizare: fișierul:\n{}", std::fs::read_to_string(s2.journal.tracking_path(t.year(), t.month())).unwrap_or_default());
                    eprintln!("selftest-monitorizare: antet: {}", s2.title.subtitle());
                    if let Some(app) = s2.window.application() {
                        app.quit();
                    }
                });
            });
        }
        Ok("test-somn") => {
            // Enter în căsuța de noapte a zilei de azi trece la cea de zi; Enter acolo rămâne pe loc.
            fn all<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                if let Some(x) = w.downcast_ref::<T>() {
                    out.push(x.clone());
                }
                let mut c = w.first_child();
                while let Some(ch) = c {
                    all(&ch, out);
                    c = ch.next_sibling();
                }
            }
            fn boxes(s: &Rc<App>) -> Vec<gtk::Entry> {
                let mut es: Vec<gtk::Entry> = Vec::new();
                all(s.window.upcast_ref(), &mut es);
                es.into_iter().filter(|e| e.has_css_class("ore-somn")).collect()
            }
            fn which(s: &Rc<App>) -> String {
                let es = boxes(s);
                match es.iter().position(|e| e.has_focus() || e.focus_child().is_some()) {
                    Some(i) => format!("ziua {}, {}", i / 2 + 1, if i % 2 == 0 { "noaptea" } else { "ziua" }),
                    None => "nicio căsuță".into(),
                }
            }
            let s = state.clone();
            let t = s.today.get();
            s.tracking_tab.set(monitorizare::Tab::Sleep);
            s.go_tracking(t.year(), t.month());
            glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                let i = 2 * (s.today.get().day() as usize - 1);
                let es = boxes(&s);
                es[i].grab_focus();
                es[i].set_text("7:30");
                es[i].emit_activate();
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                    eprintln!("selftest-somn: după Enter la noapte: {}", which(&s2));
                    let es = boxes(&s2);
                    es[i + 1].set_text("1:15");
                    es[i + 1].emit_activate();
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                        eprintln!("selftest-somn: după Enter la zi: {}", which(&s3));
                        let t = s3.today.get();
                        eprintln!("selftest-somn: fișierul:\n{}", std::fs::read_to_string(s3.journal.tracking_path(t.year(), t.month())).unwrap_or_default());
                        if let Some(app) = s3.window.application() {
                            app.quit();
                        }
                    });
                });
            });
        }
        Ok("test-decripteaza") => {
            // Oprește criptarea: parola de acum, apoi butonul.
            fn all<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                if let Some(x) = w.downcast_ref::<T>() {
                    out.push(x.clone());
                }
                let mut c = w.first_child();
                while let Some(ch) = c {
                    all(&ch, out);
                    c = ch.next_sibling();
                }
            }
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                s.decrypt_dialog(|| eprintln!("selftest-decripteaza: gata"));
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                    let mut ps: Vec<gtk::PasswordEntry> = Vec::new();
                    all(s2.window.upcast_ref(), &mut ps);
                    for p in &ps {
                        p.set_text(&std::env::var("LANRUJ_PAROLA").unwrap_or_default());
                    }
                    let mut bs: Vec<gtk::Button> = Vec::new();
                    all(s2.window.upcast_ref(), &mut bs);
                    if let Some(b) = bs.iter().find(|b| b.label().as_deref() == Some("Oprește criptarea")) {
                        b.emit_clicked();
                    }
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(7000), move || {
                        let files = s3.journal.all_files();
                        let enc = files.iter().filter(|p| std::fs::read(p).map(|b| lanruj_core::crypt::is_encrypted(&b)).unwrap_or(false)).count();
                        eprintln!("selftest-decripteaza: {enc} din {} fișiere încă criptate; cheie pornită: {}", files.len(), lanruj_core::crypt::enabled(s3.journal.root()));
                        if let Some(app) = s3.window.application() {
                            app.quit();
                        }
                    });
                });
            });
        }
        Ok("test-incuie") => {
            // Ca la blocarea ecranului: Lanruj se încuie, apoi LANRUJ_SECRET îl deschide.
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                s.lock_now();
                eprintln!("selftest-incuie: încuiat, fereastra jurnalului vizibilă: {}", s.window.is_visible());
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(5000), move || {
                    eprintln!("selftest-incuie: după secret, fereastra jurnalului vizibilă: {}", s2.window.is_visible());
                    if let Some(app) = s2.window.application() {
                        app.quit();
                    }
                });
            });
        }
        Ok("test-portofel") => {
            // Pune parola LANRUJ_PAROLA în portofel (ca „Ține minte”), apoi ieșire.
            let s = state.clone();
            s.settings.borrow_mut().remember = true;
            let _ = s.settings.borrow().save();
            let root = s.journal.root().to_path_buf();
            let p = std::env::var("LANRUJ_PAROLA").unwrap_or_default();
            glib::spawn_future_local(async move {
                eprintln!("selftest-portofel: pus: {:?}", incuiere::keyring_set(root.clone(), p).await);
                eprintln!("selftest-portofel: citit înapoi: {}", incuiere::keyring_get(root).await.is_some());
                if let Some(app) = s.window.application() {
                    app.quit();
                }
            });
        }
        Ok("test-cripteaza") => {
            // Pornește criptarea ca un om: parola de două ori, Continuă, ultimele 4 caractere, Criptează.
            fn all<T: IsA<gtk::Widget>>(w: &gtk::Widget, out: &mut Vec<T>) {
                if let Some(x) = w.downcast_ref::<T>() {
                    out.push(x.clone());
                }
                let mut c = w.first_child();
                while let Some(ch) = c {
                    all(&ch, out);
                    c = ch.next_sibling();
                }
            }
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                s.encrypt_dialog(|| eprintln!("selftest-cripteaza: gata"));
                let s2 = s.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || {
                    let mut ps: Vec<gtk::PasswordEntry> = Vec::new();
                    all(s2.window.upcast_ref(), &mut ps);
                    for p in &ps {
                        p.set_text("parola-de-proba");
                    }
                    s2.window.queue_draw();
                    let w = s2.window.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                        if let Ok(p) = std::env::var("LANRUJ_PNG") {
                            save_png(&w, &p);
                        }
                    });
                    let mut bs: Vec<gtk::Button> = Vec::new();
                    all(s2.window.upcast_ref(), &mut bs);
                    let w = s2.window.clone();
                    let bs2 = bs.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                        if let Some(b) = bs2.iter().find(|b| b.label().as_deref() == Some("Continuă")) {
                            b.emit_clicked();
                        }
                        glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                            if let Ok(p) = std::env::var("LANRUJ_PNG2") {
                                save_png(&w, &p);
                            }
                        });
                    });
                    let s3 = s2.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(1400), move || {
                        let mut ls: Vec<gtk::Label> = Vec::new();
                        all(s3.window.upcast_ref(), &mut ls);
                        let code = ls.iter().find(|l| l.has_css_class("monospace")).map(|l| l.label().to_string()).unwrap_or_default();
                        eprintln!("selftest-cripteaza: cheia de recuperare: {code}");
                        let _ = std::fs::write(s3.journal.root().join(".cheie-de-proba"), &code);
                        let mut es: Vec<gtk::Entry> = Vec::new();
                        all(s3.window.upcast_ref(), &mut es);
                        if let Some(e) = es.iter().find(|e| e.max_length() == 4) {
                            e.set_text(&code[code.len() - 4..]);
                        }
                        let mut bs: Vec<gtk::Button> = Vec::new();
                        all(s3.window.upcast_ref(), &mut bs);
                        if let Some(b) = bs.iter().find(|b| b.label().as_deref() == Some("Criptează jurnalul")) {
                            eprintln!("selftest-cripteaza: butonul e activ: {}", b.is_sensitive());
                            b.emit_clicked();
                        }
                        let w = s3.window.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                            if let Ok(p) = std::env::var("LANRUJ_PNG3") {
                                save_png(&w, &p);
                            }
                        });
                        let s4 = s3.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(6000), move || {
                            let files = s4.journal.all_files();
                            let enc = files.iter().filter(|p| std::fs::read(p).map(|b| lanruj_core::crypt::is_encrypted(&b)).unwrap_or(false)).count();
                            eprintln!("selftest-cripteaza: {enc} din {} fișiere criptate; cheie pornită: {}", files.len(), lanruj_core::crypt::enabled(s4.journal.root()));
                            if let Some(app) = s4.window.application() {
                                app.quit();
                            }
                        });
                    });
                });
            });
        }
        Ok("test-poze") => {
            let s = state.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                let dir = std::env::var("LANRUJ_FISIERE").unwrap_or_default();
                let files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default();
                let mut files = files;
                files.sort();
                let r = PageRef::Day(s.shown.get());
                // O intrare cu o poză sub ea, mare și cu nume; restul pozelor în galerie, la sfârșit.
                let q = s.right.quick.clone().expect("câmp");
                q.set_text("o 11:00 Delfinariu, spectacolul cu delfini");
                q.emit_activate();
                let (pics, others): (Vec<_>, Vec<_>) = files.into_iter().partition(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("delfin")));
                s.attach_files_under(r, pics, Some(0));
                s.attach_files(r, others);
                s.set_attachment(r, 1, lanruj_core::attach::Attachment::Image { name: "Delfinariul din Constanța".into(), width: Some(380), path: format!("{}/delfinariu.jpg", s.shown.get().format("%Y-%m-%d")) });
                eprintln!("selftest-poze: fișierul zilei:\n{}", std::fs::read_to_string(s.journal.day_path(s.shown.get())).unwrap_or_default());
                if let Ok(p) = std::env::var("LANRUJ_PNG2") {
                    let s2 = s.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(1200), move || {
                        let imgs: Vec<poze::Shown> = poze::page_images(&s2, r, &s2.journal.load_ref(r).unwrap().items).into_iter().map(|(_, x)| x).collect();
                        poze::viewer(&s2, imgs, 1);
                        let w = s2.window.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                            fn find(w: &gtk::Widget, icon: &str, out: &mut Vec<gtk::Button>) {
                                if let Some(b) = w.downcast_ref::<gtk::Button>()
                                    && b.icon_name().as_deref() == Some(icon)
                                {
                                    out.push(b.clone());
                                }
                                let mut c = w.first_child();
                                while let Some(ch) = c {
                                    find(&ch, icon, out);
                                    c = ch.next_sibling();
                                }
                            }
                            fn subtitle(w: &gtk::Widget) -> Option<String> {
                                if let Some(t) = w.downcast_ref::<adw::WindowTitle>()
                                    && t.subtitle().contains(" / ")
                                {
                                    return Some(t.subtitle().to_string());
                                }
                                let mut c = w.first_child();
                                while let Some(ch) = c {
                                    if let Some(x) = subtitle(&ch) {
                                        return Some(x);
                                    }
                                    c = ch.next_sibling();
                                }
                                None
                            }
                            let mut zin = Vec::new();
                            find(w.upcast_ref(), "zoom-in-symbolic", &mut zin);
                            eprintln!("selftest-vizor: la început {:?}", subtitle(w.upcast_ref()));
                            if let Some(b) = zin.first() {
                                b.emit_clicked();
                                b.emit_clicked();
                            }
                            eprintln!("selftest-vizor: după ++ {:?}", subtitle(w.upcast_ref()));
                            let mut zout = Vec::new();
                            find(w.upcast_ref(), "zoom-out-symbolic", &mut zout);
                            if let Some(b) = zout.first() {
                                b.emit_clicked();
                            }
                            eprintln!("selftest-vizor: după - {:?}", subtitle(w.upcast_ref()));
                            let w2 = w.clone();
                            glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || save_png(&w2, &p));
                        });
                    });
                }
                if let Ok(p) = std::env::var("LANRUJ_PNG") {
                    let w = s.window.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || save_png(&w, &p));
                }
            });
        }
        Ok("test-culori") => {
            let s = state.clone();
            glib::idle_add_local_once(move || {
                let q = s.right.quick.clone().expect("câmp");
                for t in [". Sună la service pentru mașină", "- Prima zăpadă", "o 18:00 Cină cu familia"] {
                    q.set_text(t);
                    q.emit_activate();
                }
                let date = s.shown.get();
                let r = PageRef::Day(date);
                let day = s.journal.load(date).expect("zi");
                let base = day.items.len() - 3;
                // 1. din câmpul de editare: „Sună” în roșu, „mașină” cu marker galben
                s.start_edit(r, base);
                let s2 = s.clone();
                glib::idle_add_local_once(move || {
                    fn find<T: IsA<gtk::Widget>>(w: &gtk::Widget, class: &str) -> Vec<T> {
                        let mut out = Vec::new();
                        if w.has_css_class(class) && let Ok(t) = w.clone().downcast::<T>() {
                            out.push(t);
                        }
                        let mut c = w.first_child();
                        while let Some(ch) = c {
                            out.extend(find::<T>(&ch, class));
                            c = ch.next_sibling();
                        }
                        out
                    }
                    let root = s2.right.root.clone().upcast::<gtk::Widget>();
                    let v: gtk::TextView = find::<gtk::TextView>(&root, "editare").pop().expect("câmpul de editare");
                    let buf = v.buffer();
                    // „Sună” (după „. ”) în roșu
                    buf.select_range(&buf.iter_at_offset(2), &buf.iter_at_offset(6));
                    find::<gtk::Button>(&root, "text-c01c28")[0].emit_clicked();
                    let t = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
                    let start = t.find("mașină").map(|b| t[..b].chars().count() as i32).expect("mașină");
                    buf.select_range(&buf.iter_at_offset(start), &buf.iter_at_offset(start + 6));
                    find::<gtk::Button>(&root, "mark-f9f06b")[0].emit_clicked();
                    eprintln!("selftest-culori: câmpul arată: {}", buf.text(&buf.start_iter(), &buf.end_iter(), false));
                    eprintln!("selftest-culori: se salvează: {}", page::serialize_colored(&buf));
                    s2.finish_edit(Some(page::serialize_colored(&buf)));
                    let s3 = s2.clone();
                    glib::idle_add_local_once(move || {
                        // 2. toată intrarea, din meniu: nota în verde, evenimentul cu marker albastru
                        s3.color_entry(r, base + 1, Some((false, "#26a269".into())));
                        s3.color_entry(r, base + 2, Some((true, "#99c1f1".into())));
                        let text = std::fs::read_to_string(s3.journal.day_path(date)).unwrap_or_default();
                        for l in text.lines().filter(|l| l.contains("<") || l.contains("==")) {
                            eprintln!("selftest-culori: fișier: {l}");
                        }
                        if let Ok(p) = std::env::var("LANRUJ_PNG") {
                            let w = s3.window.clone();
                            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || save_png(&w, &p));
                        }
                        // Încă o captură, cu bara de culori deschisă pe prima intrare.
                        if let Ok(p2) = std::env::var("LANRUJ_PNG2") {
                            let s4 = s3.clone();
                            glib::timeout_add_local_once(std::time::Duration::from_millis(700), move || {
                                s4.start_edit(r, base);
                                let w = s4.window.clone();
                                glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || save_png(&w, &p2));
                            });
                        }
                    });
                });
            });
        }
        Ok("ghid") => {
            let w = state.window.clone();
            glib::idle_add_local_once(move || {
                gtk::prelude::WidgetExt::activate_action(&w, "win.guide", None).ok();
                if let Ok(p) = std::env::var("LANRUJ_PNG") {
                    let w2 = w.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_millis(900), move || save_png(&w2, &p));
                }
            });
        }
        Ok("taste") => {
            let w = state.window.clone();
            glib::idle_add_local_once(move || {
                gtk::prelude::WidgetExt::activate_action(&w, "win.shortcuts", None).ok();
                capture_and_quit(&w);
            });
        }
        Ok("tava") => {
            // Fără systray (de exemplu într-o sesiune D-Bus separată): setarea trebuie să rămână oprită.
            let ok = state.set_tray(true);
            eprintln!("selftest-tava: pornită={ok}, iconiță={}", state.tray.borrow().is_some());
            state.window.close();
            let st = state.clone();
            glib::idle_add_local_once(move || {
                eprintln!("selftest-tava: după închidere, fereastra vizibilă={}", st.window.is_visible());
                st.set_tray(false);
                if let Some(a) = st.window.application() {
                    a.quit();
                }
            });
        }
        Ok("setari") => {
            let w = state.window.clone();
            glib::idle_add_local_once(move || {
                gtk::prelude::WidgetExt::activate_action(&w, "win.preferences", None).ok();
                capture_and_quit(&w);
            });
        }
        Ok("test-setari") => {
            // Schimbă hârtia și limba din dialogul de setări, ca un clic adevărat.
            gtk::prelude::WidgetExt::activate_action(&state.window, "win.preferences", None).ok();
            let w = state.window.clone();
            glib::idle_add_local_once(move || {
                fn rows(w: &gtk::Widget, out: &mut Vec<adw::ComboRow>) {
                    if let Some(r) = w.downcast_ref::<adw::ComboRow>() {
                        out.push(r.clone());
                    }
                    let mut c = w.first_child();
                    while let Some(ch) = c {
                        rows(&ch, out);
                        c = ch.next_sibling();
                    }
                }
                let mut v = Vec::new();
                rows(w.upcast_ref(), &mut v);
                eprintln!("selftest-setari: {} rânduri cu variante", v.len());
                if v.len() >= 4 {
                    v[0].set_selected(2); // Dungi
                    eprintln!("selftest-setari: clase după „Dungi”: {:?}", w.css_classes().iter().filter(|c| c.starts_with("hartie")).collect::<Vec<_>>());
                    v[3].set_selected(2); // English
                    let app = w.application().expect("aplicația");
                    glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
                        let nw = app.active_window().expect("fereastra nouă");
                        eprintln!("selftest-setari: după limbă, fereastra nouă: {} (aceeași={})", nw.title().unwrap_or_default(), nw == w.upcast::<gtk::Window>());
                        fn labels(w: &gtk::Widget, out: &mut Vec<String>) {
                            if let Some(l) = w.downcast_ref::<gtk::Label>() {
                                out.push(l.label().to_string());
                            }
                            let mut c = w.first_child();
                            while let Some(ch) = c {
                                labels(&ch, out);
                                c = ch.next_sibling();
                            }
                        }
                        let mut ls = Vec::new();
                        labels(nw.upcast_ref(), &mut ls);
                        eprintln!("selftest-setari: „Week” în bara laterală: {}", ls.iter().any(|l| l == "Week"));
                        nw.close();
                    });
                }
            });
        }
        Ok("saptamana") => {
            let w = state.today.get().iso_week();
            state.go_week(w.year(), w.week());
        }
        Ok("viitor") => {
            let (y, m) = state.future_start();
            state.go_future(y, m);
        }
        _ => {}
    }
}

/// Pentru probe: după o clipă (LANRUJ_JOS=1: derulat până jos), captura ferestrei în LANRUJ_PNG, apoi ieșire.
fn capture_and_quit(w: &adw::ApplicationWindow) {
    let Ok(p) = std::env::var("LANRUJ_PNG") else { return };
    let w = w.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(1200), move || {
        if std::env::var_os("LANRUJ_JOS").is_some() {
            fn scrolls(w: &gtk::Widget, out: &mut Vec<gtk::ScrolledWindow>) {
                if let Some(s) = w.downcast_ref::<gtk::ScrolledWindow>() {
                    out.push(s.clone());
                }
                let mut c = w.first_child();
                while let Some(ch) = c {
                    scrolls(&ch, out);
                    c = ch.next_sibling();
                }
            }
            let mut all = Vec::new();
            scrolls(w.upcast_ref(), &mut all);
            for s in all {
                let a = s.vadjustment();
                a.set_value(a.upper());
            }
        }
        glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
            save_png(&w, &p);
            if let Some(app) = w.application() {
                app.quit();
            }
        });
    });
}

/// Doar la dezvoltare: apasă singură câteva butoane, ca să verificăm legăturile
/// dintre fereastră și nucleu fără mouse (LANRUJ_SELFTEST=1, cu LANRUJ_DIR de probă).
pub fn selftest(s: &Rc<App>) {
    fn find_buttons(w: &gtk::Widget, class: &str, out: &mut Vec<gtk::Button>) {
        if let Some(b) = w.downcast_ref::<gtk::Button>()
            && b.has_css_class(class) {
                out.push(b.clone());
            }
        let mut c = w.first_child();
        while let Some(ch) = c {
            find_buttons(&ch, class, out);
            c = ch.next_sibling();
        }
    }
    let click = |root: &gtk::Widget, class: &str, nth: usize| {
        let mut v = Vec::new();
        find_buttons(root, class, &mut v);
        match v.get(nth) {
            Some(b) => b.emit_clicked(),
            None => eprintln!("selftest: nu găsesc butonul .{class}"),
        }
    };
    let q = s.right.quick.clone().expect("câmpul rapid");
    for t in [". Becuri", ". * Raport", ". Lampă", "o 9:30 Dentist"] {
        q.set_text(t);
        q.emit_activate();
    }
    click(s.right.root.upcast_ref(), "punct", 3);
    click(s.right.root.upcast_ref(), "semn", 2); // Lampă: făcută
    click(s.right.root.upcast_ref(), "semn", 2); // și înapoi
    // Migrarea zilei arătate
    gtk::prelude::WidgetExt::activate_action(&s.window, "win.migrate", None).ok();
    let left = s.left.root.clone().upcast::<gtk::Widget>();
    click(&left, "opt-maine", 0); // Becuri -> mâine
    click(&left, "opt-renunt", 0); // Raport -> renunț
    click(&left, "prog-luna", 0); // Lampă -> în lista lunii (Programează)
    // Răzgândire: Becuri rămâne totuși azi (copia de mâine trebuie să dispară)
    s.mig_select(0);
    click(&left, "opt-las", 0);
    s.mig_select(0);
    click(&left, "opt-maine", 0);
    eprintln!("selftest: titlu în migrare={} / {}", s.title.title(), s.title.subtitle());
    s.done_button.emit_clicked();
    eprintln!("selftest: după migrare, în migrare={} titlu={}", s.migrating(), s.title.title());
    // Editarea: „o 9:30 Dentist” devine sarcina „. Dentist” (poziția 3 în zi).
    let date = s.shown.get();
    s.start_edit(PageRef::Day(date), 3);
    let s2 = s.clone();
    glib::idle_add_local_once(move || {
        fn find_entry(w: &gtk::Widget) -> Option<gtk::TextView> {
            if let Some(e) = w.downcast_ref::<gtk::TextView>()
                && e.has_css_class("editare")
            {
                return Some(e.clone());
            }
            let mut c = w.first_child();
            while let Some(ch) = c {
                if let Some(e) = find_entry(&ch) {
                    return Some(e);
                }
                c = ch.next_sibling();
            }
            None
        }
        match find_entry(s2.right.root.upcast_ref()) {
            Some(v) => {
                let buf = v.buffer();
                eprintln!("selftest: câmpul de editare are „{}”", buf.text(&buf.start_iter(), &buf.end_iter(), false));
                buf.set_text(". Dentist");
                s2.finish_edit(Some(page::serialize_colored(&buf)));
            }
            None => eprintln!("selftest: EȘUAT, nu apare câmpul de editare"),
        }
        let s3 = s2.clone();
        glib::idle_add_local_once(move || {
            // Ștergerea primei intrări (Becuri), apoi „Anulează” din notificare nu se poate apăsa de aici;
            // verificăm doar ștergerea.
            s3.delete_entry(PageRef::Day(date), 0);
            eprintln!("selftest: gata, editare={:?}", s3.editing.get());
            // Luna: sarcină nouă, bifată; un rând în calendar; butonul Azi
            s3.go_month(date.year(), date.month());
            let q = s3.right.quick.clone().expect("câmp");
            q.set_text(". Plătește impozitul");
            q.emit_activate();
            q.set_text(". * Revizia mașinii");
            q.emit_activate();
            s3.toggle(PageRef::Month { year: date.year(), month: date.month() }, 0);
            s3.start_cal_edit(15);
            s3.finish_cal_edit(Some("Concert; Ziua lui Andrei".into()));
            eprintln!(
                "selftest: luna titlu={} / {} · butonul Azi vizibil={} · Migrează vizibil={}",
                s3.title.title(),
                s3.title.subtitle(),
                s3.today_button.is_visible(),
                s3.migrate_button.is_visible()
            );
            // Migrarea lunii: sarcinile neterminate din noiembrie trec în decembrie.
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.migrate", None).ok();
            eprintln!("selftest: migrarea lunii: {} / {}", s3.title.title(), s3.title.subtitle());
            let left = s3.left.root.clone().upcast::<gtk::Widget>();
            click(&left, "opt-maine", 0);
            click(&left, "opt-maine", 0);
            s3.done_button.emit_clicked();
            eprintln!("selftest: după migrarea lunii, în migrare={} titlu={}", s3.migrating(), s3.title.title());
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.next", None).ok();
            eprintln!("selftest: după „înainte” titlu={}", s3.title.title());
            // Pagina săptămânii: o sarcină în plan, apoi migrarea săptămânii spre cea următoare.
            s3.nav.emit_by_name::<()>("row-activated", &[&s3.nav_rows[2]]);
            eprintln!("selftest: săptămâna {} / {}", s3.title.title(), s3.title.subtitle());
            let q = s3.left.quick.clone().expect("câmp");
            q.set_text(". Curățenie în debara");
            q.emit_activate();
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.migrate", None).ok();
            eprintln!("selftest: migrarea săptămânii: {} / {}", s3.title.title(), s3.title.subtitle());
            click(&s3.left.root.clone().upcast::<gtk::Widget>(), "opt-maine", 0);
            s3.done_button.emit_clicked();
            eprintln!("selftest: după migrarea săptămânii titlu={}", s3.title.title());
            // Jurnalul viitor: câte o intrare pe fiecare pagină, apoi următoarele două luni.
            s3.nav.emit_by_name::<()>("row-activated", &[&s3.nav_rows[4]]);
            eprintln!("selftest: viitor {} / {}", s3.title.title(), s3.title.subtitle());
            for (q, t) in [(&s3.left.quick, ". 15 Revizia mașinii"), (&s3.right.quick, "o 7 Ziua lui Ion")] {
                let q = q.clone().expect("câmp");
                q.set_text(t);
                q.emit_activate();
            }
            // „Mută…” din meniul primei intrări din stânga: în lista lunii acesteia.
            click(&s3.left.root.clone().upcast::<gtk::Widget>(), "muta", 0);
            click(&s3.left.root.clone().upcast::<gtk::Widget>(), "muta-spre", 4); // Azi, Mâine, 2 săptămâni, apoi luna aceasta
            let s3 = s3.clone();
            glib::idle_add_local_once(move || {
                let nov = s3.journal.load_month(2026, 11).map(|m| m.tasks.len()).unwrap_or(0);
                let dec = s3.journal.load_ref(PageRef::Future { year: 2026, month: 12 }).map(|d| d.entries().filter(|e| e.is_open_task()).count()).unwrap_or(9);
                eprintln!("selftest: după „Mută”: sarcini în lista lui noiembrie={nov}, sarcini deschise în planuri/decembrie={dec}");
                gtk::prelude::WidgetExt::activate_action(&s3.window, "win.next", None).ok();
                eprintln!("selftest: viitor după „înainte” {}", s3.title.subtitle());
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.prev", None).ok();
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.prev", None).ok();
            eprintln!("selftest: viitor nu trece înapoi de luna viitoare: {}", s3.title.subtitle());
            gtk::prelude::WidgetExt::activate_action(&s3.window, "win.today", None).ok();
            eprintln!("selftest: după Azi titlu={} butonul Azi vizibil={}", s3.title.title(), s3.today_button.is_visible());
            s3.window.close();
            });
        });
    });
}

/// Doar la dezvoltare: salvează fereastra ca imagine PNG (pentru probe fără ecran).
pub fn save_png(w: &impl IsA<gtk::Widget>, path: &str) {
    let w = w.as_ref();
    let paintable = gtk::WidgetPaintable::new(Some(w));
    let (width, height) = (w.width() as f64, w.height() as f64);
    let snap = gtk::Snapshot::new();
    paintable.snapshot(&snap, width, height);
    let Some(node) = snap.to_node() else { return eprintln!("save_png: nimic de desenat") };
    let Some(native) = w.native() else { return };
    let Some(renderer) = native.renderer() else { return };
    let tex = renderer.render_texture(&node, None);
    match tex.save_to_png(path) {
        Ok(()) => eprintln!("save_png: {path}"),
        Err(e) => eprintln!("save_png: {e}"),
    }
}
