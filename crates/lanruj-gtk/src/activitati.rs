// SPDX-License-Identifier: GPL-3.0-or-later
//! Monitorizare → Activități: grila lunii (capul de tabel și zilele stau pe loc, restul se derulează), filele de
//! activități, fereastra unei activități și totalurile. Filele și activitățile se mută din meniul lor sau cu mouse-ul.

use crate::monitorizare::{Tab, days_in, short_day};
use crate::page::Page;
use crate::{App, tr};
use adw::prelude::*;
use chrono::Datelike;
use gtk::{gdk, glib, pango};
use lanruj_core::Lang;
use lanruj_core::monitor::{Activity, Count, Measure, Scope, Tracking, Value};
use std::cell::Cell;
use std::rc::Rc;

/// Lățimea unei coloane din grilă.
const COL: i32 = 86;
const DAY_COL: i32 = 56;

/// Ce se trage cu mouse-ul: o filă sau o activitate.
const DRAG_TAB: &str = "lanruj-fila:";
const DRAG_ACTIVITY: &str = "lanruj-activitate:";

type Action = Box<dyn Fn(&Rc<App>)>;

/// Un rând din meniul unei file sau al unei activități; fără acțiune, rândul e stins.
type MenuRow = (&'static str, Option<Action>);

fn open_menu(app: &Rc<App>, parent: &gtk::Widget, rows: Vec<MenuRow>) {
    let pop = gtk::Popover::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    for (text, action) in rows {
        let b = gtk::Button::builder().css_classes(["flat"]).sensitive(action.is_some()).build();
        b.set_child(Some(&gtk::Label::builder().label(text).xalign(0.0).build()));
        let (weak, p) = (Rc::downgrade(app), pop.clone());
        let action = action.map(Rc::new);
        b.connect_clicked(move |_| {
            p.popdown();
            let (Some(app), Some(action)) = (weak.upgrade(), action.clone()) else { return };
            // După ce se închide meniul, pentru că acțiunea poate reface pagina.
            glib::idle_add_local_once(move || action(&app));
        });
        list.append(&b);
    }
    pop.set_child(Some(&list));
    pop.set_parent(parent);
    pop.connect_closed(|p| {
        let p = p.clone();
        glib::idle_add_local_once(move || p.unparent());
    });
    pop.popup();
}

/// Meniul se deschide cu clic dreapta, cu tasta Meniu sau cu Shift+F10.
fn connect_menu(w: &gtk::Button, open: impl Fn() + Clone + 'static) {
    let click = gtk::GestureClick::builder().button(3).build();
    let o = open.clone();
    click.connect_pressed(move |_, _, _, _| o());
    w.add_controller(click);
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, mods| {
        if key == gdk::Key::Menu || (key == gdk::Key::F10 && mods.contains(gdk::ModifierType::SHIFT_MASK)) {
            open();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    w.add_controller(keys);
}

fn draggable(w: &gtk::Button, what: String) {
    let src = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build();
    src.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&what.to_value())));
    let icon = w.clone();
    src.connect_drag_begin(move |s, _| s.set_icon(Some(&gtk::WidgetPaintable::new(Some(&icon))), 10, 10));
    w.add_controller(src);
}

/// `drop` primește ce s-a tras și spune dacă l-a primit.
fn droppable(w: &gtk::Button, app: &Rc<App>, drop: impl Fn(&Rc<App>, &str) -> bool + 'static) {
    let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
    let weak = Rc::downgrade(app);
    target.connect_drop(move |_, v, _, _| match (weak.upgrade(), v.get::<String>()) {
        (Some(app), Ok(s)) => drop(&app, &s),
        _ => false,
    });
    w.add_controller(target);
}

