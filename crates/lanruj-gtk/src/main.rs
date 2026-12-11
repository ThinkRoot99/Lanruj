// SPDX-License-Identifier: GPL-3.0-or-later
//! Lanruj: jurnal în stilul Bullet Journal, pe fișiere Markdown.

mod activitati;
mod actualizari;
mod bara;
mod bilete;
mod cautare;
mod jurnal;
mod cheie;
mod incuiere;
mod integrare;
mod copii;
mod export;
mod fonturi;
mod ghid;
mod gol;
mod migrare;
mod monitorizare;
mod page;
mod poze;
mod preferinte;
mod prima;
#[cfg(debug_assertions)]
mod probe;
mod setari;
mod taste;
mod tava;
mod vederi;
mod tiparire;

use adw::prelude::*;
use chrono::{Datelike, Duration, Local, NaiveDate};
use gtk::{gdk, gio, glib};
#[cfg(debug_assertions)]
use gtk::glib::translate::IntoGlib;
use lanruj_core::{Day, Journal, Lang, PageRef, parse_quick};
use page::{Page, Side};
use migrare::{MigView, Migration};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub const APP_ID: &str = "io.github.ThinkRoot99.Lanruj";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Un text al interfeței, în limba aleasă, din `i18n/<limbă>/lanruj.ftl`.
pub fn tr(lang: Lang, id: &str) -> &'static str {
    lanruj_core::i18n::t(lang, id)
}

/// Numele celor 7 zile ale săptămânii (de luni), dintr-un text cu ele despărțite prin spații.
pub fn day_names(lang: Lang, id: &str) -> [&'static str; 7] {
    let mut out = [""; 7];
    for (o, n) in out.iter_mut().zip(tr(lang, id).split_whitespace()) {
        *o = n;
    }
    out
}

/// Un text cu valori (numere, nume): `trf(lang, "cautare-rezultate", &[("n", n.into())])`.
pub fn trf(lang: Lang, id: &str, args: &[(&str, lanruj_core::i18n::Arg)]) -> String {
    lanruj_core::i18n::tf(lang, id, args)
}

pub struct App {
    pub journal: Journal,
    pub lang: Lang,
    /// Ziua din pagina din dreapta; în stânga e ziua dinainte.
    pub shown: Cell<NaiveDate>,
    pub today: Cell<NaiveDate>,
    window: adw::ApplicationWindow,
    pub left: Page,
    pub right: Page,
    title: adw::WindowTitle,
    calendar: gtk::Calendar,
    today_count: gtk::Label,
    toasts: adw::ToastOverlay,
    calendar_busy: Cell<bool>,
    cotor: gtk::Box,
    /// Fereastra îngustă: o singură pagină.
    narrow: Cell<bool>,
    mig: RefCell<Option<Migration>>,
    /// Migrarea amânată cu „Mai târziu” (până la următoarea pornire).
    dismissed: Cell<Option<PageRef>>,
    normal_header: Vec<gtk::Widget>,
    mig_header: Vec<gtk::Widget>,
    progress: gtk::Box,
    done_button: gtk::Button,
    sched_button: RefCell<Option<gtk::MenuButton>>,
    /// Intrarea care se editează acum: (pagina, poziția).
    pub editing: Cell<Option<(PageRef, usize)>>,
    /// În timpul exportului: fără selecție, câmpuri de scris și butoane de adăugat.
    pub exporting: Cell<bool>,
    /// Pagina jurnalului (textul liber al zilelor).
    pub diary: Rc<jurnal::Diary>,
    /// Legăturile din jurnal, ținute minte până la următoarea salvare.
    pub diary_links: RefCell<Option<Vec<lanruj_core::diary::DiaryLink>>>,
    /// Biletele, lipite peste caiet (fiecare e un strat al acestui Overlay).
    pub notes_over: gtk::Overlay,
    pub notes_widgets: RefCell<Vec<gtk::Widget>>,
    /// Biletele din bara laterală și, cu bara strânsă, cele din butonul lor.
    pub notes_side: gtk::Box,
    pub notes_pop: gtk::Box,
    pub notes_button: gtk::MenuButton,
    pub notes_count: gtk::Label,
    /// Monitorizare: ziua aleasă cu tastatura, ca să rămână aleasă după schimbare.
    pub tracking_focus: Cell<Option<NaiveDate>>,
    /// Monitorizare → Somn: după Enter, căsuța de zi (nu cea de noapte) a zilei din `tracking_focus`.
    pub sleep_focus_day: Cell<bool>,
    /// Monitorizare: fila aleasă (Activități, Somn, Serviciu).
    pub tracking_tab: Cell<monitorizare::Tab>,
    /// Fila de activități aleasă (`None` = toate) și cât e derulată grila în lateral.
    pub tracking_group: RefCell<Option<String>>,
    pub tracking_scroll: Cell<f64>,
    /// Schema Vim: prima tastă dintr-o pereche (dd, gg, >>, <<).
    vim_pending: Cell<Option<char>>,
    /// Ziua din calendarul lunii care se editează acum.
    pub cal_editing: Cell<Option<u32>>,
    pub view: Cell<View>,
    pub caiet: gtk::Box,
    today_button: gtk::Button,
    migrate_button: gtk::Button,
    nav: gtk::ListBox,
    nav_rows: Vec<gtk::ListBoxRow>,
    pub settings: RefCell<setari::Settings>,
    /// Intrarea aleasă din tastatură (↑ ↓): (pagina, poziția).
    pub selected: Cell<Option<(PageRef, usize)>>,
    /// Iconița din systray, dacă e pornită.
    tray: RefCell<Option<ksni::blocking::Handle<tava::LanrujTray>>>,
    /// Bara laterală (lățimea și dacă e strânsă).
    bara: Rc<bara::Bara>,
    /// Căutarea și foaia care o arată în locul caietului.
    pub cautare: Rc<cautare::Cautare>,
    content_stack: gtk::Stack,
    searching: Cell<bool>,
    /// Ziua propusă în „Adaugă în index” (Ctrl+I) și dacă formularul trebuie deschis.
    pub index_add_date: Cell<Option<NaiveDate>>,
    index_add_open: Cell<bool>,
}

/// Ce ecran se vede.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Day,
    Month(i32, u32),
    /// Jurnalul viitor: luna din stânga (în dreapta, cea de după).
    Future(i32, u32),
    /// Pagina săptămânii (an și săptămână ISO).
    Week(i32, u32),
    /// Indexul.
    Index,
    /// Pagina unui rând din index (ziua și numărul din numele fișierului).
    Topic(NaiveDate, u8),
    /// Monitorizarea unei luni (Serviciu).
    Tracking(i32, u32),
    /// Jurnalul propriu-zis al unei zile: text liber, scris pe larg.
    Diary(NaiveDate),
}

/// Rulează în Flatpak? (Atunci unele lucruri trec prin portaluri: pornirea automată, legăturile, portofelul.)
pub fn in_flatpak() -> bool {
    std::path::Path::new("/.flatpak-info").exists()
}

/// Varianta finală e doar pachetul (Flatpak, AppImage), compilat cu LANRUJ_PACHET=1 sau recunoscut când rulează.
/// Orice altă compilare, din sursă, e varianta de dezvoltare: identitate proprie și jurnal separat, ca să nu se
/// atingă niciodată de jurnalul și setările variantei finale.
pub fn is_package() -> bool {
    option_env!("LANRUJ_PACHET").is_some_and(|v| !v.is_empty())
        || in_flatpak()
        || std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty())
}

/// Numele dosarelor proprii (cache, stare, fișiere temporare): „lanruj” pentru varianta finală,
/// „lanruj-dezvoltare” pentru cea de dezvoltare, ca să nu împartă niciun fișier.
pub fn dir_name() -> &'static str {
    if is_devel() { "lanruj-dezvoltare" } else { "lanruj" }
}

/// Varianta de dezvoltare? (Calculat o dată, la pornire.)
pub fn is_devel() -> bool {
    std::env::var_os("LANRUJ_DEVEL").is_some_and(|v| !v.is_empty())
}

/// Primul widget cu clasa dată, căutat în adâncime.
fn with_class(w: &gtk::Widget, class: &str) -> Option<gtk::Widget> {
    if w.has_css_class(class) {
        return Some(w.clone());
    }
    let mut c = w.first_child();
    while let Some(x) = c {
        if let Some(found) = with_class(&x, class) {
            return Some(found);
        }
        c = x.next_sibling();
    }
    None
}

fn today() -> NaiveDate {
    // Pentru capturile site-ului: LANRUJ_AZI=2026-11-21 (doar în versiunea de probă).
    #[cfg(debug_assertions)]
    if let Some(d) = std::env::var("LANRUJ_AZI").ok().and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok()) {
        return d;
    }
    Local::now().date_naive()
}

impl App {
    /// Cum se numește o zi față de azi: „Azi”, „Ieri”, „Mâine”, „Acum 5 zile”.
    pub fn relative(&self, d: NaiveDate) -> String {
        let n = (d - self.today.get()).num_days();
        let l = self.lang;
        match n {
            0 => tr(l, "app-today").into(),
            -1 => tr(l, "app-yesterday").into(),
            1 => tr(l, "app-tomorrow").into(),
            n if n < 0 => trf(l, "app-acum-zile", &[("n", (-n).into())]),
            n => trf(l, "app-peste-zile", &[("n", n.into())]),
        }
    }

