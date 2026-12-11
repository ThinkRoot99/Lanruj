// SPDX-License-Identifier: GPL-3.0-or-later
//! Fereastra Setări (Aspect, Jurnal, Siguranță, General) și fereastra cu scurtăturile de taste.

use super::*;

impl App {
    /// Scurtăturile de taste (Ctrl+?).
    pub(crate) fn show_shortcuts(&self) {
        let l = self.lang;
        let dialog = adw::ShortcutsDialog::new();
        let sections: [(&str, Vec<(&str, &str)>); 5] = [
            (
                tr(l, "app-general"),
                vec![
                    (tr(l, "app-search-everywhere-pages-journal-notes"), "<Control>f"),
                    (tr(l, "app-new-note-an-idea-jotted"), "<Control>n"),
                    (tr(l, "app-add-the-shown-day-to"), "<Control>i"),
                    (tr(l, "app-shrink-the-sidebar-to-icons"), "F9"),
                    (tr(l, "app-maximize-the-window-or-bring"), "F11"),
                    (tr(l, "app-full-screen-only-the-pages"), "<Shift>F11"),
                    (tr(l, "app-open-the-preferences"), "<Control>comma"),
                    (tr(l, "app-show-this-window-with-all"), "<Control>question"),
                    (tr(l, "app-open-the-guide"), "F1"),
                    (tr(l, "app-close-the-window-with-the"), "<Control>w"),
                    (tr(l, "app-quit-lanruj-completely"), "<Control>q"),
                ],
            ),
            (
                tr(l, "app-navigation"),
                vec![
                    (tr(l, "app-previous-page-the-day-week"), "<Alt>Left <Control>Page_Up"),
                    (tr(l, "app-next-page-the-day-week"), "<Alt>Right <Control>Page_Down"),
                    (tr(l, "app-back-to-today-in-the"), "<Alt>Home"),
                    (tr(l, "app-go-to-a-date-picked"), "<Control>g"),
                    (tr(l, "app-print-the-open-page-in"), "<Control>p"),
                    (tr(l, "app-save-the-open-page-as"), "<Control><Shift>e"),
                ],
            ),
            (
                tr(l, "app-pages-day-week-month-future"),
                vec![
                    (tr(l, "app-on-the-writing-line-add"), "Return"),
                    (tr(l, "app-select-the-line-above-or"), "Up Down"),
                    (tr(l, "app-edit-the-selected-line"), "Return"),
                    (tr(l, "app-tick-or-untick-the-selected"), "<Control>Return"),
                    (tr(l, "app-delete-the-selected-line"), "Delete"),
                    (tr(l, "app-put-the-selected-line-under"), "Tab <Shift>Tab"),
                    (tr(l, "app-back-to-the-writing-line"), "Escape"),
                    (tr(l, "app-while-editing-a-line-web"), "<Control>k"),
                    (tr(l, "app-while-editing-a-line-save"), "Return"),
                    (tr(l, "app-while-editing-a-line-discard"), "Escape"),
                ],
            ),
            (
                tr(l, "cautare-journal"),
                vec![
                    (tr(l, "app-bold-on-the-selected-text"), "<Control>b"),
                    (tr(l, "app-italic-the-same-way"), "<Control>i"),
                    (tr(l, "app-underline-the-same-way"), "<Control>u"),
                    (tr(l, "app-strikethrough-the-same-way"), "<Control>d <Control><Shift>x"),
                    (tr(l, "app-font-of-the-selected-text"), "<Control><Shift>f"),
                    (tr(l, "app-selected-text-or-the-line"), "<Control>bracketright <Control>bracketleft"),
                    (tr(l, "app-the-whole-journal-larger-smaller"), "<Control>plus <Control>minus <Control>0"),
                    (tr(l, "app-clear-the-formatting-and-colors"), "<Control>space"),
                    (tr(l, "app-yellow-marker-on-the-selected"), "<Control><Shift>h"),
                    (tr(l, "app-pick-a-text-or-marker"), "<Control><Shift>g"),
                    (tr(l, "app-turn-the-line-into-a"), "<Control><Shift>t"),
                    (tr(l, "app-turn-the-line-into-a-2"), "<Control><Shift>s"),
                    (tr(l, "app-turn-the-line-into-a-3"), "<Control><Shift>q"),
                    (tr(l, "app-bulleted-list-on-the-current"), "<Control><Shift>8"),
                    (tr(l, "app-numbered-list-on-the-current"), "<Control><Shift>7"),
                    (tr(l, "app-checklist-on-the-current-or"), "<Control><Shift>9"),
                    (tr(l, "app-in-a-list-the-line"), "Tab <Shift>Tab"),
                    (tr(l, "app-in-a-list-a-new"), "Return"),
                    (tr(l, "app-right-after-the-list-sign"), "BackSpace"),
                    (tr(l, "app-tick-or-untick-the-lines"), "<Control>Return"),
                    (tr(l, "app-web-link-on-the-selected"), "<Control>k"),
                    (tr(l, "app-link-the-selected-text-to"), "<Control>l"),
                    (tr(l, "app-the-time-now-on-a"), "<Control><Shift>o"),
                    (tr(l, "app-undo-the-last-change-redo"), "<Control>z <Control><Shift>z"),
                ],
            ),
            (
                tr(l, "app-migration"),
                vec![
                    (tr(l, "app-start-migrating-the-unfinished-tasks"), "<Control>m"),
                    (tr(l, "app-move-the-task-to-the"), "m Return"),
                    (tr(l, "app-schedule-the-task-for-a"), "p"),
                    (tr(l, "app-drop-the-task"), "r"),
                    (tr(l, "app-leave-it-where-it-is"), "l"),
                    (tr(l, "app-go-to-the-task-above"), "Up Down"),
                    (tr(l, "app-later-stop-the-migration-resume"), "Escape"),
                ],
            ),
        ];
        for (title, items) in sections {
            let sec = adw::ShortcutsSection::new(Some(title));
            for (what, accel) in items {
                sec.add(adw::ShortcutsItem::new(what, accel));
            }
            dialog.add(sec);
        }
        // Schema Vim, când e pornită în setări.
        let title = if self.settings.borrow().vim { tr(l, "app-vim-on") } else { tr(l, "app-vim-turn-it-on-in") };
        let sec = adw::ShortcutsSection::new(Some(title));
        for (what, accel) in [
            (tr(l, "app-the-line-below-above"), "j k"),
            (tr(l, "app-the-first-last-line-of"), "g&g <Shift>g"),
            (tr(l, "app-the-previous-next-page"), "h l"),
            (tr(l, "app-back-to-today"), "t"),
            (tr(l, "app-tick-or-untick-the-selected"), "x"),
            (tr(l, "app-edit-the-selected-line"), "i"),
            (tr(l, "app-write-a-new-line-on"), "o"),
            (tr(l, "app-delete-the-selected-line"), "d&d"),
            (tr(l, "app-put-the-line-under-the"), "greater&greater less&less"),
            (tr(l, "app-search-everywhere"), "slash"),
            (tr(l, "app-leave-the-writing-line-the"), "Escape"),
        ] {
            sec.add(adw::ShortcutsItem::new(what, accel));
        }
        dialog.add(sec);
        // Prefixele scrierii rapide nu sunt scurtături, dar e bine să fie la îndemână.
        let sec = adw::ShortcutsSection::new(Some(tr(l, "app-signs-at-the-start-of")));
        for (what, accel) in [
            (tr(l, "app-task-text"), "period"),
            (tr(l, "app-event-o-10-00-text"), "o"),
            (tr(l, "app-note-text"), "minus"),
            (tr(l, "app-important-text"), "asterisk"),
            (tr(l, "app-idea-text"), "exclam"),
        ] {
            sec.add(adw::ShortcutsItem::new(what, accel));
        }
        dialog.add(sec);
        dialog.present(Some(&self.window));
    }