/// Semnele cu care lista se scrie în fișier nu pot sta într-un nume.
fn clean(s: &str) -> String {
    s.split(|c: char| ",;()".contains(c) || c.is_whitespace()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn text_of(e: &adw::EntryRow) -> Option<String> {
    Some(clean(&e.text())).filter(|t| !t.is_empty())
}

/// „85 de pahare”, „1 pahar”, „12 h 30 min”.
fn sum_text(lang: Lang, c: &Count) -> String {
    let a = &c.activity;
    match (&a.unit, &a.one) {
        (Some(_), None) if c.sum == 1 => "1".into(),
        (Some(u), one) => lang.count(c.sum, one.as_deref().unwrap_or(u), u),
        _ => a.amount_text(c.sum),
    }
}

/// „85 de pahare · 4,3 pe zi · 20 din 30 de zile, plus 3 zile cu x (cantitate necunoscută)”.
fn total_text(lang: Lang, c: &Count, passed: u32) -> String {
    let a = &c.activity;
    let of = match lang {
        Lang::Ro => format!("{} din {}", c.days, lang.count(passed, "zi", "zile")),
        Lang::En => format!("{} of {}", c.days, lang.count(passed, "day", "days")),
    };
    let mut out = of.clone();
    if a.counted() && c.days > 0 {
        let avg = if a.timed() {
            // La cele în minute, media fără secunde.
            let avg = c.sum / c.days;
            a.amount_text(if a.measure == Measure::Minutes && avg >= 60 { avg / 60 * 60 } else { avg })
        } else {
            let avg = format!("{:.1}", c.sum as f64 / c.days as f64);
            let avg = avg.trim_end_matches(".0").to_string();
            if lang == Lang::Ro { avg.replace('.', ",") } else { avg }
        };
        let total = if a.timed() { tr(lang, " în total", " in total") } else { "" };
        out = format!("{}{total} · {avg} {} · {of}", sum_text(lang, c), tr(lang, "pe zi", "a day"));
    }
    if c.marks > 0 {
        // Doar zile cu x: „6 zile cu x”, fără „0 din 30 de zile, plus”.
        if c.days == 0 {
            out.clear();
        } else {
            out.push_str(", plus ");
        }
        out.push_str(&lang.count(c.marks, tr(lang, "zi cu x", "day with x"), tr(lang, "zile cu x", "days with x")));
        if let Some(m) = &a.mark {
            out.push_str(&format!(" ({m})"));
        }
    }
    out
}

impl App {
    /// Schimbă lista de activități sau filele lor, în lunile din `scope`, și reface ecranul.
    fn change_activities(self: &Rc<Self>, scope: Scope, f: impl Fn(&mut Tracking)) {
        let crate::View::Tracking(y, m) = self.view.get() else { return };
        if let Err(e) = self.journal.update_activities(y, m, scope, self.lang, f) {
            self.error(&e);
        }
        self.refresh();
    }

    /// Fila de activități aleasă, dacă luna o are.
    fn shown_group(&self, t: &Tracking) -> Option<String> {
        self.tracking_group.borrow().clone().filter(|g| t.groups.contains(g))
    }

    fn show_tracking_tab(self: &Rc<Self>, tab: Tab, group: Option<String>) {
        self.tracking_tab.set(tab);
        self.tracking_focus.set(None);
        self.tracking_scroll.set(0.0);
        self.tracking_group.replace(group);
        self.refresh();
    }

    fn confirm(self: &Rc<Self>, title: &str, body: &str, f: impl Fn(&Rc<App>) + 'static) {
        let d = adw::AlertDialog::new(Some(title), Some(body));
        d.add_responses(&[("nu", tr(self.lang, "Renunță", "Cancel")), ("da", tr(self.lang, "Scoate", "Remove"))]);
        d.set_response_appearance("da", adw::ResponseAppearance::Destructive);
        d.set_close_response("nu");
        let weak = Rc::downgrade(self);
        d.connect_response(Some("da"), move |_, _| {
            if let Some(app) = weak.upgrade() {
                f(&app);
            }
        });
        d.present(Some(&self.window));
    }

    /// Numele unei file noi (`old` = None) sau numele nou al filei `old`.
    fn tab_name_dialog(self: &Rc<Self>, groups: &[String], old: Option<String>) {
        let lang = self.lang;
        let title = if old.is_some() { tr(lang, "Redenumește fila", "Rename tab") } else { tr(lang, "Filă nouă", "New tab") };
        let body = if old.is_some() {
            tr(lang, "Numele se schimbă în toate lunile.", "The name changes in every month.")
        } else {
            tr(lang, "O filă strânge la un loc mai multe activități, de exemplu Sănătate sau Sport.", "A tab keeps some of your activities together, for example Health or Sport.")
        };
        let d = adw::AlertDialog::new(Some(title), Some(body));
        let e = gtk::Entry::builder().text(old.clone().unwrap_or_default()).placeholder_text(tr(lang, "Numele filei", "Tab name")).activates_default(true).build();
        d.set_extra_child(Some(&e));
        d.add_responses(&[("nu", tr(lang, "Renunță", "Cancel")), ("da", tr(lang, "Salvează", "Save"))]);
        d.set_response_appearance("da", adw::ResponseAppearance::Suggested);
        d.set_default_response(Some("da"));
        d.set_close_response("nu");
        d.set_focus(Some(&e));
        let others: Vec<String> = groups.iter().filter(|g| Some(*g) != old.as_ref()).map(|g| g.to_lowercase()).collect();
        let check = move |d: &adw::AlertDialog, e: &gtk::Entry| {
            let n = clean(&e.text()).to_lowercase();
            d.set_response_enabled("da", !n.is_empty() && !others.contains(&n));
        };
        check(&d, &e);
        let dw = d.downgrade();
        e.connect_changed(move |e| {
            if let Some(d) = dw.upgrade() {
                check(&d, e);
            }
        });
        let weak = Rc::downgrade(self);
        d.connect_response(Some("da"), move |_, _| {
            let Some(app) = weak.upgrade() else { return };
            let name = clean(&e.text());
            app.tracking_tab.set(Tab::Activities);
            app.tracking_group.replace(Some(name.clone()));
            match &old {
                Some(old) => app.change_activities(Scope::All, |t| t.rename_group(old, &name)),
                None => app.change_activities(Scope::Onward, |t| t.add_group(&name)),
            }
        });
        d.present(Some(&self.window));
    }

    /// Fereastra unei activități: nouă (`old` = None) sau una din lună.
    pub fn activity_dialog(self: &Rc<Self>, t: &Tracking, old: Option<Activity>) {
        let lang = self.lang;
        let a = old.clone().unwrap_or_else(|| Activity { group: self.shown_group(t), ..Default::default() });
        let dialog = adw::Dialog::builder()
            .title(if old.is_some() { tr(lang, "Editează activitatea", "Edit activity") } else { tr(lang, "Activitate nouă", "New activity") })
            .follows_content_size(true)
            .build();
        let entry = |title: &str, text: Option<&String>| adw::EntryRow::builder().title(title).text(text.cloned().unwrap_or_default()).activates_default(true).build();
        let combo = |title: &str, names: &[&str], at: usize| adw::ComboRow::builder().title(title).model(&gtk::StringList::new(names)).selected(at as u32).build();

        let name = entry(tr(lang, "Numele", "Name"), Some(&a.name));
        const KINDS: [Measure; 4] = [Measure::Check, Measure::Number, Measure::Seconds, Measure::Minutes];
        let kind = combo(
            tr(lang, "Se notează cu", "Entered as"),
            &match lang {
                Lang::Ro => ["o bifă", "un număr", "timp, în secunde", "timp, în minute"],
                Lang::En => ["a tick", "a number", "time, in seconds", "time, in minutes"],
            },
            KINDS.iter().position(|k| *k == a.measure).unwrap_or(0),
        );
        let unit = entry(tr(lang, "Unitatea pentru mai multe: 5 pahare", "Unit for several: 5 glasses"), a.unit.as_ref());
        let one = entry(tr(lang, "Unitatea pentru una singură: 1 pahar", "Unit for just one: 1 glass"), a.one.as_ref());
        let mark = entry(tr(lang, "x în loc de cantitate înseamnă: prea mult", "x instead of an amount means: too much"), a.mark.as_ref());
        let main = adw::PreferencesGroup::new();
        for r in [name.upcast_ref::<gtk::Widget>(), kind.upcast_ref(), unit.upcast_ref(), one.upcast_ref(), mark.upcast_ref()] {
            main.add(r);
        }

        // Fila: fără, una din cele existente sau una nouă.
        let mut tabs = vec![tr(lang, "fără filă", "no tab")];
        tabs.extend(t.groups.iter().map(String::as_str));
        tabs.push(tr(lang, "filă nouă…", "new tab…"));
        let at = a.group.as_ref().and_then(|g| t.groups.iter().position(|x| x == g)).map_or(0, |i| i + 1);
        let tab = combo(tr(lang, "Fila", "Tab"), &tabs, at);
        let new_tab = entry(tr(lang, "Numele filei noi", "Name of the new tab"), None);
        let last = tabs.len() as u32 - 1;
        tab.bind_property("selected", &new_tab, "visible").transform_to(move |_, n: u32| Some(n == last)).sync_create().build();
        let place = adw::PreferencesGroup::new();
        place.add(&tab);
        place.add(&new_tab);
        let scope = combo(
            tr(lang, "Se aplică", "Applies"),
            &match lang {
                Lang::Ro => ["din luna aceasta", "doar în luna aceasta", "în toate lunile"],
                Lang::En => ["from this month on", "to this month only", "to all months"],
            },
            0,
        );
        if old.is_some() {
            place.add(&scope);
        }
        let warn = gtk::Label::builder().wrap(true).xalign(0.0).css_classes(["warning"]).build();

        let amounts = t.activity_counts().into_iter().find(|c| Some(&c.activity.name) == old.as_ref().map(|o| &o.name)).map_or(0, |c| c.days);
        let update = {
            let (kind, unit, one, mark, warn, was) = (kind.clone(), unit.clone(), one.clone(), mark.clone(), warn.clone(), old.as_ref().map(|o| o.measure));
            move || {
                let k = KINDS[kind.selected() as usize % 4];
                for r in [&unit, &one] {
                    r.set_visible(k == Measure::Number);
                }
                mark.set_visible(k != Measure::Check);
                let lost = k == Measure::Check && was.is_some_and(|w| w != Measure::Check) && amounts > 0;
                warn.set_visible(lost);
                warn.set_label(&match lang {
                    Lang::Ro => format!("Cantitățile deja notate se pierd (luna aceasta, în {}): în zilele acelea rămâne doar bifa.", lang.count(amounts, "zi", "zile")),
                    Lang::En => format!("The amounts already entered are lost ({} this month): those days keep only a tick.", lang.count(amounts, "day", "days")),
                });
            }
        };
        update();
        kind.connect_selected_notify(move |_| update());
        name.connect_changed(|n| n.remove_css_class("error"));

        let body = gtk::Box::new(gtk::Orientation::Vertical, 18);
        body.set_width_request(440);
        for m in [gtk::Box::set_margin_top, gtk::Box::set_margin_bottom, gtk::Box::set_margin_start, gtk::Box::set_margin_end] {
            m(&body, 18);
        }
        body.append(&main);
        body.append(&warn);
        body.append(&place);
        let cancel = gtk::Button::with_label(tr(lang, "Renunță", "Cancel"));
        let save = gtk::Button::builder().label(if old.is_some() { tr(lang, "Salvează", "Save") } else { tr(lang, "Adaugă", "Add") }).css_classes(["suggested-action"]).build();
        let bar = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
        bar.pack_start(&cancel);
        bar.pack_end(&save);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&bar);
        view.set_content(Some(&gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).child(&body).build()));
        dialog.set_child(Some(&view));
        dialog.set_default_widget(Some(&save));
        dialog.set_focus(Some(&name));
        let d = dialog.clone();
        cancel.connect_clicked(move |_| {
            d.close();
        });

        let (weak, d, t) = (Rc::downgrade(self), dialog.clone(), t.clone());
        save.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else { return };
            let new_name = clean(&name.text());
            let same = old.as_ref().is_some_and(|o| o.name.to_lowercase() == new_name.to_lowercase());
            if new_name.is_empty() || (!same && t.has_activity(&new_name)) {
                name.add_css_class("error");
                name.grab_focus();
                return;
            }
            let measure = KINDS[kind.selected() as usize % 4];
            let number = measure == Measure::Number;
            // Scrisă doar în al doilea câmp, unitatea e bună pentru amândouă.
            let unit = text_of(&unit).or_else(|| text_of(&one)).filter(|_| number);
            let a = Activity {
                name: new_name,
                measure,
                one: text_of(&one).filter(|o| unit.as_ref().is_some_and(|u| u != o)),
                unit,
                // Aici virgulele au voie.
                mark: Some(mark.text().replace([';', '(', ')'], " ").trim().to_string()).filter(|m| !m.is_empty() && measure != Measure::Check),
                group: match tab.selected() {
                    0 => None,
                    n if n == last => text_of(&new_tab),
                    n => t.groups.get(n as usize - 1).cloned(),
                },
            };
            d.close();
            match &old {
                Some(old) => app.change_activities([Scope::Onward, Scope::Month, Scope::All][scope.selected() as usize % 3], |t| t.edit_activity(&old.name, &a)),
                None => app.change_activities(Scope::Unstarted, |t| t.add_activity(a.clone())),
            }
        });
        dialog.present(Some(&self.window));
    }

    fn activity_menu(self: &Rc<Self>, parent: &gtk::Widget, t: &Tracking, a: &Activity) {
        let lang = self.lang;
        // Vecinele din aceeași filă.
        let same: Vec<&str> = t.activities.iter().filter(|x| x.group == a.group).map(|x| x.name.as_str()).collect();
        let at = same.iter().position(|n| *n == a.name).unwrap_or(0);
        let to = |i: Option<usize>| -> Option<Action> {
            let (name, target) = (a.name.clone(), same.get(i?)?.to_string());
            Some(Box::new(move |app: &Rc<App>| app.change_activities(Scope::Onward, |t| t.place_activity(&name, &target))))
        };
        let (t2, a2, name) = (t.clone(), a.clone(), a.name.clone());
        let days = t.done.values().filter(|d| d.contains_key(&a.name)).count() as u32;
        let rows: Vec<MenuRow> = vec![
            (tr(lang, "Editează…", "Edit…"), Some(Box::new(move |app: &Rc<App>| app.activity_dialog(&t2, Some(a2.clone()))))),
            (tr(lang, "Mută la stânga", "Move left"), to(at.checked_sub(1))),
            (tr(lang, "Mută la dreapta", "Move right"), to(Some(at + 1))),
            (
                tr(lang, "Scoate…", "Remove…"),
                Some(Box::new(move |app: &Rc<App>| {
                    let (title, body) = match lang {
                        Lang::Ro => (format!("Scoți „{name}”?"), if days == 0 { "În luna aceasta nu ai notat nimic la ea.".to_string() } else { format!("Se șterge și ce ai notat la ea în luna aceasta ({}).", lang.count(days, "zi", "zile")) }),
                        Lang::En => (format!("Remove \"{name}\"?"), if days == 0 { "Nothing was entered for it this month.".to_string() } else { format!("What you entered for it this month is deleted too ({}).", lang.count(days, "day", "days")) }),
                    };
                    let name = name.clone();
                    app.confirm(&title, &body, move |app| app.change_activities(Scope::Unstarted, |t| t.remove_activity(&name)));
                })),
            ),
        ];
        open_menu(self, parent, rows);
    }

    fn tab_menu(self: &Rc<Self>, parent: &gtk::Widget, groups: &[String], g: &str) {
        let lang = self.lang;
        let at = groups.iter().position(|x| x == g).unwrap_or(0);
        let to = |i: Option<usize>| -> Option<Action> {
            let (name, target) = (g.to_string(), groups.get(i?)?.clone());
            Some(Box::new(move |app: &Rc<App>| app.change_activities(Scope::Onward, |t| t.place_group(&name, &target))))
        };
        let (all, name, name2) = (groups.to_vec(), g.to_string(), g.to_string());
        let rows: Vec<MenuRow> = vec![
            (tr(lang, "Redenumește…", "Rename…"), Some(Box::new(move |app: &Rc<App>| app.tab_name_dialog(&all, Some(name.clone()))))),
            (tr(lang, "Mută la stânga", "Move left"), to(at.checked_sub(1))),
            (tr(lang, "Mută la dreapta", "Move right"), to(Some(at + 1))),
            (
                tr(lang, "Scoate…", "Remove…"),
                Some(Box::new(move |app: &Rc<App>| {
                    let title = match lang {
                        Lang::Ro => format!("Scoți fila „{name2}”?"),
                        Lang::En => format!("Remove the \"{name2}\" tab?"),
                    };
                    let name = name2.clone();
                    app.confirm(
                        &title,
                        tr(lang, "Activitățile ei nu se șterg: rămân în „Toate”.", "Its activities are not deleted: they stay in \"All\"."),
                        move |app| app.change_activities(Scope::Onward, |t| t.remove_group(&name)),
                    );
                })),
            ),
        ];
        open_menu(self, parent, rows);
    }
}