    fn load(&self, d: NaiveDate) -> Day {
        match self.journal.load(d) {
            Ok(day) => day,
            Err(e) => {
                self.error(&e);
                Day::new(d)
            }
        }
    }

    fn error(&self, e: &std::io::Error) {
        // Erorile nucleului vin cu numele textului din fișierele de limbă („eroare-…”).
        let text = e.to_string();
        let text = if text.starts_with("eroare-") { tr(self.lang, &text).to_string() } else { text };
        let msg = format!("{} {text}", tr(self.lang, "app-could-not-read-or-write"));
        self.toast(&msg);
    }

    pub fn toast(&self, msg: &str) {
        self.toasts.add_toast(adw::Toast::new(msg));
    }

    /// Ce pagini se văd: pe fereastră îngustă una singură
    /// (în migrare, cea cu sarcinile de triat).
    fn layout(&self) {
        // Luna pe fereastră îngustă: calendarul și sarcinile una sub alta.
        let narrow = self.narrow.get() || self.settings.borrow().one_page;
        let month_stacked = narrow && matches!(self.view.get(), View::Month(..) | View::Future(..) | View::Week(..) | View::Index | View::Topic(..) | View::Tracking(..)) && !self.migrating();
        self.caiet.set_orientation(if month_stacked { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal });
        // Cele două pagini alăturate au mereu aceeași lățime, oricât text ar avea;
        // linia dintre ele e marginea din dreapta a paginii din stânga.
        self.caiet.set_homogeneous(!month_stacked);
        self.cotor.set_visible(false);
        if month_stacked {
            self.left.root.set_visible(true);
            self.right.root.set_visible(true);
            self.left.root.remove_css_class("cu-cotor");
            for p in [&self.left.root, &self.right.root] {
                p.add_css_class("singura");
            }
            return;
        }
        let (show_left, show_right) = match (narrow, self.migrating()) {
            (false, _) => (true, true),
            (true, true) => (true, false),
            (true, false) => (false, true),
        };
        self.left.root.set_visible(show_left);
        self.right.root.set_visible(show_right);
        let single = !(show_left && show_right);
        if single { self.left.root.remove_css_class("cu-cotor") } else { self.left.root.add_css_class("cu-cotor") }
        for p in [&self.left.root, &self.right.root] {
            if single { p.add_css_class("singura") } else { p.remove_css_class("singura") }
        }
    }

    #[cfg(debug_assertions)]
    fn cautare_first_target(&self) -> Option<(PageRef, usize)> {
        self.cautare.first_target()
    }

    fn refresh_index(self: &Rc<Self>) {
        let idx = self.journal.load_index().unwrap_or_else(|e| {
            self.error(&e);
            lanruj_core::Index::default()
        });
        let add = self.left.fill_index_manual(self, &idx);
        self.right.fill_index_auto(self, &self.journal.tags_index(), &self.journal.months_written());
        self.title.set_title("Index");
        let n = idx.items.iter().filter(|i| matches!(i, lanruj_core::IndexItem::Entry { .. })).count();
        self.title.set_subtitle(&trf(self.lang, "app-randuri-index", &[("n", n.into())]));
        if self.index_add_open.take() {
            glib::idle_add_local_once(move || add.popup());
        }
    }

    pub fn go_index(self: &Rc<Self>) {
        self.leave_search();
        if self.migrating() {
            self.end_migration(false);
        }
        self.editing.set(None);
        self.cal_editing.set(None);
        self.selected.set(None);
        self.view.set(View::Index);
        self.refresh();
    }

    pub fn index_add(self: &Rc<Self>, title: &str, start: NaiveDate, end: Option<NaiveDate>) {
        let res = self.journal.load_index().and_then(|mut idx| {
            idx.add(title, start, end, None);
            self.journal.save_index(&idx, self.lang)
        });
        match res {
            Ok(()) => self.toast(tr(self.lang, "app-added-to-the-index")),
            Err(e) => self.error(&e),
        }
        self.index_add_date.set(None);
        self.refresh();
    }

    /// Schimbă titlul și zilele unui rând (și titlul paginii lui, dacă are una).
    pub fn index_edit(self: &Rc<Self>, i: usize, title: &str, start: NaiveDate, end: Option<NaiveDate>) {
        let res = self.journal.load_index().and_then(|mut idx| {
            if let Some(lanruj_core::IndexItem::Entry { title: t, start: s, end: e, page }) = idx.items.get_mut(i) {
                *t = title.trim().to_string();
                *s = start;
                *e = end.filter(|x| *x > start);
                if let Some((pd, n)) = page {
                    self.journal.retitle_topic(*pd, *n, title)?;
                }
            }
            self.journal.save_index(&idx, self.lang)
        });
        if let Err(e) = res {
            self.error(&e);
        }
        self.refresh();
    }

    /// Clic pe un rând din index: deschide pagina lui (o creează la primul clic).
    pub fn open_index_item(self: &Rc<Self>, i: usize) {
        match self.journal.index_topic(i, self.lang) {
            Ok(Some((d, n))) => {
                self.leave_search();
                self.editing.set(None);
                self.selected.set(None);
                self.view.set(View::Topic(d, n));
                self.refresh();
                if let Some(q) = &self.left.quick {
                    q.grab_focus();
                }
            }
            Ok(None) => {}
            Err(e) => self.error(&e),
        }
    }

    /// Pagina unui rând din index: în stânga, ce scrii despre el; în dreapta, zilele lui pe scurt.
    fn refresh_topic(self: &Rc<Self>, date: NaiveDate, n: u8) {
        let lang = self.lang;
        let idx = self.journal.load_index().unwrap_or_default();
        let item = idx.items.iter().find_map(|it| match it {
            lanruj_core::IndexItem::Entry { title, start, end, page: Some(p) } if *p == (date, n) => Some((title.clone(), *start, *end)),
            _ => None,
        });
        let r = PageRef::Topic { date, n };
        let page = self.journal.load_ref(r).unwrap_or_else(|_| Day::new(date));
        let (title, start, end) = item.unwrap_or_else(|| (page.heading.clone().unwrap_or_default(), date, None));
        let range = lanruj_core::index::range_text(lang, start, end);
        self.left.fill(self, &page, r, &format!("Index · {range}"), &title, None);
        let count = end.map(|e| (e - start).num_days() + 1).unwrap_or(1).clamp(1, 62);
        self.right.fill_days(self, start, count, tr(lang, "app-day-by-day"), &range);
        self.title.set_title(&title);
        self.title.set_subtitle(&range);
    }

    pub fn index_remove(self: &Rc<Self>, i: usize) {
        let res = self.journal.load_index().and_then(|mut idx| {
            if i < idx.items.len() {
                idx.items.remove(i);
            }
            self.journal.save_index(&idx, self.lang)
        });
        if let Err(e) = res {
            self.error(&e);
        }
        self.refresh();
    }

    /// Mersul pe altă pagină închide căutarea (fără să mute cursorul).
    fn leave_search(&self) {
        if self.searching.get() {
            self.searching.set(false);
            self.content_stack.set_visible_child_name("caiet");
        }
    }

    /// Ctrl+F: arată căutarea în locul caietului.
    pub fn open_search(self: &Rc<Self>) {
        if self.migrating() {
            return;
        }
        self.searching.set(true);
        self.content_stack.set_visible_child_name("cautare");
        self.refresh();
        self.cautare.entry.grab_focus();
        self.cautare.run(self);
    }

    pub fn close_search(self: &Rc<Self>) {
        if !self.searching.get() {
            return;
        }
        self.searching.set(false);
        self.content_stack.set_visible_child_name("caiet");
        self.refresh();
        if let Some(q) = &self.right.quick {
            q.grab_focus();
        }
    }

    /// Un rezultat al căutării: deschide pagina lui, cu intrarea aleasă.
    pub fn open_result(self: &Rc<Self>, r: PageRef, index: usize) {
        self.searching.set(false);
        self.content_stack.set_visible_child_name("caiet");
        match r {
            PageRef::Day(d) => self.go(d),
            PageRef::Month { year, month } => self.go_month(year, month),
            PageRef::Week { year, week } => self.go_week(year, week),
            PageRef::Future { year, month } => self.go_future(year, month),
            PageRef::Topic { date, n } => {
                self.editing.set(None);
                self.view.set(View::Topic(date, n));
            }
        }
        self.selected.set(Some((r, index)));
        self.refresh();
        gtk::prelude::GtkWindowExt::set_focus(&self.window, None::<&gtk::Widget>);
    }

    pub fn change(self: &Rc<Self>, date: NaiveDate, f: impl FnOnce(&mut Day)) {
        if let Err(e) = self.journal.update(date, self.lang, f) {
            self.error(&e);
        }
        self.refresh();
    }

