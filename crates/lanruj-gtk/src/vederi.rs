// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce se vede în pagină: reîmprospătarea, mersul între zile, săptămâni, luni și planuri, calendarul.

use super::*;

impl App {
    pub fn refresh(self: &Rc<Self>) {
        // Biletele nu stau peste rezultatele căutării.
        for w in self.notes_widgets.borrow().iter() {
            w.set_visible(!self.searching.get());
        }
        if self.searching.get() {
            for w in &self.normal_header {
                w.set_visible(false);
            }
            self.today_button.set_visible(false);
            self.migrate_button.set_visible(false);
            self.title.set_title(tr(self.lang, "app-search"));
            self.title.set_subtitle(tr(self.lang, "app-esc-closes-the-search"));
            return;
        }
        if let View::Diary(d) = self.view.get()
            && !self.migrating()
        {
            self.content_stack.set_visible_child_name("jurnal");
            for w in &self.normal_header {
                w.set_visible(true);
            }
            self.refresh_diary(d);
            self.today_button.set_visible(d != self.today.get());
            self.migrate_button.set_visible(false);
            if self.nav.selected_row().map(|r| r.index()) != Some(1) {
                self.nav.select_row(Some(&self.nav_rows[1]));
            }
            self.sync_calendar();
            return;
        }
        if self.content_stack.visible_child_name().as_deref() == Some("jurnal") {
            self.flush_diary();
            self.content_stack.set_visible_child_name("caiet");
        }
        let month_view = matches!(self.view.get(), View::Month(..)) && !self.migrating();
        let future_view = matches!(self.view.get(), View::Future(..)) && !self.migrating();
        let week_view = matches!(self.view.get(), View::Week(..)) && !self.migrating();
        let topic_view = matches!(self.view.get(), View::Topic(..)) && !self.migrating();
        let index_view = matches!(self.view.get(), View::Index) && !self.migrating();
        let tracking_view = matches!(self.view.get(), View::Tracking(..)) && !self.migrating();
        if self.migrating() {
            self.refresh_migration();
        } else if let View::Month(y, m) = self.view.get() {
            self.refresh_month(y, m);
        } else if let View::Future(y, m) = self.view.get() {
            self.refresh_future(y, m);
        } else if let View::Week(y, w) = self.view.get() {
            self.refresh_week(y, w);
        } else if index_view {
            self.refresh_index();
        } else if let View::Topic(d, n) = self.view.get() {
            self.refresh_topic(d, n);
        } else if let View::Tracking(y, m) = self.view.get() {
            self.refresh_tracking(y, m);
        } else {
            self.refresh_normal();
        }
        // Câmpurile de scriere: în viitor pe ambele pagini, în rest doar în dreapta.
        if let Some(q) = &self.left.quick {
            q.set_visible(future_view || week_view || topic_view);
        }
        if let Some(q) = &self.right.quick {
            q.set_visible(!week_view && !index_view && !topic_view && !tracking_view);
        }
        let ph = if future_view {
            tr(self.lang, "app-write-here-day-first-15")
        } else {
            tr(self.lang, "app-write-here-task-o-event")
        };
        for q in [&self.left.quick, &self.right.quick].into_iter().flatten() {
            q.set_placeholder_text(Some(ph));
        }
        self.left.place_quick();
        self.right.place_quick();
        self.refresh_migration_header();
        self.today_button.set_visible(!self.migrating() && self.present().is_some_and(|v| v != self.view.get() || (v == View::Day && self.shown.get() != self.today.get())));
        self.migrate_button.set_visible(!self.migrating() && !future_view && !index_view && !topic_view && !tracking_view);
        if index_view || topic_view {
            for w in &self.normal_header {
                w.set_visible(false);
            }
        }
        let row = if index_view || topic_view {
            6
        } else if tracking_view {
            5
        } else if month_view {
            3
        } else if week_view {
            2
        } else if future_view {
            4
        } else {
            0
        };
        if self.nav.selected_row().map(|r| r.index()) != Some(row as i32) {
            self.nav.select_row(Some(&self.nav_rows[row]));
        }
        self.layout();
        let t = self.today.get();
        self.today_count.set_label(&match self.load(t).open_tasks() {
            0 => String::new(),
            n => n.to_string(),
        });
        self.sync_calendar();
    }