    /// Setările, pe patru file.
    pub(crate) fn show_preferences(self: &Rc<Self>) {
        let lang = self.lang;
        let s = self.settings.borrow().clone();
        let dialog = adw::PreferencesDialog::new();
        dialog.set_title(tr(lang, "app-preferences"));
        // Patru file, cu iconițe: Aspect, Jurnal, Siguranță, General.
        let mk = |title: &str, icon: &str| adw::PreferencesPage::builder().title(title).icon_name(icon).build();
        let look = mk(tr(lang, "app-appearance"), "applications-graphics-symbolic");
        let journal_page = mk(tr(lang, "cautare-journal"), "x-office-calendar-symbolic");
        let safety = mk(tr(lang, "app-security"), "channel-secure-symbolic");
        let general = mk(tr(lang, "app-general"), "preferences-system-symbolic");

        // Un rând cu variante, legat de o setare.
        fn combo<T: Copy + PartialEq + 'static, const N: usize>(
            app: &Rc<App>,
            title: &str,
            table: &'static [(T, &'static str, &'static str); N],
            current: T,
            set: fn(&mut setari::Settings, T),
            after: fn(&Rc<App>),
        ) -> adw::ComboRow {
            let names: Vec<&str> = table.iter().map(|(_, _, id)| tr(app.lang, id)).collect();
            let row = adw::ComboRow::builder().title(title).model(&gtk::StringList::new(&names)).build();
            row.set_selected(table.iter().position(|(v, ..)| *v == current).unwrap_or(0) as u32);
            let weak = Rc::downgrade(app);
            row.connect_selected_notify(move |r| {
                let Some(app) = weak.upgrade() else { return };
                if let Some((v, ..)) = table.get(r.selected() as usize) {
                    set(&mut app.settings.borrow_mut(), *v);
                    app.apply_settings();
                    after(&app);
                }
            });
            row
        }