    pub fn toggle(self: &Rc<Self>, r: PageRef, index: usize) {
        use lanruj_core::{Kind, TaskState};
        let res = self.journal.update_ref(r, self.lang, |d| {
            if let Some(e) = d.entry_mut(index) {
                e.kind = match e.kind {
                    Kind::Task(TaskState::Open) => Kind::Task(TaskState::Done),
                    Kind::Task(TaskState::Done) => Kind::Task(TaskState::Open),
                    k => k,
                };
            }
        });
        if let Err(e) = res {
            self.error(&e);
        }
        self.refresh();
    }

    pub fn start_edit(self: &Rc<Self>, r: PageRef, index: usize) {
        self.editing.set(Some((r, index)));
        self.refresh();
    }

    /// Enter salvează (`Some`), Esc renunță (`None`).
    pub fn finish_edit(self: &Rc<Self>, text: Option<String>) {
        let Some((r, index)) = self.editing.take() else { return };
        if let Some(text) = text {
            let mut ok = true;
            if let Err(e) = self.journal.update_ref(r, self.lang, |d| ok = d.edit(index, &text)) {
                self.error(&e);
            } else if !ok {
                self.toast(tr(self.lang, "app-an-entry-cant-be-empty"));
            }
        }
        self.refresh();
        if let Some(q) = &self.right.quick {
            q.grab_focus();
        }
    }

    /// Șterge intrarea (cu notițele ei); un buton „Anulează” o pune la loc.
    pub fn window_night(&self) -> bool {
        self.window.has_css_class("noapte")
    }

    /// Culoarea întregii intrări (din meniul „Culoare…”): `(marker?, culoare)` sau `None` = fără culoare.
    pub fn color_entry(self: &Rc<Self>, r: PageRef, index: usize, paint: Option<(bool, String)>) {
        use lanruj_core::colors::{Paint, paint as do_paint};
        let res = self.journal.update_ref(r, self.lang, |d| {
            if let Some(e) = d.entry_mut(index) {
                let p = paint.as_ref().map(|(m, c)| if *m { Paint::Marker(c) } else { Paint::Color(c) });
                e.text = do_paint(&e.text, 0, usize::MAX, p);
            }
        });
        if let Err(e) = res {
            self.error(&e);
        }
        self.refresh();
    }

    /// Alege poze și fișiere (agrafa din câmpul de jos) și le pune în pagina câmpului.
    pub fn pick_files(self: &Rc<Self>, left: bool) {
        let Some(r) = self.quick_ref(left) else { return };
        let dialog = gtk::FileDialog::builder().title(tr(self.lang, "app-pictures-and-files")).modal(true).build();
        let weak = Rc::downgrade(self);
        dialog.open_multiple(Some(&self.window), gtk::gio::Cancellable::NONE, move |res| {
            let Some(s) = weak.upgrade() else { return };
            let Ok(list) = res else { return };
            let files: Vec<std::path::PathBuf> = (0..list.n_items())
                .filter_map(|i| list.item(i).and_downcast::<gtk::gio::File>())
                .filter_map(|f| f.path())
                .collect();
            s.attach_files(r, files);
        });
    }

    /// Alege poze și fișiere pentru o intrare anume (se pun sub ea).
    pub fn pick_files_under(self: &Rc<Self>, r: PageRef, index: usize) {
        let dialog = gtk::FileDialog::builder().title(tr(self.lang, "app-pictures-and-files")).modal(true).build();
        let weak = Rc::downgrade(self);
        dialog.open_multiple(Some(&self.window), gtk::gio::Cancellable::NONE, move |res| {
            let Some(s) = weak.upgrade() else { return };
            let Ok(list) = res else { return };
            let files: Vec<std::path::PathBuf> = (0..list.n_items())
                .filter_map(|i| list.item(i).and_downcast::<gtk::gio::File>())
                .filter_map(|f| f.path())
                .collect();
            s.attach_files_under(r, files, Some(index));
        });
    }

    pub fn window_widget(&self) -> gtk::Widget {
        self.window.clone().upcast()
    }

    pub fn set_attachment(self: &Rc<Self>, r: PageRef, index: usize, a: lanruj_core::attach::Attachment) {
        if let Err(e) = self.journal.set_attachment(r, index, a, self.lang) {
            self.error(&e);
        }
        self.refresh();
    }

    pub fn move_attachment(self: &Rc<Self>, r: PageRef, index: usize, under: Option<usize>) {
        if let Err(e) = self.journal.move_attachment(r, index, under, self.lang) {
            self.error(&e);
        }
        self.refresh();
    }

    /// Copiază fișierele lângă pagină (pozele mari micșorate) și le adaugă la sfârșitul ei.
    pub fn attach_files(self: &Rc<Self>, r: PageRef, files: Vec<std::path::PathBuf>) {
        self.attach_files_under(r, files, None);
    }

    /// Ca `attach_files`, dar sub intrarea `under`, dacă e dată.
    pub fn attach_files_under(self: &Rc<Self>, r: PageRef, files: Vec<std::path::PathBuf>, under: Option<usize>) {
        use lanruj_core::attach::is_image;
        let mut added = 0;
        for src in files {
            if !src.is_file() {
                continue;
            }
            let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("fisier").to_string();
            let res = self.journal.attach_target(r, &name).and_then(|(abs, rel)| {
                // Pozele mari se micșorează; totul se scrie prin jurnal (criptat, dacă e cazul).
                let data = match is_image(&name).then(|| resized_image(&src, &abs)).flatten() {
                    Some(d) => d,
                    None => std::fs::read(&src)?,
                };
                self.journal.write_bytes(&abs, &data)?;
                self.journal.add_attachment_line(r, &rel, &name, self.lang, under)
            });
            match res {
                Ok(()) => added += 1,
                Err(e) => self.error(&e),
            }
        }
        if added > 0 {
            let msg = trf(self.lang, "app-fisiere-adaugate", &[("n", added.into())]);
            self.toast(&msg);
        }
        self.refresh();
    }

    /// Scoate din pagină rândul unei poze sau al unui fișier (fișierul rămâne pe disc).
    pub fn remove_line(self: &Rc<Self>, r: PageRef, index: usize) {
        let res = self.journal.update_ref(r, self.lang, |d| {
            if index < d.items.len() && matches!(d.items[index], lanruj_core::Item::Other(_)) {
                d.items.remove(index);
            }
        });
        if let Err(e) = res {
            self.error(&e);
        }
        self.refresh();
    }

    /// Tab / Shift+Tab: intrarea trece sub cea de deasupra (notiță a ei) sau iese înapoi.
    pub fn indent_entry(self: &Rc<Self>, r: PageRef, index: usize, right: bool) {
        let mut ok = false;
        if let Err(e) = self.journal.update_ref(r, self.lang, |d| ok = d.indent(index, right)) {
            self.error(&e);
        }
        if !ok && right {
            self.toast(tr(self.lang, "app-the-entry-goes-under-the"));
        }
        self.refresh();
    }

    /// Mută intrarea pe altă pagină (din meniul „Mută…”).
    pub fn move_entry(self: &Rc<Self>, r: PageRef, index: usize, to: PageRef) {
        match self.journal.move_entry(r, index, to, self.lang) {
            Ok(()) => {
                let msg = trf(self.lang, "app-mutata", &[("unde", migrare::page_short(self.lang, to).into())]);
                self.toast(&msg);
            }
            Err(e) => self.error(&e),
        }
        self.refresh();
    }

    pub fn delete_entry(self: &Rc<Self>, r: PageRef, index: usize) {
        let day = match self.journal.load_ref(r) {
            Ok(d) => d,
            Err(e) => return self.error(&e),
        };
        if !matches!(day.items.get(index), Some(lanruj_core::Item::Entry(_))) {
            return;
        }
        let removed: Vec<lanruj_core::Item> = day.items[index..=index + day.children_count(index)].to_vec();
        if let Err(e) = self.journal.update_ref(r, self.lang, |d| {
            d.remove(index);
        }) {
            self.error(&e);
            return;
        }
        self.refresh();
        let toast = adw::Toast::builder()
            .title(tr(self.lang, "app-entry-deleted"))
            .button_label(tr(self.lang, "bilete-undo"))
            .build();
        let weak = Rc::downgrade(self);
        toast.connect_button_clicked(move |_| {
            let Some(s) = weak.upgrade() else { return };
            let items = removed.clone();
            if let Err(e) = s.journal.update_ref(r, s.lang, move |d| {
                let at = index.min(d.items.len());
                d.items.splice(at..at, items);
            }) {
                s.error(&e);
            }
            s.refresh();
        });
        self.toasts.add_toast(toast);
    }

    /// Pagina pe care scrie câmpul de jos (cel din stânga sau cel din dreapta).
    fn quick_ref(&self, left: bool) -> Option<PageRef> {
        // În migrare, câmpul de jos scrie pe ziua din dreapta (mâine).
        Some(match (self.mig.borrow().as_ref().map(|m| m.target), self.view.get()) {
            (Some(target), _) => target,
            (None, View::Month(year, month)) => PageRef::Month { year, month },
            (None, View::Future(year, month)) => {
                let (year, month) = if left { (year, month) } else { lanruj_core::migrate::next_month(year, month) };
                PageRef::Future { year, month }
            }
            (None, View::Week(year, week)) => PageRef::Week { year, week },
            (None, View::Index | View::Tracking(..) | View::Diary(_)) => return None,
            (None, View::Topic(date, n)) => PageRef::Topic { date, n },
            (None, View::Day) => PageRef::Day(self.shown.get()),
        })
    }