impl Page {
    /// Filele monitorizării: cele fixe (activitățile, somnul, serviciul), apoi cele făcute de tine și „+”.
    pub fn tracking_tabs(&self, app: &Rc<App>, t: &Tracking, tab: Tab) -> gtk::Widget {
        let lang = app.lang;
        let tabs = adw::WrapBox::builder().child_spacing(6).line_spacing(6).css_classes(["file-monitorizare"]).build();
        let shown = app.shown_group(t);
        let all = if t.groups.is_empty() { tr(lang, "Activități", "Activities") } else { tr(lang, "Toate", "All") };
        let fixed = [(Tab::Activities, all), (Tab::Sleep, tr(lang, "Somn", "Sleep")), (Tab::Work, tr(lang, "Serviciu", "Work"))];
        let items = fixed.into_iter().map(|(k, n)| (k, n, None)).chain(t.groups.iter().map(|g| (Tab::Activities, g.as_str(), Some(g.clone()))));
        for (which, name, group) in items {
            let b = gtk::Button::builder().label(name).css_classes(["fila"]).build();
            if which == tab && (tab != Tab::Activities || group == shown) {
                b.add_css_class("aleasa");
            }
            let (weak, g) = (Rc::downgrade(app), group.clone());
            b.connect_clicked(move |_| {
                if let Some(app) = weak.upgrade() {
                    app.show_tracking_tab(which, g.clone());
                }
            });
            if let Some(g) = &group {
                let (weak, w, groups, g2) = (Rc::downgrade(app), b.downgrade(), t.groups.clone(), g.clone());
                connect_menu(&b, move || {
                    if let (Some(app), Some(w)) = (weak.upgrade(), w.upgrade()) {
                        app.tab_menu(w.upcast_ref(), &groups, &g2);
                    }
                });
                draggable(&b, format!("{DRAG_TAB}{g}"));
                b.set_tooltip_text(Some(tr(lang, "Clic dreapta: redenumește, mută sau scoate fila", "Right-click: rename, move or remove the tab")));
            }
            if which == Tab::Activities {
                // O activitate trasă pe o filă trece în ea; o filă trasă pe alta îi ia locul.
                droppable(&b, app, move |app, what| {
                    let (group, app) = (group.clone(), app.clone());
                    if let Some(name) = what.strip_prefix(DRAG_ACTIVITY).map(str::to_string) {
                        glib::idle_add_local_once(move || app.change_activities(Scope::Onward, |t| t.set_group(&name, group.as_deref())));
                        return true;
                    }
                    let (Some(name), Some(g)) = (what.strip_prefix(DRAG_TAB).map(str::to_string), group) else { return false };
                    glib::idle_add_local_once(move || app.change_activities(Scope::Onward, |t| t.place_group(&name, &g)));
                    true
                });
            }
            tabs.append(&b);
        }
        let add = gtk::Button::builder().label("+").css_classes(["fila", "fila-noua"]).tooltip_text(tr(lang, "Filă nouă de activități", "New activity tab")).build();
        let (weak, groups) = (Rc::downgrade(app), t.groups.clone());
        add.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.tab_name_dialog(&groups, None);
            }
        });
        tabs.append(&add);
        tabs.upcast()
    }

    pub fn activities_grid(&self, app: &Rc<App>, y: i32, m: u32, t: &Tracking) {
        let lang = app.lang;
        let new = gtk::Button::builder().css_classes(["flat", "activitate-noua"]).halign(gtk::Align::Start).build();
        new.set_child(Some(&adw::ButtonContent::builder().icon_name("list-add-symbolic").label(tr(lang, "Activitate nouă", "New activity")).build()));
        let (weak, t2) = (Rc::downgrade(app), t.clone());
        new.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.activity_dialog(&t2, None);
            }
        });
        self.pin_top(&new);
        let hint = |text: &str| self.list.append(&gtk::Label::builder().label(text).wrap(true).xalign(0.0).css_classes(["indiciu"]).build());
        let shown = app.shown_group(t);
        let acts: Vec<&Activity> = t.activities.iter().filter(|a| shown.is_none() || a.group == shown).collect();
        if acts.is_empty() {
            hint(if shown.is_some() {
                tr(lang, "Fila e goală. Adaugă o activitate nouă sau trage aici una din „Toate”.", "This tab is empty. Add a new activity, or drag one here from \"All\".")
            } else {
                tr(
                    lang,
                    "Aici urmărești ce faci în fiecare zi: cu o bifă (cafea, făcut patul), cu un număr (flotări, pahare de apă) sau cu timp (plank, citit).",
                    "Follow here what you do every day: with a tick (coffee, making the bed), a number (push-ups, glasses of water) or a time (plank, reading).",
                )
            });
            return;
        }

        // Capul de tabel stă deasupra paginii, iar zilele în stânga: se derulează doar ce e între ele.
        let head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        for a in &acts {
            let l = gtk::Label::builder()
                .label(two_lines(&a.name))
                .justify(gtk::Justification::Center)
                .max_width_chars(9)
                .ellipsize(pango::EllipsizeMode::End)
                .build();
            let b = gtk::Button::builder().child(&l).css_classes(["flat", "activitate-nume"]).width_request(COL).valign(gtk::Align::End).build();
            let mut tip = a.name.clone();
            if let Some(u) = &a.unit {
                tip.push_str(&format!(" ({u})"));
            }
            tip.push_str(tr(lang, "\nClic: editează, mută sau scoate", "\nClick: edit, move or remove"));
            b.set_tooltip_text(Some(&tip));
            let open = {
                let (weak, w, t, a) = (Rc::downgrade(app), b.downgrade(), t.clone(), (*a).clone());
                move || {
                    if let (Some(app), Some(w)) = (weak.upgrade(), w.upgrade()) {
                        app.activity_menu(w.upcast_ref(), &t, &a);
                    }
                }
            };
            connect_menu(&b, open.clone());
            b.connect_clicked(move |_| open());
            draggable(&b, format!("{DRAG_ACTIVITY}{}", a.name));
            let target = a.name.clone();
            droppable(&b, app, move |app, what| {
                let Some(name) = what.strip_prefix(DRAG_ACTIVITY).map(str::to_string) else { return false };
                let (app, target) = (app.clone(), target.clone());
                glib::idle_add_local_once(move || app.change_activities(Scope::Onward, |t| t.place_activity(&name, &target)));
                true
            });
            head.append(&b);
        }
        let sideways = |child: &gtk::Widget| gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).vscrollbar_policy(gtk::PolicyType::Never).hexpand(true).child(child).build();
        let head_scroll = sideways(head.upcast_ref());
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let corner = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        top.append(&corner);
        top.append(&head_scroll);
        self.pin_top(&top);

        let days = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let width = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        width.add_widget(&corner);
        width.add_widget(&days);
        let grid = gtk::Grid::builder().row_spacing(2).column_spacing(6).halign(gtk::Align::Start).build();
        let today = app.today.get();
        for (r, d) in days_in(y, m).into_iter().enumerate() {
            let l = gtk::Label::builder().label(short_day(lang, d)).xalign(0.0).width_request(DAY_COL).css_classes(["zi-activitate"]).build();
            if d.weekday().num_days_from_monday() >= 5 {
                l.add_css_class("weekend");
            }
            if d == today {
                l.add_css_class("azi");
            }
            days.append(&l);
            let height = gtk::SizeGroup::new(gtk::SizeGroupMode::Vertical);
            height.add_widget(&l);
            for (c, a) in acts.iter().enumerate() {
                let v = t.done.get(&d.day()).and_then(|s| s.get(&a.name)).copied().unwrap_or(Value::Amount(0));
                let w = day_cell(app, y, m, d.day(), a, v);
                w.set_sensitive(d <= today);
                w.set_width_request(COL);
                height.add_widget(&w);
                grid.attach(&w, c as i32, r as i32, 1, 1);
            }
        }
        let grid_scroll = sideways(grid.upcast_ref());
        let body = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        body.add_css_class("grila-activitati");
        body.append(&days);
        body.append(&grid_scroll);
        self.list.append(&body);
        self.link_scrolls(app, &grid_scroll.hadjustment(), &head_scroll.hadjustment());

        // Legenda semnului x.
        if acts.iter().any(|a| a.counted()) {
            hint(tr(lang, "În loc de cantitate poți scrie x.", "You can type x instead of an amount."));
        }
        for a in &acts {
            if let Some(mark) = a.mark.as_ref().filter(|_| a.counted()) {
                hint(&format!("{}: x = {mark}", a.name));
            }
        }
    }

    /// Grila și capul ei se derulează împreună; bara de derulare stă jos, mereu la vedere.
    fn link_scrolls(&self, app: &Rc<App>, grid: &gtk::Adjustment, head: &gtk::Adjustment) {
        let bar = gtk::Scrollbar::new(gtk::Orientation::Horizontal, Some(grid));
        bar.set_hexpand(true);
        self.pin_bottom(&bar);
        // Locul derulării se păstrează când pagina se reface.
        let wanted = Cell::new(app.tracking_scroll.get());
        let (h, weak, b) = (head.clone(), Rc::downgrade(app), bar.downgrade());
        let sync = move |g: &gtk::Adjustment| {
            let room = g.upper() - g.page_size();
            if let Some(b) = b.upgrade() {
                b.set_visible(room > 1.0);
            }
            if wanted.get() > 0.0 && room > 1.0 {
                g.set_value(wanted.take().min(room));
            }
        };
        sync(grid);
        grid.connect_changed(sync);
        grid.connect_value_changed(move |g| {
            h.set_value(g.value());
            if let Some(app) = weak.upgrade() {
                app.tracking_scroll.set(g.value());
            }
        });
        let g = grid.clone();
        head.connect_value_changed(move |h| g.set_value(h.value()));
    }

    /// Dreapta, la Activități: totalurile lunii, pentru fila aleasă.
    pub fn fill_activity_counts(&self, app: &Rc<App>, y: i32, m: u32, t: &Tracking) {
        let lang = app.lang;
        self.header(tr(lang, "Luna aceasta", "This month"), tr(lang, "De câte ori", "How often"));
        if let Some(q) = &self.quick {
            q.set_visible(false);
        }
        if t.activities.is_empty() {
            self.list.append(&crate::gol::invite(
                crate::gol::Art::Plant,
                tr(lang, "Obiceiurile cresc aici", "Habits grow here"),
                tr(lang, "Adaugă o activitate și urmărește-o zi de zi.", "Add an activity and follow it day by day."),
            ));
            return;
        }
        let today = app.today.get();
        // Zilele trecute ale lunii (toată luna, dacă e o lună trecută).
        let passed = days_in(y, m).into_iter().filter(|d| *d <= today).count() as u32;
        let shown = app.shown_group(t);
        for c in t.activity_counts().into_iter().filter(|c| shown.is_none() || c.activity.group == shown) {
            let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
            row.add_css_class("total-rand");
            let top = gtk::Box::new(if c.activity.counted() { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal }, if c.activity.counted() { 0 } else { 8 });
            top.append(&gtk::Label::builder().label(&c.activity.name).xalign(0.0).hexpand(true).wrap(true).wrap_mode(pango::WrapMode::WordChar).build());
            top.append(&gtk::Label::builder().label(total_text(lang, &c, passed)).xalign(0.0).wrap(true).css_classes(["total-ore"]).build());
            row.append(&top);
            row.append(&gtk::LevelBar::builder().min_value(0.0).max_value(passed.max(1) as f64).value((c.days + c.marks) as f64).css_classes(["bara-activitate"]).build());
            self.list.append(&row);
        }
    }
}