        let paper = adw::PreferencesGroup::builder().title(tr(lang, "app-paper-and-writing")).build();
        paper.add(&combo(self, tr(lang, "app-pattern"), &setari::PAPERS, s.paper, |st, v| st.paper = v, |_| {}));
        paper.add(&combo(self, tr(lang, "app-color"), &setari::COLORS, s.color, |st, v| st.color = v, |_| {}));
        paper.add(&combo(
            self,
            tr(lang, "app-dark-mode"),
            &setari::SCHEMES,
            s.scheme,
            |st, v| st.scheme = v,
            |_| {},
        ));
        look.add(&paper);

        let mig = adw::PreferencesGroup::builder()
            .title(tr(lang, "app-migration-2"))
            .description(tr(lang, "app-sorting-unfinished-tasks-in-the"))
            .build();
        let auto = adw::SwitchRow::builder()
            .title(tr(lang, "app-starts-by-itself"))
            .subtitle(tr(lang, "app-otherwise-only-with-the-migrate"))
            .active(s.auto_migrate)
            .build();
        let weak = Rc::downgrade(self);
        auto.connect_active_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().auto_migrate = r.is_active();
                app.apply_settings();
            }
        });
        mig.add(&auto);
        let hour = adw::SpinRow::with_range(16.0, 23.0, 1.0);
        hour.set_title(tr(lang, "app-evening-migration-time"));
        hour.set_subtitle(tr(lang, "app-from-this-hour-for-example"));
        hour.set_value(s.evening_hour as f64);
        auto.bind_property("active", &hour, "sensitive").sync_create().build();
        let weak = Rc::downgrade(self);
        hour.connect_value_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().evening_hour = r.value() as u32;
                app.apply_settings();
            }
        });
        mig.add(&hour);
        journal_page.add(&mig);

        let win = adw::PreferencesGroup::builder().title(tr(lang, "app-window")).build();
        let tray = adw::SwitchRow::builder()
            .title(tr(lang, "app-keep-in-the-system-tray"))
            .subtitle(tr(lang, "app-the-tray-icon-reopens-it"))
            .active(s.tray)
            .build();
        let weak = Rc::downgrade(self);
        tray.connect_active_notify(move |r| {
            let Some(app) = weak.upgrade() else { return };
            let ok = app.set_tray(r.is_active());
            if r.is_active() && !ok {
                r.set_active(false);
                return;
            }
            app.settings.borrow_mut().tray = r.is_active();
            app.apply_settings();
        });
        win.add(&tray);
        general.add(&win);
        if actualizari::available() {
            let g = adw::PreferencesGroup::builder().title(tr(lang, "app-new-versions")).build();
            let row = adw::SwitchRow::builder()
                .title(tr(lang, "app-check-once-a-day"))
                .subtitle(actualizari::explain(lang))
                .active(s.updates == Some(true))
                .build();
            let weak = Rc::downgrade(self);
            row.connect_active_notify(move |r| {
                if let Some(app) = weak.upgrade() {
                    app.set_updates(r.is_active());
                }
            });
            g.add(&row);
            general.add(&g);
        }

        // Pagina și textul.
        let pages = adw::PreferencesGroup::builder().title(tr(lang, "app-notebook")).build();
        paper.add(&combo(self, tr(lang, "app-text-size"), &setari::TEXT_SIZES, s.text, |st, v| st.text = v, |_| {}));
        // Fontul paginilor: al sistemului sau unul dintre cele care vin cu aplicația.
        let mut names: Vec<&str> = vec![tr(lang, "app-system-font")];
        names.extend(fonturi::FONTS.iter().map(|f| f.name));
        let font_row = adw::ComboRow::builder()
            .title(tr(lang, "app-writing-font"))
            .subtitle(tr(lang, "app-only-in-the-notebook-pages"))
            .model(&gtk::StringList::new(&names))
            .build();
        font_row.set_selected(fonturi::FONTS.iter().position(|f| f.key == s.font).map(|i| i as u32 + 1).unwrap_or(0));
        let weak = Rc::downgrade(self);
        font_row.connect_selected_notify(move |r| {
            let Some(app) = weak.upgrade() else { return };
            let key = match r.selected() {
                0 => String::new(),
                i => fonturi::FONTS.get(i as usize - 1).map(|f| f.key.to_string()).unwrap_or_default(),
            };
            app.settings.borrow_mut().font = key;
            app.apply_settings();
        });
        paper.add(&font_row);
        pages.add(&combo(self, tr(lang, "app-show-at-startup"), &setari::STARTS, s.start, |st, v| st.start = v, |_| {}));
        let one = adw::SwitchRow::builder()
            .title(tr(lang, "app-a-single-page"))
            .subtitle(tr(lang, "app-only-the-shown-day-without"))
            .active(s.one_page)
            .build();
        let weak = Rc::downgrade(self);
        one.connect_active_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().one_page = r.is_active();
                app.apply_settings();
                app.refresh();
            }
        });
        pages.add(&one);
        let vim = adw::SwitchRow::builder()
            .title(tr(lang, "app-vim-keys"))
            .subtitle(tr(lang, "app-outside-the-writing-line-j"))
            .active(s.vim)
            .build();
        let weak = Rc::downgrade(self);
        vim.connect_active_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().vim = r.is_active();
                app.apply_settings();
            }
        });
        pages.add(&vim);
        look.add(&pages);

        let worth = adw::SpinRow::with_range(2.0, 10.0, 1.0);
        worth.set_title(tr(lang, "app-still-worth-it-after"));
        worth.set_subtitle(tr(lang, "app-how-many-moves-of-the"));
        worth.set_value(s.worth as f64);
        let weak = Rc::downgrade(self);
        worth.connect_value_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().worth = r.value() as u32;
                app.apply_settings();
                app.refresh();
            }
        });
        mig.add(&worth);

        // Copiile de siguranță.
        let bk = adw::PreferencesGroup::builder()
            .title(tr(lang, "app-backups"))
            .description(tr(lang, "app-the-whole-journal-as-a"))
            .build();
        let how = combo(self, tr(lang, "app-how-often"), &setari::BACKUPS, s.backup, |st, v| st.backup = v, |_| {});
        bk.add(&how);
        let folder = adw::ActionRow::builder()
            .title(tr(lang, "app-folder"))
            .subtitle(s.backup_folder().display().to_string())
            .subtitle_selectable(true)
            .build();
        let pick = gtk::Button::builder().label(tr(lang, "app-choose")).valign(gtk::Align::Center).build();
        folder.add_suffix(&pick);
        let (weak, row, dl) = (Rc::downgrade(self), folder.clone(), dialog.clone());
        pick.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else { return };
            let fd = gtk::FileDialog::builder().title(tr(app.lang, "app-backup-folder")).modal(true).build();
            let (weak, row) = (Rc::downgrade(&app), row.clone());
            let parent = dl.root().and_downcast::<gtk::Window>();
            fd.select_folder(parent.as_ref(), gio::Cancellable::NONE, move |res| {
                let (Some(app), Ok(f)) = (weak.upgrade(), res) else { return };
                if let Some(p) = f.path() {
                    row.set_subtitle(&p.display().to_string());
                    app.settings.borrow_mut().backup_dir = Some(p);
                    app.apply_settings();
                }
            });
        });
        bk.add(&folder);
        let keep = adw::SpinRow::with_range(1.0, 100.0, 1.0);
        keep.set_title(tr(lang, "app-how-many-backups-to-keep"));
        keep.set_subtitle(tr(lang, "app-the-oldest-are-deleted"));
        keep.set_value(s.backup_keep as f64);
        let weak = Rc::downgrade(self);
        keep.connect_value_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.settings.borrow_mut().backup_keep = r.value() as u32;
                app.apply_settings();
            }
        });
        bk.add(&keep);
        let last = copii::list(&s.backup_folder()).last().map(|(d, _)| self.lang.day_title(*d));
        let now = adw::ActionRow::builder()
            .title(tr(lang, "app-last-backup"))
            .subtitle(last.unwrap_or_else(|| tr(lang, "app-none-yet").to_string()))
            .build();
        let make = gtk::Button::builder().label(tr(lang, "app-back-up-now")).valign(gtk::Align::Center).build();
        now.add_suffix(&make);
        let (weak, row) = (Rc::downgrade(self), now.clone());
        make.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.backup(true);
                row.set_subtitle(&app.lang.day_title(app.today.get()));
            }
        });
        bk.add(&now);
        journal_page.add(&bk);

        // Protecția: un singur comutator. Protejat = criptat, cu o parolă și cheia de recuperare;
        // sub el, portofelul de chei, PIN-ul după blocarea ecranului și schimbarea parolei.
        let enc = lanruj_core::crypt::enabled(self.journal.root());
        let close_prefs = {
            let d = dialog.clone();
            move || {
                d.close();
            }
        };
        let pr = adw::PreferencesGroup::builder()
            .title(tr(lang, "app-protection"))
            .description(tr(lang, "app-protection-description"))
            .build();
        let protect = adw::SwitchRow::builder()
            .title(tr(lang, "app-protect-with-password"))
            .subtitle(if enc { tr(lang, "app-the-files-can-be-read") } else { tr(lang, "app-the-files-can-be-read-2") })
            .active(enc)
            .build();
        let (weak, cp, busy) = (Rc::downgrade(self), close_prefs.clone(), Rc::new(Cell::new(false)));
        protect.connect_active_notify(move |r| {
            let Some(app) = weak.upgrade() else { return };
            if busy.get() || r.is_active() == lanruj_core::crypt::enabled(app.journal.root()) {
                return;
            }
            // Comutatorul rămâne cum era până trece prin dialog; Setările se închid, ca să se vadă dialogul.
            busy.set(true);
            r.set_active(!r.is_active());
            busy.set(false);
            cp();
            if lanruj_core::crypt::enabled(app.journal.root()) {
                app.decrypt_dialog(|| {});
            } else {
                app.encrypt_dialog(|| {});
            }
        });
        pr.add(&protect);
        if enc {
            let remember = adw::SwitchRow::builder()
                .title(tr(lang, "app-open-without-password"))
                .subtitle(tr(lang, "app-in-the-keyring-it-opens"))
                .active(s.remember)
                .build();
            let (weak, busy) = (Rc::downgrade(self), Rc::new(Cell::new(false)));
            remember.connect_active_notify(move |r| {
                let Some(app) = weak.upgrade() else { return };
                if busy.get() {
                    return;
                }
                let root = app.journal.root().to_path_buf();
                if !r.is_active() {
                    app.settings.borrow_mut().remember = false;
                    app.apply_settings();
                    glib::spawn_future_local(incuiere::keyring_clear(root));
                    return;
                }
                // Pornit: e nevoie de parola jurnalului, ca să fie pusă în portofel.
                let (r2, busy2) = (r.clone(), busy.clone());
                app.ask_password_then(
                    tr(app.lang, "app-remember-the-password"),
                    tr(app.lang, "app-type-the-journal-password-it"),
                    tr(app.lang, "app-remember"),
                    move |app, secret| {
                        app.settings.borrow_mut().remember = true;
                        app.apply_settings();
                        app.remember_password(secret);
                    },
                    move || {
                        busy2.set(true);
                        r2.set_active(false);
                        busy2.set(false);
                    },
                );
            });
            pr.add(&remember);

            let pin = adw::SwitchRow::builder()
                .title(tr(lang, "app-pin-after-screen-lock"))
                .subtitle(tr(lang, "app-pin-after-screen-lock-description"))
                .active(s.lock == setari::Lock::Pin)
                .build();
            let (weak, busy) = (Rc::downgrade(self), Rc::new(Cell::new(false)));
            pin.connect_active_notify(move |r| {
                let Some(app) = weak.upgrade() else { return };
                if busy.get() {
                    return;
                }
                if !r.is_active() {
                    if let Err(e) = incuiere::set_lock(None) {
                        app.error(&e);
                    }
                    app.settings.borrow_mut().lock = setari::Lock::None;
                    app.apply_settings();
                    return;
                }
                let (weak, r2, busy2) = (Rc::downgrade(&app), r.clone(), busy.clone());
                incuiere::new_pin_dialog(&app, move |ok| {
                    let Some(app) = weak.upgrade() else { return };
                    if ok {
                        app.settings.borrow_mut().lock = setari::Lock::Pin;
                        app.apply_settings();
                    } else {
                        busy2.set(true);
                        r2.set_active(false);
                        busy2.set(false);
                    }
                });
            });
            pr.add(&pin);

            let pass = adw::ActionRow::builder().title(tr(lang, "cheie-password")).subtitle(tr(lang, "cheie-the-recovery-key-stays-the")).build();
            let change = gtk::Button::builder().label(tr(lang, "app-change-password")).valign(gtk::Align::Center).build();
            pass.add_suffix(&change);
            let weak = Rc::downgrade(self);
            change.connect_clicked(move |_| {
                if let Some(app) = weak.upgrade() {
                    app.change_password_dialog();
                }
            });
            pr.add(&pass);
        }
        let auto = adw::SwitchRow::builder()
            .title(tr(lang, "app-start-with-the-computer"))
            .active(incuiere::autostart())
            .build();
        let weak = Rc::downgrade(self);
        auto.connect_active_notify(move |r| {
            if let (Some(app), Err(e)) = (weak.upgrade(), incuiere::set_autostart(r.is_active())) {
                app.error(&e);
            }
        });
        win.add(&auto);
        safety.add(&pr);

        let lg = adw::PreferencesGroup::builder()
            .title(tr(lang, "app-language"))
            .description(tr(lang, "app-the-app-reopens-in-the"))
            .build();
        lg.add(&combo(self, tr(lang, "app-app-language"), &setari::LANGS, s.lang, |st, v| st.lang = v, |app| {
            // Fereastra se reface, cu noua limbă, după ce se închide dialogul.
            let weak = Rc::downgrade(app);
            glib::idle_add_local_once(move || {
                let Some(app) = weak.upgrade() else { return };
                let Some(gapp) = app.window.application() else { return };
                let Some(gapp) = gapp.downcast_ref::<adw::Application>().cloned() else { return };
                let _hold = gapp.hold();
                app.set_tray(false);
                let old = app.window.clone();
                let key = app.journal.key();
                drop(app);
                old.destroy();
                build_main(&gapp, key);
            });
        }));
        general.add(&lg);

        for p in [&look, &journal_page, &safety, &general] {
            dialog.add(p);
        }
        // Doar la probe: LANRUJ_FILA_SETARI=0..3 deschide direct o filă.
        #[cfg(debug_assertions)]
        if let Some(n) = std::env::var("LANRUJ_FILA_SETARI").ok().and_then(|n| n.parse::<usize>().ok())
            && let Some(p) = [&look, &journal_page, &safety, &general].get(n)
        {
            dialog.set_visible_page(*p);
        }
        dialog.present(Some(&self.window));
    }
}