    fn quick_add(self: &Rc<Self>, entry: &gtk::Entry, left: bool) {
        let Some(e) = parse_quick(&entry.text()) else { return };
        let Some(r) = self.quick_ref(left) else { return };
        match self.journal.update_ref(r, self.lang, |d| d.push(e)) {
            Ok(_) => entry.set_text(""),
            Err(err) => self.error(&err),
        }
        self.refresh();
    }
}

impl App {
    /// Pornește sau oprește iconița din systray. Dacă sistemul nu are systray,
    /// setarea rămâne oprită și apare un mesaj.
    fn set_tray(&self, on: bool) -> bool {
        if on {
            if self.tray.borrow().is_some() {
                return true;
            }
            match tava::start(self.lang) {
                Some(h) => {
                    *self.tray.borrow_mut() = Some(h);
                    true
                }
                None => {
                    self.toast(tr(self.lang, "app-there-is-no-system-tray"));
                    false
                }
            }
        } else {
            if let Some(h) = self.tray.borrow_mut().take() {
                h.shutdown().wait();
            }
            true
        }
    }

    /// Aplică setările care se văd pe loc: hârtia și noaptea; apoi le salvează.
    fn apply_settings(&self) {
        let s = self.settings.borrow().clone();
        for c in self.window.css_classes() {
            if c.starts_with("hartie-") || c.starts_with("culoare-") {
                self.window.remove_css_class(&c);
            }
        }
        for c in s.css_classes() {
            self.window.add_css_class(&c);
        }
        set_text_size(s.text, &s.font);
        set_diary_size(s.text, &s.font, s.diary_text);
        self.layout();
        adw::StyleManager::default().set_color_scheme(match s.scheme {
            setari::Scheme::System => adw::ColorScheme::Default,
            setari::Scheme::Light => adw::ColorScheme::ForceLight,
            setari::Scheme::Dark => adw::ColorScheme::ForceDark,
        });
        if let Err(e) = s.save() {
            self.error(&e);
        }
    }

    /// Copia de siguranță: la pornire doar dacă e vremea ei; `now` = cerută din setări.
    /// Arhiva se face pe alt fir, ca fereastra să nu aștepte.
    pub fn backup(self: &Rc<Self>, now: bool) {
        let s = self.settings.borrow().clone();
        let (dir, today) = (s.backup_folder(), self.today.get());
        if !now && !copii::due(&dir, s.backup, today) {
            return;
        }
        let root = self.journal.root().to_path_buf();
        let keep = s.backup_keep;
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let res = gio::spawn_blocking(move || copii::make(&root, &dir, today, keep)).await;
            let Some(app) = weak.upgrade() else { return };
            match res {
                Ok(Ok(p)) if now => {
                    let msg = trf(app.lang, "app-copia-gata", &[("cale", p.display().to_string().into())]);
                    app.toast(&msg);
                }
                Ok(Ok(_)) => {}
                Ok(Err(e)) => app.error(&e),
                Err(_) => app.error(&std::io::Error::other(tr(app.lang, "app-copia-s-a-oprit"))),
            }
        });
    }
}

/// O poză JPEG sau PNG cu latura mare peste 2000 de pixeli, micșorată și întoarsă după EXIF.
/// `None` = nu e nevoie sau nu s-a putut (se copiază așa cum e).
fn resized_image(src: &std::path::Path, dst: &std::path::Path) -> Option<Vec<u8>> {
    const MAX: i32 = 2000;
    let ext = dst.extension()?.to_str()?.to_lowercase();
    let format = match ext.as_str() {
        "jpg" | "jpeg" => "jpeg",
        "png" => "png",
        _ => return None,
    };
    let pb = gtk::gdk_pixbuf::Pixbuf::from_file(src).ok()?;
    let pb = pb.apply_embedded_orientation().unwrap_or(pb);
    let (w, h) = (pb.width(), pb.height());
    if w.max(h) <= MAX {
        return None;
    }
    let scale = MAX as f64 / w.max(h) as f64;
    let small = pb.scale_simple((w as f64 * scale) as i32, (h as f64 * scale) as i32, gtk::gdk_pixbuf::InterpType::Bilinear)?;
    let opts: &[(&str, &str)] = if format == "jpeg" { &[("quality", "90")] } else { &[] };
    small.save_to_bufferv(format, opts).ok()
}

thread_local! {
    /// Mărimile textului, mărite sau micșorate după setare (peste style.css).
    static TEXT_CSS: gtk::CssProvider = {
        let p = gtk::CssProvider::new();
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &p, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
        }
        p
    };
}

/// Regulile din style.css cu mărimea textului înmulțită cu `pct`/100,
/// plus textul obișnuit al ferestrei.
/// Regulile din style.css cu mărimea textului înmulțită cu `pct`/100 și, în pagini, cu `page`
/// (fonturile de mână se măresc puțin); plus fontul ales pentru paginile caietului.
fn text_css(pct: u32, font: Option<&fonturi::Font>) -> String {
    let page = font.map(|f| f.scale).unwrap_or(1.0);
    let mut out = String::new();
    if let Some(f) = font {
        out.push_str(&format!(
            ".pagina, .pagina label, .pagina entry, .pagina text, .pagina textview, .pagina button, .pagina calendar {{ font-family: \"{}\"; }}\n",
            f.family
        ));
    }
    if pct == 100 && page == 1.0 {
        return out;
    }
    let f = pct as f64 / 100.0 * page;
    let mut css = include_str!("style.css").to_string();
    while let Some(a) = css.find("/*") {
        let Some(b) = css[a..].find("*/") else { break };
        css.replace_range(a..a + b + 2, "");
    }
    out.push_str(&format!("window {{ font-size: {pct}%; }}\n"));
    if page != 1.0 {
        out.push_str(&format!(".pagina {{ font-size: {:.0}%; }}\n", page * 100.0));
    }
    for block in css.split('}') {
        let Some((sel, body)) = block.split_once('{') else { continue };
        for decl in body.split(';') {
            if let Some((k, v)) = decl.split_once(':')
                && k.trim() == "font-size"
                && let Some(px) = v.trim().strip_suffix("px").and_then(|n| n.trim().parse::<f64>().ok())
            {
                out.push_str(&format!("{} {{ font-size: {:.1}px; }}\n", sel.trim(), px * f));
            }
        }
    }
    out
}

pub fn set_text_size(pct: u32, font: &str) {
    TEXT_CSS.with(|p| p.load_from_string(&text_css(pct, fonturi::by_key(font))));
}

thread_local! {
    /// Mărimea textului din jurnal (peste celelalte mărimi), aleasă în jurnal.
    static DIARY_CSS: gtk::CssProvider = {
        let p = gtk::CssProvider::new();
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &p, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
        }
        p
    };
}

/// Textul jurnalului: 16 px, cu mărimea din setări, mărirea fontului și mărimea aleasă pentru jurnal.
pub fn set_diary_size(pct: u32, font: &str, diary: u32) {
    let scale = fonturi::by_key(font).map(|f| f.scale).unwrap_or(1.0);
    let px = 16.0 * pct as f64 / 100.0 * scale * diary as f64 / 100.0;
    DIARY_CSS.with(|p| p.load_from_string(&format!("textview.jurnal-text, textview.jurnal-text text {{ font-size: {px:.1}px; }}")));
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        // Iconițele din dosarul proiectului, cât timp aplicația nu e instalată.
        let theme = gtk::IconTheme::for_display(&display);
        theme.add_search_path(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/icons"));
    }
    gtk::Window::set_default_icon_name(APP_ID);
}

/// Un rând din bara laterală: iconița, numele și (opțional) un număr.
/// Întoarce și ce dispare când bara e strânsă.
fn nav_row(icon: &str, text: &str, extra: Option<&gtk::Label>) -> (gtk::ListBoxRow, gtk::Box, Vec<gtk::Widget>) {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    b.append(&gtk::Image::from_icon_name(icon));
    let l = gtk::Label::builder().label(text).xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).build();
    b.append(&l);
    let mut hide: Vec<gtk::Widget> = vec![l.upcast()];
    if let Some(e) = extra {
        b.append(e);
        hide.push(e.clone().upcast());
    }
    let row = gtk::ListBoxRow::builder().child(&b).tooltip_text(text).build();
    (row, b, hide)
}