    pub(crate) fn refresh_migration(self: &Rc<Self>) {
        let (source, target, current, order, decided, new_ids) = {
            let m = self.mig.borrow();
            let m = m.as_ref().expect("în migrare");
            (m.source, m.target, m.current(), m.order.clone(), m.decided.clone(), m.new_ids.clone())
        };
        let left = self.journal.load_ref(source).unwrap_or_else(|e| {
            self.error(&e);
            Day::new(self.today.get())
        });
        let right = self.journal.load_ref(target).unwrap_or_else(|e| {
            self.error(&e);
            Day::new(self.today.get())
        });
        let panel = match current {
            Some(i) => match left.items.get(i) {
                Some(lanruj_core::Item::Entry(e)) => Some(self.build_panel(e, decided.get(&i).copied())),
                _ => None,
            },
            None => Some(self.build_done_panel()),
        };
        let view = MigView { current, candidates: &order, decided: &decided, panel, new_ids: &new_ids, is_source: true };
        let (sl, st) = self.page_labels(source);
        self.left.fill(self, &left, source, &sl, &st, Some(&view));
        let view = MigView { current: None, candidates: &[], decided: &decided, panel: None, new_ids: &new_ids, is_source: false };
        let (tl, tt) = self.page_labels(target);
        self.right.fill(self, &right, target, &tl, &tt, Some(&view));
    }

    /// Eticheta și titlul unei pagini: („Azi”, „Vineri, 20 noiembrie 2026”) sau
    /// („Luna aceasta · sarcini”, „Noiembrie 2026”).
    pub(crate) fn page_labels(&self, r: PageRef) -> (String, String) {
        match r {
            PageRef::Future { year, month } => (self.future_label(year, month), self.lang.month_title(year, month)),
            PageRef::Week { year, week } => {
                let plan = tr(self.lang, "jurnal-week-plan");
                let rel = self.relative_week(year, week);
                (if rel.is_empty() { plan.to_string() } else { format!("{rel} · {plan}") }, self.lang.week_title(week))
            }
            PageRef::Day(d) => (self.relative(d), self.lang.day_title(d)),
            PageRef::Topic { .. } => ("Index".into(), self.journal.load_ref(r).ok().and_then(|d| d.heading).unwrap_or_default()),
            PageRef::Month { year, month } => {
                let rel = self.relative_month(year, month);
                let tasks = tr(self.lang, "app-monthly-tasks");
                (if rel.is_empty() { tasks.to_string() } else { format!("{rel} · {tasks}") }, self.lang.month_title(year, month))
            }
        }
    }

    pub(crate) fn refresh_normal(self: &Rc<Self>) {
        let shown = self.shown.get();
        let prev = shown - Duration::days(1);
        let right = self.load(shown);
        let left = self.load(prev);
        self.right.fill(self, &right, PageRef::Day(shown), &self.relative(shown), &self.lang.day_title(shown), None);
        self.left.fill(self, &left, PageRef::Day(prev), &self.relative(prev), &self.lang.day_title(prev), None);
        self.title.set_title(&self.lang.day_title_short(shown));
        let mut sub = self.relative(shown);
        if shown.year() != self.today.get().year() {
            sub = format!("{} · {}", shown.year(), sub);
        }
        self.title.set_subtitle(&sub);
    }

    /// Cum se numește o lună față de cea de acum.
    pub(crate) fn relative_month(&self, y: i32, m: u32) -> String {
        let t = self.today.get();
        let n = (y - t.year()) * 12 + m as i32 - t.month() as i32;
        let l = self.lang;
        match n {
            0 => tr(l, "activitati-this-month").into(),
            -1 => tr(l, "app-last-month").into(),
            1 => tr(l, "app-next-month").into(),
            _ => String::new(),
        }
    }

    pub(crate) fn refresh_month(self: &Rc<Self>, y: i32, m: u32) {
        let month = match self.journal.load_month(y, m) {
            Ok(mo) => mo,
            Err(e) => {
                self.error(&e);
                lanruj_core::Month::new(y, m)
            }
        };
        let title = self.lang.month_title(y, m);
        self.left.fill_calendar(self, &month, &title);
        let mut tasks = Day::new(NaiveDate::from_ymd_opt(y, m, 1).expect("lună validă"));
        tasks.items = month.tasks.clone();
        let r = PageRef::Month { year: y, month: m };
        self.right.fill(self, &tasks, r, tr(self.lang, "app-monthly-tasks"), &title, None);
        self.title.set_title(&title);
        self.title.set_subtitle(&self.relative_month(y, m));
    }