/// O căsuță din grilă: bifa sau câmpul cu cantitatea. Salvează fără să refacă pagina; se refac doar totalurile.
fn day_cell(app: &Rc<App>, y: i32, m: u32, day: u32, a: &Activity, v: Value) -> gtk::Widget {
    let lang = app.lang;
    let store = {
        let (weak, name) = (Rc::downgrade(app), a.name.clone());
        move |v: Value| {
            let Some(app) = weak.upgrade() else { return };
            let n = name.clone();
            let res = app.journal.update_tracking(y, m, app.lang, move |t| {
                let s = t.done.entry(day).or_default();
                if v == Value::Amount(0) { s.remove(&n); } else { s.insert(n, v); }
                if s.is_empty() {
                    t.done.remove(&day);
                }
            });
            match res {
                Ok(t) => app.right.fill_activity_counts(&app, y, m, &t),
                Err(e) => app.error(&e),
            }
        }
    };
    if !a.counted() {
        let cb = gtk::CheckButton::builder().active(v != Value::Amount(0)).halign(gtk::Align::Center).build();
        cb.connect_toggled(move |b| store(Value::Amount(u32::from(b.is_active()))));
        // Bifa stă în mijlocul coloanei.
        let holder = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        cb.set_hexpand(true);
        holder.append(&cb);
        return holder.upcast();
    }
    let e = gtk::Entry::builder().width_chars(3).max_width_chars(5).xalign(0.5).css_classes(["numar-activitate"]).build();
    let x = match &a.mark {
        Some(m) => format!("x = {m}"),
        None => tr(lang, "x = fără cantitate", "x = no amount").to_string(),
    };
    let how = match a.measure {
        Measure::Seconds => tr(lang, "44 = 44 de secunde, 1:30 = un minut și jumătate", "44 = 44 seconds, 1:30 = a minute and a half"),
        Measure::Minutes => tr(lang, "44 = 44 de minute, 1:30 = o oră și jumătate", "44 = 44 minutes, 1:30 = an hour and a half"),
        _ => a.unit.as_deref().unwrap_or(&a.name),
    };
    e.set_tooltip_text(Some(&format!("{how}\n{x}")));
    let show = {
        let a = a.clone();
        move |e: &gtk::Entry, v: Value| {
            let text = if v == Value::Amount(0) { String::new() } else { a.value_text(v) };
            if e.text() != text {
                e.set_text(&text);
            }
            if v == Value::X { e.add_css_class("marcaj") } else { e.remove_css_class("marcaj") }
        }
    };
    show(&e, v);
    let last = Cell::new(v);
    let a = a.clone();
    let save = Rc::new(move |e: &gtk::Entry| {
        let text = e.text();
        let v = if text.trim().is_empty() { Some(Value::Amount(0)) } else { a.parse_value(&text) };
        let Some(v) = v else {
            e.add_css_class("error");
            return;
        };
        e.remove_css_class("error");
        show(e, v);
        if v != last.replace(v) {
            store(v);
        }
    });
    let s1 = save.clone();
    e.connect_activate(move |e| s1(e));
    let fo = gtk::EventControllerFocus::new();
    let ew = e.downgrade();
    fo.connect_leave(move |_| {
        if let Some(e) = ew.upgrade() {
            save(&e);
        }
    });
    e.add_controller(fo);
    e.upcast()
}