fn build_ui(app: &adw::Application) {
    // A doua pornire aduce în față fereastra deja deschisă (sau pe cea de încuiere).
    if incuiere::present_lock() {
        return;
    }
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    // Doar la probe: o încuietoare pusă înainte de pornire (LANRUJ_PUNE_INCUIETOARE=pin:1234).
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("LANRUJ_PUNE_INCUIETOARE")
        && let Some((kind, secret)) = v.split_once(':')
    {
        let _ = incuiere::set_lock(Some(secret));
        let mut st = setari::Settings::load();
        st.lock = if kind == "pin" { setari::Lock::Pin } else { setari::Lock::Password };
        st.lock_on_screen = true;
        let _ = st.save();
    }
    let root = Journal::default_root();
    // Prima pornire: limba, hârtia și criptarea, apoi caietul.
    if prima::needed(&root) {
        prima::show(app, root, build_main);
        return;
    }
    let settings = setari::Settings::load();
    let lang = settings.lang();
    // Jurnal criptat: fereastra cu parola apare imediat; dacă parola e ținută minte,
    // portofelul de chei o dă (după ce se deblochează) și fereastra se închide singură.
    if lanruj_core::crypt::enabled(&root) {
        let opened = Rc::new(Cell::new(false));
        let o = opened.clone();
        let win = cheie::unlock_window(app, root.clone(), lang, move |app, key| {
            if !o.replace(true) {
                build_main(app, Some(key));
            }
        });
        if settings.remember {
            let app = app.clone();
            glib::spawn_future_local(async move {
                let Some(p) = incuiere::keyring_get(root.clone()).await else { return };
                let r = root.clone();
                let Some(k) = gio::spawn_blocking(move || lanruj_core::crypt::unlock(&r, &p).ok()).await.ok().flatten() else { return };
                if !opened.replace(true) {
                    build_main(&app, Some(std::sync::Arc::new(k)));
                    win.destroy();
                }
            });
        }
        return;
    }
    // Jurnal necriptat cu încuietoare: întâi parola sau PIN-ul.
    if settings.lock != setari::Lock::None {
        incuiere::lock_window(app, lang, incuiere::Check::Lock(settings.lock), |app| build_main(app, None));
        return;
    }
    build_main(app, None);
}