    /// „Săptămâna aceasta”, „Săptămâna trecută”, „Săptămâna viitoare”.
    pub(crate) fn relative_week(&self, y: i32, w: u32) -> String {
        let monday = lanruj_core::week_monday(y, w);
        let this = lanruj_core::week_monday(self.today.get().iso_week().year(), self.today.get().iso_week().week());
        match (monday - this).num_days() / 7 {
            0 => tr(self.lang, "app-this-week").into(),
            -1 => tr(self.lang, "app-last-week").into(),
            1 => tr(self.lang, "app-next-week").into(),
            _ => String::new(),
        }
    }

    pub(crate) fn refresh_week(self: &Rc<Self>, y: i32, w: u32) {
        let r = PageRef::Week { year: y, week: w };
        let plan = self.journal.load_ref(r).unwrap_or_else(|e| {
            self.error(&e);
            Day::new(lanruj_core::week_monday(y, w))
        });
        let (label, title) = self.page_labels(r);
        self.left.fill(self, &plan, r, &label, &title, None);
        let monday = lanruj_core::week_monday(y, w);
        self.right.fill_week_days(self, monday);
        self.title.set_title(&self.lang.week_title(w));
        self.title.set_subtitle(&self.lang.week_range(monday));
    }

    pub fn go_week(self: &Rc<Self>, y: i32, w: u32) {
        self.leave_search();
        if self.migrating() {
            self.end_migration(false);
        }
        self.editing.set(None);
        self.cal_editing.set(None);
        self.selected.set(None);
        self.view.set(View::Week(y, w));
        self.refresh();
    }

    pub(crate) fn shift_week(self: &Rc<Self>, delta: i32) {
        if let View::Week(y, w) = self.view.get() {
            let d = lanruj_core::week_monday(y, w) + Duration::days(7 * delta as i64);
            self.go_week(d.iso_week().year(), d.iso_week().week());
        }
    }

    /// „Luna viitoare”, „Peste 3 luni”.
    pub(crate) fn future_label(&self, y: i32, m: u32) -> String {
        let t = self.today.get();
        let n = (y - t.year()) * 12 + m as i32 - t.month() as i32;
        match n {
            1 => tr(self.lang, "app-next-month").into(),
            n => trf(self.lang, "app-peste-luni", &[("n", n.into())]),
        }
    }

    pub(crate) fn refresh_future(self: &Rc<Self>, y: i32, m: u32) {
        let (y2, m2) = lanruj_core::migrate::next_month(y, m);
        for (page, (yy, mm)) in [(&self.left, (y, m)), (&self.right, (y2, m2))] {
            let r = PageRef::Future { year: yy, month: mm };
            let day = self.journal.load_ref(r).unwrap_or_else(|e| {
                self.error(&e);
                Day::new(self.today.get())
            });
            page.fill(self, &day, r, &self.future_label(yy, mm), &self.lang.month_title(yy, mm), None);
        }
        self.title.set_title(tr(self.lang, "cautare-future-log"));
        self.title.set_subtitle(&format!("{} - {}", self.lang.month_title(y, m), self.lang.month_title(y2, m2)));
    }

    /// Prima lună din jurnalul viitor: luna viitoare.
    pub(crate) fn future_start(&self) -> (i32, u32) {
        let t = self.today.get();
        lanruj_core::migrate::next_month(t.year(), t.month())
    }

    pub fn go_future(self: &Rc<Self>, y: i32, m: u32) {
        self.leave_search();
        if self.migrating() {
            self.end_migration(false);
        }
        self.editing.set(None);
        self.cal_editing.set(None);
        // Nu mai devreme de luna viitoare.
        let start = self.future_start();
        let (y, m) = if (y, m) < start { start } else { (y, m) };
        self.selected.set(None);
        self.view.set(View::Future(y, m));
        self.refresh();
    }

    /// Lunile din jurnalul viitor, două câte două.
    pub(crate) fn shift_future(self: &Rc<Self>, delta: i32) {
        if let View::Future(y, m) = self.view.get() {
            let idx = y * 12 + m as i32 - 1 + 2 * delta;
            self.go_future(idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32);
        }
    }

    pub fn go_month(self: &Rc<Self>, y: i32, m: u32) {
        self.leave_search();
        if self.migrating() {
            self.end_migration(false);
        }
        self.editing.set(None);
        self.cal_editing.set(None);
        self.selected.set(None);
        self.view.set(View::Month(y, m));
        self.refresh();
    }