/// Numele lung, rupt la spațiul cel mai apropiat de mijloc. Rândurile se hotărăsc aici, nu de GTK: într-un antet care se
/// derulează, el cere înălțimea unui singur rând, iar numele ar ieși din antet.
fn two_lines(name: &str) -> String {
    let len = name.chars().count();
    if len <= 9 {
        return name.to_string();
    }
    let space = name.char_indices().enumerate().filter(|(_, (_, c))| *c == ' ').min_by_key(|(n, _)| (2 * n + 1).abs_diff(len));
    match space {
        Some((_, (at, _))) => format!("{}\n{}", &name[..at], &name[at + 1..]),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_take_two_lines() {
        assert_eq!(two_lines("Cafea"), "Cafea");
        assert_eq!(two_lines("Culcare ora 23"), "Culcare\nora 23");
        assert_eq!(two_lines("Făcut patul"), "Făcut\npatul");
        assert_eq!(two_lines("Stomatologie"), "Stomatologie");
    }

    #[test]
    fn totaluri() {
        let t = Tracking::parse(
            "## Activități\n\nListă: cafea, Dinți (spălare / spălări), apă (pahare; x = necunoscut), flotări (număr), plank (timp), citit (timp, minute)\n\n- 1 cafea, Dinți 1, apă 20, flotări 50, plank 1:30, citit 12h30\n- 2 apă x, apă x\n- 3 apă 1, citit x\n",
        );
        let c = t.activity_counts();
        let ro = |i: usize| total_text(Lang::Ro, &c[i], 30);
        assert_eq!(ro(0), "1 din 30 de zile");
        assert_eq!(ro(1), "1 spălare · 1 pe zi · 1 din 30 de zile");
        assert_eq!(ro(2), "21 de pahare · 10,5 pe zi · 2 din 30 de zile, plus 1 zi cu x (necunoscut)");
        assert_eq!(ro(3), "50 · 50 pe zi · 1 din 30 de zile");
        assert_eq!(ro(4), "1:30 în total · 1:30 pe zi · 1 din 30 de zile");
        assert_eq!(ro(5), "12 h 30 min în total · 12 h 30 min pe zi · 1 din 30 de zile, plus 1 zi cu x");
        assert_eq!(total_text(Lang::En, &c[2], 30), "21 pahare · 10.5 a day · 2 of 30 days, plus 1 day with x (necunoscut)");
        assert_eq!(clean(" apă, (rece);  bună "), "apă rece bună");
    }
}