/// Fereastra jurnalului, cu cheia (dacă jurnalul e criptat și a fost deschis).
fn build_main(app: &adw::Application, key: Option<std::sync::Arc<lanruj_core::crypt::Key>>) {
    let settings = setari::Settings::load();
    let lang = settings.lang();
    let journal = Journal::new(Journal::default_root());
    journal.set_key(key);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Lanruj")
        .default_width(1240)
        .default_height(780)
        .width_request(360)
        .height_request(420)
        .build();
    window.add_css_class("lanruj");
    if is_devel() {
        // Bara cu dungi a versiunilor de dezvoltare din GNOME: nu se poate confunda cu varianta finală.
        window.add_css_class("devel");
        window.set_title(Some("Lanruj (dezvoltare)"));
    }
    let style = adw::StyleManager::default();
    style.set_color_scheme(match settings.scheme {
        setari::Scheme::System => adw::ColorScheme::Default,
        setari::Scheme::Light => adw::ColorScheme::ForceLight,
        setari::Scheme::Dark => adw::ColorScheme::ForceDark,
    });
    for c in settings.css_classes() {
        window.add_css_class(&c);
    }
    set_text_size(settings.text, &settings.font);
    set_diary_size(settings.text, &settings.font, settings.diary_text);
    let set_night = {
        let w = window.clone();
        move |s: &adw::StyleManager| {
            if s.is_dark() { w.add_css_class("noapte") } else { w.remove_css_class("noapte") }
        }
    };
    set_night(&style);
    style.connect_dark_notify(set_night);

    // Bara laterală
    let today_count = gtk::Label::builder().css_classes(["dim-label", "caption"]).build();
    let nav = gtk::ListBox::builder().css_classes(["navigation-sidebar"]).build();
    let soon = tr(lang, "app-coming-in-a-later-step");
    let built = [
        nav_row("document-edit-symbolic", tr(lang, "app-day"), Some(&today_count)),
        nav_row("accessories-text-editor-symbolic", tr(lang, "cautare-journal"), None),
        nav_row("view-dual-symbolic", tr(lang, "app-week"), None),
        nav_row("view-grid-symbolic", tr(lang, "app-month"), None),
        nav_row("task-due-symbolic", tr(lang, "cautare-future-log"), None),
        nav_row("view-sort-ascending-symbolic", tr(lang, "cautare-tracking"), None),
        nav_row("view-list-bullet-symbolic", "Index", None),
    ];
    let rows: Vec<gtk::ListBoxRow> = built.iter().map(|(r, _, _)| r.clone()).collect();
    let row_boxes: Vec<gtk::Box> = built.iter().map(|(_, b, _)| b.clone()).collect();
    let mut hide_when_compact: Vec<gtk::Widget> = built.iter().flat_map(|(_, _, h)| h.clone()).collect();
    for (i, r) in rows.iter().enumerate() {
        if !matches!(i, 0..=6) {
            r.set_sensitive(false);
            r.set_tooltip_text(Some(if i == 4 { tr(lang, "app-in-version-two") } else { soon }));
        }
        nav.append(r);
    }
    nav.select_row(Some(&rows[0]));

    let calendar = gtk::Calendar::builder().css_classes(["calendar-mic"]).build();
    let side_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    side_box.append(&nav);
    // Biletele, în locul dintre meniu și calendar; cu bara strânsă, un buton care le arată.
    let notes_side = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).css_classes(["bilete-bara"]).build();
    let notes_scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).focusable(false).child(&notes_side).css_classes(["bilete"]).build();
    side_box.append(&notes_scroll);
    let notes_pop = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).width_request(230).css_classes(["bilete-bara"]).build();
    let pop_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(420)
        .focusable(false)
        .child(&notes_pop)
        .css_classes(["bilete"])
        .build();
    let notes_count = gtk::Label::new(None);
    let notes_button = gtk::MenuButton::builder()
        .child(&notes_count)
        .popover(&gtk::Popover::builder().child(&pop_scroll).build())
        .direction(gtk::ArrowType::Right)
        .tooltip_text(tr(lang, "app-notes"))
        .halign(gtk::Align::Center)
        .margin_top(6)
        .visible(false)
        .css_classes(["buton-bilete"])
        .build();
    side_box.append(&notes_button);
    // Calendarul se poate îngusta odată cu bara (taie din margini, fără bară de derulare).
    let cal_box = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .propagate_natural_width(true)
        .child(&calendar)
        .build();
    side_box.append(&cal_box);

    // Meniul principal: toate acțiunile care au taste, în submeniuri (GNOME arată singur tasta).
    let menu = gio::Menu::new();
    let section = |items: &[(&str, &str)]| {
        let m = gio::Menu::new();
        for (label, action) in items {
            m.append(Some(label), Some(action));
        }
        m
    };
    let first = section(&[(tr(lang, "cautare-search-the-journal"), "win.search")]);
    first.append_submenu(Some(tr(lang, "app-page")), &section(&[
        (tr(lang, "app-today"), "win.today"),
        (tr(lang, "app-go-to-date"), "win.goto"),
        (tr(lang, "app-previous-page"), "win.prev"),
        (tr(lang, "app-next-page"), "win.next"),
        (tr(lang, "app-migrate"), "win.migrate"),
        (tr(lang, "app-add-the-day-to-the"), "win.index-add"),
        (tr(lang, "bilete-new-note"), "win.idea"),
    ]));
    first.append_submenu(Some(tr(lang, "app-window")), &section(&[
        (tr(lang, "app-full-screen"), "win.fullscreen"),
        (tr(lang, "app-collapse-or-expand-the-sidebar"), "win.sidebar"),
        (tr(lang, "app-maximize-or-restore-the-window"), "win.maximize"),
        (tr(lang, "app-close-window"), "window.close"),
    ]));
    first.append_submenu(Some(tr(lang, "app-export-and-print")), &section(&[
        (tr(lang, "app-page-as-pdf"), "win.export-pdf"),
        (tr(lang, "app-several-days-as-pdf"), "win.export-pdf-days"),
        (tr(lang, "app-print-the-page"), "win.print"),
        (tr(lang, "app-print-several-days"), "win.print-days"),
        (tr(lang, "app-the-whole-journal-as-zip"), "win.export-zip"),
    ]));
    menu.append_section(None, &first);
    let second = section(&[(tr(lang, "app-preferences"), "win.preferences")]);
    second.append_submenu(Some(tr(lang, "app-help")), &section(&[
        (tr(lang, "ghid-guide"), "win.guide"),
        (tr(lang, "app-keyboard-shortcuts"), "win.shortcuts"),
        (tr(lang, "app-about-lanruj"), "app.about"),
    ]));
    menu.append_section(None, &second);
    menu.append_section(None, &section(&[(tr(lang, "app-quit"), "app.quit")]));
    let side_header = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
    let side_title = gtk::Label::builder().label("Lanruj").css_classes(["heading"]).ellipsize(gtk::pango::EllipsizeMode::End).build();
    side_header.set_title_widget(Some(&side_title));
    let toggle = gtk::Button::builder()
        .icon_name("sidebar-show-symbolic")
        .action_name("win.sidebar")
        .tooltip_text(tr(lang, "app-collapse-or-expand-the-sidebar-2"))
        .build();
    side_header.pack_start(&toggle);
    let search = gtk::Button::from_icon_name("edit-find-symbolic");
    search.set_action_name(Some("win.search"));
    search.set_tooltip_text(Some(tr(lang, "app-search-the-whole-journal-ctrl")));
    side_header.pack_end(&search);
    hide_when_compact.push(search.clone().upcast());
    hide_when_compact.push(cal_box.clone().upcast());
    hide_when_compact.push(notes_scroll.clone().upcast());
    let side_view = adw::ToolbarView::new();
    side_view.add_top_bar(&side_header);
    side_view.set_content(Some(&side_box));
    side_view.add_css_class("sidebar-pane");

    // Caietul
    let placeholder = tr(lang, "app-write-here-task-o-event");
    let left = Page::new(Side::Left, true, placeholder);
    let right = Page::new(Side::Right, true, placeholder);
    let caiet = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    caiet.add_css_class("caiet");
    let cotor = gtk::Box::new(gtk::Orientation::Vertical, 0);
    cotor.add_css_class("cotor");
    caiet.append(&left.root);
    caiet.append(&cotor);
    caiet.append(&right.root);
    // Caietul și, în locul lui, căutarea.
    let content_stack = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).build();
    content_stack.add_named(&caiet, Some("caiet"));
    let cautare = Rc::new(cautare::Cautare::new(lang));
    content_stack.add_named(&cautare.root, Some("cautare"));
    let diary = jurnal::Diary::new(lang);
    content_stack.add_named(&diary.root, Some("jurnal"));
    // Deasupra caietului: biletele lipite pe pagină și butonul de ieșire din ecranul complet.
    let over = gtk::Overlay::new();
    over.set_child(Some(&content_stack));

    let exit_full = gtk::Button::builder()
        .icon_name("view-restore-symbolic")
        .action_name("win.fullscreen")
        .tooltip_text(tr(lang, "app-leave-full-screen-esc"))
        .halign(gtk::Align::End)
        .valign(gtk::Align::Start)
        .margin_top(10)
        .margin_end(10)
        .visible(false)
        .css_classes(["circular", "osd", "iesire-ecran"])
        .build();
    over.add_overlay(&exit_full);
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&over));

    let title = adw::WindowTitle::new("", "");
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&title));
    let prev = gtk::Button::from_icon_name("go-previous-symbolic");
    prev.set_action_name(Some("win.prev"));
    prev.set_tooltip_text(Some(tr(lang, "app-previous-day-alt")));
    header.pack_start(&prev);
    let today_button = gtk::Button::builder()
        .label(tr(lang, "app-today"))
        .action_name("win.today")
        .tooltip_text(tr(lang, "app-back-to-today-in-the-2"))
        .visible(false)
        .build();
    header.pack_start(&today_button);
    // Meniul principal stă în antetul din dreapta, ca să rămână la îndemână și cu bara strânsă.
    let menu_button = gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).build();
    // F10 (din GNOME) deschide meniul; tot F10 îl și închide, nu doar Esc.
    if let Some(pop) = menu_button.popover() {
        let keys = gtk::EventControllerKey::new();
        let p = pop.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::F10 {
                p.popdown();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        pop.add_controller(keys);
    }
    header.pack_end(&menu_button);
    // Ecranul complet (fără marginile ferestrei) și ideea rapidă.
    let full = gtk::Button::builder().icon_name("view-fullscreen-symbolic").action_name("win.fullscreen").tooltip_text(tr(lang, "app-full-screen-shift-f11")).build();
    header.pack_end(&full);
    let idea = gtk::Button::builder().icon_name("lanruj-idee-symbolic").action_name("win.idea").tooltip_text(tr(lang, "app-new-note-ctrl-n")).build();
    header.pack_end(&idea);
    {
        let full = full.clone();
        window.connect_fullscreened_notify(move |w| {
            full.set_icon_name(if w.is_fullscreen() { "view-restore-symbolic" } else { "view-fullscreen-symbolic" });
        });
    }
    let next = gtk::Button::from_icon_name("go-next-symbolic");
    next.set_action_name(Some("win.next"));
    next.set_tooltip_text(Some(tr(lang, "app-next-day-alt")));
    header.pack_end(&next);
    let migrate = gtk::Button::builder()
        .child(&adw::ButtonContent::builder().icon_name("go-jump-symbolic").label(tr(lang, "app-migrate")).build())
        .action_name("win.migrate")
        .tooltip_text(tr(lang, "app-sort-the-days-unfinished-tasks"))
        .build();
    header.pack_end(&migrate);
    // Antetul din timpul migrării
    let later = gtk::Button::builder()
        .label(tr(lang, "app-later"))
        .tooltip_text(tr(lang, "app-stop-the-migration-your-choices"))
        .visible(false)
        .build();
    header.pack_start(&later);
    let done_button = gtk::Button::builder().label(tr(lang, "app-done")).visible(false).build();
    header.pack_end(&done_button);
    let progress = gtk::Box::builder().spacing(4).visible(false).valign(gtk::Align::Center).build();
    progress.add_css_class("progres");
    header.pack_end(&progress);
    let content_view = adw::ToolbarView::new();
    content_view.add_top_bar(&header);
    content_view.set_content(Some(&toasts));

    // Bara laterală (lățime fixă) și caietul.
    side_view.set_hexpand(false);
    let main_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    main_box.append(&side_view);
    let main_sep = gtk::Separator::new(gtk::Orientation::Vertical);
    main_box.append(&main_sep);
    content_view.set_hexpand(true);
    main_box.append(&content_view);
    window.set_content(Some(&main_box));
    let bara = Rc::new(bara::Bara::new(
        side_view.clone().upcast(),
        hide_when_compact,
        row_boxes,
        side_header.clone(),
        toggle.clone(),
        side_title.clone().upcast(),
        settings.sidebar_compact,
    ));
    bara.apply();

    // Pe ecran îngust: o singură pagină; și mai îngust: bara laterală ascunsă.
    let one_page = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 900sp").expect("condiție"));
    // Fereastra prea mică: bara rămâne doar cu iconițe.
    let narrow = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 700sp").expect("condiție"));
    for (apply, forced) in [(true, true), (false, false)] {
        let b = bara.clone();
        let f = move |_: &adw::Breakpoint| {
            b.forced.set(forced);
            b.apply();
        };
        if apply { narrow.connect_apply(f); } else { narrow.connect_unapply(f); }
    }
    window.add_breakpoint(narrow);

    let t = today();
    let state = Rc::new(App {
        journal,
        lang,
        shown: Cell::new(t),
        today: Cell::new(t),
        window: window.clone(),
        left,
        right,
        title,
        calendar: calendar.clone(),
        today_count,
        toasts,
        calendar_busy: Cell::new(false),
        cotor,
        narrow: Cell::new(false),
        mig: RefCell::new(None),
        dismissed: Cell::new(None),
        normal_header: vec![prev.upcast(), next.upcast()],
        mig_header: vec![later.clone().upcast(), progress.clone().upcast(), done_button.clone().upcast()],
        progress,
        done_button: done_button.clone(),
        sched_button: RefCell::new(None),
        editing: Cell::new(None),
        cal_editing: Cell::new(None),
        view: Cell::new(View::Day),
        caiet: caiet.clone(),
        today_button,
        migrate_button: migrate.clone(),
        nav: nav.clone(),
        nav_rows: rows.clone(),
        settings: RefCell::new(settings),
        tray: RefCell::new(None),
        bara: bara.clone(),
        cautare: cautare.clone(),
        content_stack,
        searching: Cell::new(false),
        index_add_date: Cell::new(None),
        index_add_open: Cell::new(false),
        selected: Cell::new(None),
        exporting: Cell::new(false),
        diary: diary.clone(),
        diary_links: RefCell::new(None),
        notes_over: over.clone(),
        notes_widgets: RefCell::new(Vec::new()),
        notes_side,
        notes_pop,
        notes_button,
        notes_count,
        tracking_focus: Cell::new(None),
        sleep_focus_day: Cell::new(false),
        tracking_tab: Cell::new(monitorizare::Tab::default()),
        tracking_group: RefCell::new(None),
        tracking_scroll: Cell::new(0.0),
        vim_pending: Cell::new(None),
    });
    if state.settings.borrow().tray {
        state.set_tray(true);
    }

    let a = gio::SimpleAction::new("preferences", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            s.show_preferences();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.preferences", &["<Control>comma"]);
    cautare.connect(&state);
    let a = gio::SimpleAction::new("search", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            if s.searching.get() {
                s.close_search();
            } else {
                s.open_search();
            }
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.search", &["<Control>f"]);
    // Exportul și tipărirea.
    for (name, f) in [
        ("export-pdf", App::export_pdf_current as fn(&Rc<App>)),
        ("export-pdf-days", App::export_pdf_days),
        ("print", App::print_current),
        ("print-days", App::print_days),
        ("export-zip", App::export_zip),
    ] {
        let a = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(&state);
        a.connect_activate(move |_, _| {
            if let Some(s) = weak.upgrade() {
                f(&s);
            }
        });
        window.add_action(&a);
    }
    app.set_accels_for_action("win.print", &["<Control>p"]);
    app.set_accels_for_action("win.export-pdf", &["<Control><Shift>e"]);
    // Ctrl+G: Mergi la data… (un calendar; clic pe o zi o deschide).
    let a = gio::SimpleAction::new("goto", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        let Some(s) = weak.upgrade() else { return };
        let lang = s.lang;
        let dialog = adw::Dialog::builder().title(tr(lang, "app-go-to-date")).content_width(340).build();
        let b = gtk::Box::new(gtk::Orientation::Vertical, 8);
        b.set_margin_top(6);
        b.set_margin_bottom(12);
        b.set_margin_start(12);
        b.set_margin_end(12);
        let cal = gtk::Calendar::new();
        let d = s.shown.get();
        if let Ok(dt) = glib::DateTime::from_local(d.year(), d.month() as i32, d.day() as i32, 12, 0, 0.0) {
            cal.select_day(&dt);
        }
        b.append(&cal);
        // Butonul deschide ziua aleasă (schimbarea lunii din săgeți nu deschide nimic).
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        row.set_halign(gtk::Align::End);
        let today_b = gtk::Button::with_label(tr(lang, "app-today"));
        let open_b = gtk::Button::builder().label(tr(lang, "app-open-the-day")).css_classes(["suggested-action"]).build();
        row.append(&today_b);
        row.append(&open_b);
        b.append(&row);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(&b));
        dialog.set_child(Some(&view));
        let (weak2, dl, c2) = (Rc::downgrade(&s), dialog.clone(), cal.clone());
        open_b.connect_clicked(move |_| {
            let dt = c2.date();
            if let (Some(app), Some(d)) = (weak2.upgrade(), NaiveDate::from_ymd_opt(dt.year(), dt.month() as u32, dt.day_of_month() as u32)) {
                dl.close();
                app.go(d);
            }
        });
        let (weak2, dl) = (Rc::downgrade(&s), dialog.clone());
        today_b.connect_clicked(move |_| {
            if let Some(app) = weak2.upgrade() {
                dl.close();
                app.go(app.today.get());
            }
        });
        dialog.set_default_widget(Some(&open_b));
        dialog.present(Some(&s.window));
    });
    window.add_action(&a);
    app.set_accels_for_action("win.goto", &["<Control>g"]);
    // F11: fereastra mărită pe tot ecranul (cu bara de sus a sistemului) și înapoi.
    // Ecranul complet: doar paginile caietului, fără bara laterală, antet și marginile ferestrei.
    let a = gio::SimpleAction::new("fullscreen", None);
    let w = window.clone();
    a.connect_activate(move |_, _| {
        if w.is_fullscreen() { w.unfullscreen() } else { w.fullscreen() }
    });
    window.add_action(&a);
    {
        let (side, sep, cv, exit) = (side_view.clone(), main_sep.clone(), content_view.clone(), exit_full.clone());
        window.connect_fullscreened_notify(move |w| {
            let full = w.is_fullscreen();
            side.set_visible(!full);
            sep.set_visible(!full);
            cv.set_reveal_top_bars(!full);
            exit.set_visible(full);
        });
    }
    // Esc iese din ecranul complet (dacă nu are altceva de făcut, de exemplu o fereastră deschisă).
    let keys = gtk::EventControllerKey::new();
    let w = window.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape && w.is_fullscreen() && gtk::prelude::GtkWindowExt::focus(&w).is_none_or(|f| !f.is::<gtk::Text>()) {
            w.unfullscreen();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(keys);
    app.set_accels_for_action("win.fullscreen", &["<Shift>F11"]);
    // Ideea rapidă: o fereastră mică; ideea intră în ziua de azi, de unde se mută apoi unde îi e locul.
    let a = gio::SimpleAction::new("idea", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            s.quick_idea();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.idea", &["<Control>n"]);
    let a = gio::SimpleAction::new("maximize", None);
    let w = window.clone();
    a.connect_activate(move |_, _| {
        if w.is_maximized() {
            w.unmaximize();
        } else {
            w.maximize();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.maximize", &["F11"]);
    // Ctrl+I: „Adaugă în index”, cu ziua arătată propusă.
    let a = gio::SimpleAction::new("index-add", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            s.index_add_date.set(Some(s.shown.get()));
            s.index_add_open.set(true);
            s.go_index();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.index-add", &["<Control>i"]);
    let a = gio::SimpleAction::new("sidebar", None);
    let b = bara.clone();
    a.connect_activate(move |_, _| b.flip());
    window.add_action(&a);
    app.set_accels_for_action("win.sidebar", &["F9"]);
    let a = gio::SimpleAction::new("guide", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            ghid::show(&s);
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.guide", &["F1"]);
    let a = gio::SimpleAction::new("shortcuts", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            s.show_shortcuts();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.shortcuts", &["<Control>question"]);
    if app.lookup_action("quit").is_none() {
        let q = gio::SimpleAction::new("quit", None);
        let ga = app.clone();
        q.connect_activate(move |_, _| ga.quit());
        app.add_action(&q);
        app.set_accels_for_action("app.quit", &["<Control>q"]);
        app.set_accels_for_action("window.close", &["<Control>w"]);
    }

    for (bp_apply, narrow) in [(true, true), (false, false)] {
        let weak = Rc::downgrade(&state);
        let f = move |_: &adw::Breakpoint| {
            if let Some(s) = weak.upgrade() {
                s.narrow.set(narrow);
                s.layout();
            }
        };
        if bp_apply { one_page.connect_apply(f); } else { one_page.connect_unapply(f); }
    }
    window.add_breakpoint(one_page);

    // Migrarea
    let weak = Rc::downgrade(&state);
    later.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.end_migration(false);
        }
    });
    let weak = Rc::downgrade(&state);
    done_button.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.end_migration(true);
        }
    });
    let a = gio::SimpleAction::new("migrate", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            let source = match s.view.get() {
                View::Month(year, month) => PageRef::Month { year, month },
                View::Week(year, week) => PageRef::Week { year, week },
                View::Day | View::Future(..) | View::Index | View::Topic(..) | View::Tracking(..) => PageRef::Day(s.shown.get()),
                View::Diary(_) => return,
            };
            s.start_migration(source, false);
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.migrate", &["<Control>m"]);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(&state);
    keys.connect_key_pressed(move |_, key, _, mods| match weak.upgrade() {
        Some(s) => s.migration_key(key, mods),
        None => glib::Propagation::Proceed,
    });
    window.add_controller(keys);
    // Tastele pentru intrări, după ce câmpurile și-au luat tastele lor.
    let keys = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(&state);
    keys.connect_key_pressed(move |_, key, _, mods| match weak.upgrade() {
        Some(s) => s.entry_key(key, mods),
        None => glib::Propagation::Proceed,
    });
    window.add_controller(keys);

    // Scrierea rapidă
    for (q, is_left) in [(&state.left.quick, true), (&state.right.quick, false)] {
        let Some(q) = q else { continue };
        let weak = Rc::downgrade(&state);
        q.connect_activate(move |e| {
            if let Some(s) = weak.upgrade() {
                s.quick_add(e, is_left);
            }
        });
        // Agrafa: poze și fișiere.
        q.set_icon_tooltip_text(gtk::EntryIconPosition::Secondary, Some(tr(lang, "app-pictures-and-files-you-can")));
        let weak = Rc::downgrade(&state);
        q.connect_icon_release(move |_, pos| {
            if pos == gtk::EntryIconPosition::Secondary
                && let Some(s) = weak.upgrade()
            {
                s.pick_files(is_left);
            }
        });
    }
    // Poze și fișiere trase în pagină.
    for page in [&state.left, &state.right] {
        let drop = gtk::DropTarget::new(gtk::gdk::FileList::static_type(), gtk::gdk::DragAction::COPY);
        let weak = Rc::downgrade(&state);
        let is_left = std::ptr::eq(page, &state.left);
        drop.connect_drop(move |_, value, _, _| {
            let Some(s) = weak.upgrade() else { return false };
            let Ok(list) = value.get::<gtk::gdk::FileList>() else { return false };
            let page = if is_left { &s.left } else { &s.right };
            let Some(r) = page.current.get() else {
                s.toast(tr(s.lang, "app-pictures-go-on-a-day"));
                return false;
            };
            let files: Vec<std::path::PathBuf> = list.files().iter().filter_map(|f| f.path()).collect();
            glib::idle_add_local_once(move || s.attach_files(r, files));
            true
        });
        page.root.add_controller(drop);
    }

    // Navigarea: bara laterală, calendarul, săgețile
    let weak = Rc::downgrade(&state);
    nav.connect_row_activated(move |_, row| {
        let Some(s) = weak.upgrade() else { return };
        match row.index() {
            0 => s.go(s.today.get()),
            1 => s.go_diary(s.today.get()),
            3 => {
                let t = s.today.get();
                s.go_month(t.year(), t.month());
            }
            2 => {
                let w = s.today.get().iso_week();
                s.go_week(w.year(), w.week());
            }
            4 => {
                let (y, m) = s.future_start();
                s.go_future(y, m);
            }
            5 => {
                let t = s.today.get();
                s.tracking_focus.set(None);
                s.go_tracking(t.year(), t.month());
            }
            6 => s.go_index(),
            _ => {}
        }
    });
    let weak = Rc::downgrade(&state);
    calendar.connect_day_selected(move |c| {
        let Some(s) = weak.upgrade() else { return };
        if s.calendar_busy.get() {
            return;
        }
        let dt = c.date();
        if let Some(d) = NaiveDate::from_ymd_opt(dt.year(), dt.month() as u32, dt.day_of_month() as u32) {
            if matches!(s.view.get(), View::Diary(_)) { s.go_diary(d) } else { s.go(d) }
        }
    });
    for prop in ["month", "year"] {
        let weak = Rc::downgrade(&state);
        calendar.connect_notify_local(Some(prop), move |_, _| {
            if let Some(s) = weak.upgrade() {
                s.mark_calendar();
            }
        });
    }

    let actions = [
        ("prev", -1i64, ["<Alt>Left", "<Control>Page_Up"]),
        ("next", 1, ["<Alt>Right", "<Control>Page_Down"]),
    ];
    for (name, delta, accels) in actions {
        let a = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(&state);
        a.connect_activate(move |_, _| {
            if let Some(s) = weak.upgrade() {
                if matches!(s.view.get(), View::Tracking(..)) {
                    s.tracking_focus.set(None);
                    s.shift_tracking(delta as i32);
                } else if matches!(s.view.get(), View::Month(..)) {
                    s.shift_month(delta as i32);
                } else if matches!(s.view.get(), View::Future(..)) {
                    s.shift_future(delta as i32);
                } else if matches!(s.view.get(), View::Week(..)) {
                    s.shift_week(delta as i32);
                } else if let View::Diary(d) = s.view.get() {
                    s.go_diary(d + Duration::days(delta));
                } else {
                    s.go(s.shown.get() + Duration::days(delta));
                }
            }
        });
        window.add_action(&a);
        app.set_accels_for_action(&format!("win.{name}"), &accels);
    }
    let a = gio::SimpleAction::new("today", None);
    let weak = Rc::downgrade(&state);
    a.connect_activate(move |_, _| {
        if let Some(s) = weak.upgrade() {
            s.go_today();
        }
    });
    window.add_action(&a);
    app.set_accels_for_action("win.today", &["<Alt>Home"]);

    let about = gio::SimpleAction::new("about", None);
    let weak = Rc::downgrade(&state);
    about.connect_activate(move |_, _| {
        let Some(s) = weak.upgrade() else { return };
        // Ca la aplicațiile GNOME (de exemplu Fișiere): autorul, colaboratorii, partea legală și întrebările de ajutor,
        // fără o pagină „Detalii”.
        let l = s.lang;
        let d = adw::AboutDialog::builder()
            .application_name("Lanruj")
            .application_icon(APP_ID)
            .version(VERSION)
            .developer_name("ThinkRoot")
            .developers(["ThinkRoot"])
            .copyright("© 2026 ThinkRoot")
            // Licența scrisă de noi: cu un tip cunoscut (Gpl30), GNOME adaugă singur textul despre garanție.
            .license_type(gtk::License::Custom)
            .license(tr(l, "app-lanruj-is-free-software-released"))
            .support_url("mailto:contact@thinkopen.ro")
            .build();
        let fonts: Vec<&str> = fonturi::FONTS.iter().map(|f| f.name).collect();
        d.add_legal_section(
            tr(l, "app-fonts"),
            None,
            gtk::License::Custom,
            Some(&format!(
                "{} {}.\n\n{}",
                tr(l, "app-lanruj-comes-with-the-fonts"),
                fonts.join(", "),
                tr(l, "app-they-are-published-by-their"),
            )),
        );
        d.add_legal_section(
            tr(l, "app-the-bullet-journal-method"),
            None,
            gtk::License::Custom,
            Some(tr(l, "app-the-bullet-journal-method-was")),
        );
        d.present(Some(&s.window));
    });
    app.add_action(&about);

    // La miezul nopții, „azi” trece la ziua următoare.
    let weak = Rc::downgrade(&state);
    glib::timeout_add_seconds_local(30, move || {
        let Some(s) = weak.upgrade() else { return glib::ControlFlow::Break };
        let t = today();
        if t != s.today.get() {
            let was_today = s.shown.get() == s.today.get();
            s.today.set(t);
            if was_today {
                s.shown.set(t);
            }
            s.refresh();
        }
        s.auto_migration();
        glib::ControlFlow::Continue
    });

    // Fereastra ține starea în viață; toate celelalte legături sunt slabe.
    // Fără asta, starea dispărea la ieșirea din build_ui și niciun buton nu mai mergea.
    // Cu iconița din systray pornită, închiderea doar ascunde fereastra.
    let keep = state.clone();
    window.connect_close_request(move |w| {
        keep.flush_diary();
        // Starea barei (strânsă sau nu) se ține minte.
        keep.settings.borrow_mut().sidebar_compact = keep.bara.user_compact.get();
        let _ = keep.settings.borrow().save();
        if keep.tray.borrow().as_ref().is_some_and(|h| !h.is_closed()) {
            w.set_visible(false);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });

    // Pagina de pornire aleasă în setări (migrarea de dimineață, dacă vine, are întâietate).
    if std::env::var_os("LANRUJ_START").is_none() {
        let t = state.today.get();
        match state.settings.borrow().start {
            setari::Start::Day => {}
            setari::Start::Week => state.view.set(View::Week(t.iso_week().year(), t.iso_week().week())),
            setari::Start::Month => state.view.set(View::Month(t.year(), t.month())),
            setari::Start::Plans => {
                let (y, m) = state.future_start();
                state.view.set(View::Future(y, m));
            }
            setari::Start::Index => state.view.set(View::Index),
        }
    }
    state.wire_diary();
    state.refresh();
    state.wire_notes();
    state.refresh_notes();
    // Bara strânsă sau întinsă: biletele trec în buton și înapoi.
    let weak = Rc::downgrade(&state);
    notes_scroll.connect_visible_notify(move |_| {
        if let Some(s) = weak.upgrade() {
            s.refresh_notes();
        }
    });
    window.present();
    state.watch_screen_lock();
    state.old_lock_question();
    // Cu tastele Vim, fereastra pornește în modul normal (nu în câmpul de scris).
    if state.settings.borrow().vim {
        gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
    }
    let weak = Rc::downgrade(&state);
    glib::idle_add_local_once(move || {
        if let Some(s) = weak.upgrade() {
            s.auto_migration();
            s.backup(false);
            s.start_updates();
        }
    });
    #[cfg(debug_assertions)]
    probe::start(&state);
    #[cfg(debug_assertions)]
    if std::env::var_os("LANRUJ_SELFTEST").is_some() {
        // După ce build_ui s-a terminat, ca la un clic adevărat.
        let weak = Rc::downgrade(&state);
        glib::idle_add_local_once(move || match weak.upgrade() {
            Some(s) => probe::selftest(&s),
            None => {
                eprintln!("selftest: EȘUAT, starea aplicației s-a pierdut");
                std::process::exit(1);
            }
        });
    }
    if let Some(q) = &state.right.quick {
        q.grab_focus();
    }
}

fn main() -> glib::ExitCode {
    // Varianta de dezvoltare nu se intersectează niciodată cu cea finală: dacă nu e pachet, primește identitatea
    // „.Devel” și, dacă nu i s-a dat un dosar (LANRUJ_DIR), jurnalul separat din ~/.local/share/lanruj-dezvoltare,
    // unde stau și setările, blocarea și copiile ei. Se face înainte de orice altceva, cât programul are un singur fir.
    if !is_package() {
        // SAFETY: la începutul lui main nu rulează alte fire, deci schimbarea mediului e sigură.
        unsafe {
            std::env::set_var("LANRUJ_DEVEL", "1");
            if std::env::var_os("LANRUJ_DIR").is_none_or(|d| d.is_empty()) {
                let dir = glib::user_data_dir().join("lanruj-dezvoltare");
                let _ = std::fs::create_dir_all(&dir);
                std::env::set_var("LANRUJ_DIR", dir);
            }
        }
    }
    // Cu un jurnal de probă (LANRUJ_DIR), aplicația rulează separat de cea deschisă,
    // ca probele să nu ajungă în fereastra jurnalului adevărat.
    let flags = if std::env::var_os("LANRUJ_DIR").is_some_and(|d| !d.is_empty()) {
        gio::ApplicationFlags::NON_UNIQUE
    } else {
        gio::ApplicationFlags::empty()
    };
    integrare::appimage();
    // Varianta de dezvoltare (LANRUJ_DEVEL=1) are identitatea ei: merge alături de Lanruj instalat (Flatpak),
    // fără ca sistemul s-o confunde cu el și să-i deschidă fereastra.
    let app_id = if is_devel() { format!("{APP_ID}.Devel") } else { APP_ID.to_string() };
    let app = adw::Application::builder().application_id(app_id.as_str()).flags(flags).build();
    app.connect_startup(|_| {
        fonturi::register();
        load_css();
    });
    app.connect_activate(build_ui);
    app.run()
}