    /// Luna de dinainte (-1) sau de după (+1).
    pub(crate) fn shift_month(self: &Rc<Self>, delta: i32) {
        if let View::Month(y, m) = self.view.get() {
            let idx = y * 12 + m as i32 - 1 + delta;
            self.go_month(idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32);
        }
    }

    pub fn start_cal_edit(self: &Rc<Self>, day: u32) {
        self.cal_editing.set(Some(day));
        self.refresh();
    }

    /// Textul unei zile din calendarul lunii; mai multe rânduri se despart prin „;”.
    pub fn finish_cal_edit(self: &Rc<Self>, text: Option<String>) {
        let Some(day) = self.cal_editing.take() else { return };
        if let (Some(text), View::Month(y, m)) = (text, self.view.get()) {
            let texts: Vec<String> = text.split(';').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
            if let Err(e) = self.journal.update_month(y, m, self.lang, |mo| mo.set_day(day, &texts)) {
                self.error(&e);
            }
        }
        self.refresh();
    }

    /// Calendarul mic: ziua arătată selectată, zilele scrise cu un punct.
    /// Pagina de azi a secțiunii deschise: luna aceasta în Monitorizare, săptămâna aceasta… Indexul nu are una.
    pub(crate) fn present(&self) -> Option<View> {
        let t = self.today.get();
        Some(match self.view.get() {
            View::Day => View::Day,
            View::Diary(_) => View::Diary(t),
            View::Week(..) => View::Week(t.iso_week().year(), t.iso_week().week()),
            View::Month(..) => View::Month(t.year(), t.month()),
            View::Future(..) => {
                let (y, m) = self.future_start();
                View::Future(y, m)
            }
            View::Tracking(..) => View::Tracking(t.year(), t.month()),
            View::Index | View::Topic(..) => return None,
        })
    }

    /// „Azi” (Alt+Home): la ziua de azi, în secțiunea deschisă. Din Index, la pagina zilei.
    pub(crate) fn go_today(self: &Rc<Self>) {
        match self.present().unwrap_or(View::Day) {
            View::Diary(d) => {
                self.go_diary(d);
                self.diary.view.grab_focus();
            }
            View::Week(y, w) => self.go_week(y, w),
            View::Month(y, m) => self.go_month(y, m),
            View::Future(y, m) => self.go_future(y, m),
            View::Tracking(y, m) => {
                self.tracking_focus.set(None);
                self.go_tracking(y, m);
            }
            _ => {
                self.go(self.today.get());
                if let Some(q) = &self.right.quick {
                    q.grab_focus();
                }
            }
        }
        // Rândul zilei de azi, adus la vedere și când luna e mai lungă decât fereastra.
        if !matches!(self.view.get(), View::Day | View::Diary(_)) {
            for page in [&self.left, &self.right] {
                let scroll = page.scroll.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
                    if let (Some(v), Some(w)) = (scroll.child().and_downcast::<gtk::Viewport>(), with_class(scroll.upcast_ref(), "azi")) {
                        v.scroll_to(&w, None);
                    }
                });
            }
        }
    }

    pub(crate) fn sync_calendar(&self) {
        self.calendar_busy.set(true);
        let d = match self.mig.borrow().as_ref().map(|m| m.source) {
            Some(PageRef::Day(d)) => d,
            _ => self.shown.get(),
        };
        if let Ok(dt) = glib::DateTime::from_local(d.year(), d.month() as i32, d.day() as i32, 12, 0, 0.0) {
            self.calendar.select_day(&dt);
        }
        self.mark_calendar();
        self.calendar_busy.set(false);
    }

    pub fn mark_calendar(&self) {
        self.calendar.clear_marks();
        let (y, m) = (self.calendar.year(), self.calendar.month() as u32 + 1);
        let days = if matches!(self.view.get(), View::Diary(_)) { self.journal.diary_days(y, m) } else { self.journal.written_days(y, m) };
        for day in days {
            self.calendar.mark_day(day);
        }
    }

    pub fn go(self: &Rc<Self>, d: NaiveDate) {
        self.leave_search();
        // Plecarea din migrare spre altă zi e ca „Mai târziu”.
        if self.migrating() {
            self.end_migration(false);
        }
        self.editing.set(None);
        self.selected.set(None);
        self.view.set(View::Day);
        self.shown.set(d);
        self.refresh();
    }
}
