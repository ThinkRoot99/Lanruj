// SPDX-License-Identifier: GPL-3.0-or-later
//! Tastele din pagină: câmpul de scris, săgețile, scurtăturile pe rând și tastele Vim.

use super::*;

impl App {
    /// Fereastra cu scurtăturile de taste (Ctrl+?).
    /// Pagina pe care lucrează tastatura: cea cu câmpul de scriere
    /// (în dreapta; în Planuri și Pagina săptămânii, cea din stânga).
    pub(crate) fn key_page(&self) -> Option<(PageRef, &page::Page)> {
        if self.migrating() || self.searching.get() {
            return None;
        }
        Some(match self.view.get() {
            View::Day => (PageRef::Day(self.shown.get()), &self.right),
            View::Month(year, month) => (PageRef::Month { year, month }, &self.right),
            View::Week(year, week) => (PageRef::Week { year, week }, &self.left),
            View::Future(year, month) => (PageRef::Future { year, month }, &self.left),
            View::Index | View::Tracking(..) | View::Diary(_) => return None,
            View::Topic(date, n) => (PageRef::Topic { date, n }, &self.left),
        })
    }

    /// Tastele pentru intrări: ↑ ↓ alege, Enter editează, Delete șterge,
    /// Ctrl+Enter bifează, Esc întoarce în câmpul de scriere.
    pub(crate) fn entry_key(self: &Rc<Self>, key: gdk::Key, mods: gdk::ModifierType) -> glib::Propagation {
        let Some((r, page)) = self.key_page() else { return glib::Propagation::Proceed };
        if self.editing.get().is_some() || self.cal_editing.get().is_some() {
            return glib::Propagation::Proceed;
        }
        let in_quick = page.quick.as_ref().is_some_and(|q| q.has_focus() || q.focus_child().is_some());
        let focus = gtk::prelude::GtkWindowExt::focus(&self.window);
        // În alte câmpuri de text (etichete, căutare) tastele sunt ale lor.
        if !in_quick && focus.as_ref().is_some_and(|w| w.is::<gtk::Text>()) {
            return glib::Propagation::Proceed;
        }
        let day = match self.journal.load_ref(r) {
            Ok(d) => d,
            Err(_) => return glib::Propagation::Proceed,
        };
        let entries: Vec<usize> = day.items.iter().enumerate().filter(|(_, it)| matches!(it, lanruj_core::Item::Entry(_))).map(|(i, _)| i).collect();
        let sel = self.selected.get().filter(|(sr, _)| *sr == r).map(|(_, i)| i);
        let pos = sel.and_then(|i| entries.iter().position(|&e| e == i));
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let focus_quick = |s: &Rc<Self>| {
            s.selected.set(None);
            s.refresh();
            if let Some(q) = &page.quick {
                q.grab_focus();
            }
        };
        if self.settings.borrow().vim
            && !ctrl
            && !mods.contains(gdk::ModifierType::ALT_MASK)
            && let Some(p) = self.vim_key(key, r, in_quick, &entries, sel, pos)
        {
            return p;
        }
        match key {
            gdk::Key::Up if !ctrl => {
                let next = match pos {
                    Some(p) if p > 0 => Some(entries[p - 1]),
                    Some(p) => Some(entries[p]),
                    None => entries.last().copied(),
                };
                if let Some(i) = next {
                    self.selected.set(Some((r, i)));
                    gtk::prelude::GtkWindowExt::set_focus(&self.window, None::<&gtk::Widget>);
                    self.refresh();
                }
                glib::Propagation::Stop
            }
            gdk::Key::Down if !ctrl && pos.is_some() => {
                let p = pos.expect("verificat");
                if p + 1 < entries.len() {
                    self.selected.set(Some((r, entries[p + 1])));
                    self.refresh();
                } else {
                    focus_quick(self);
                }
                glib::Propagation::Stop
            }
            gdk::Key::Return | gdk::Key::KP_Enter if pos.is_some() && !in_quick => {
                let i = sel.expect("verificat");
                if ctrl {
                    self.toggle(r, i);
                } else {
                    self.start_edit(r, i);
                }
                glib::Propagation::Stop
            }
            gdk::Key::Tab | gdk::Key::ISO_Left_Tab if pos.is_some() && !in_quick => {
                let right = key == gdk::Key::Tab && !mods.contains(gdk::ModifierType::SHIFT_MASK);
                self.indent_entry(r, sel.expect("verificat"), right);
                glib::Propagation::Stop
            }
            gdk::Key::Delete | gdk::Key::KP_Delete if pos.is_some() && !in_quick => {
                let i = sel.expect("verificat");
                // După ștergere, selecția trece pe intrarea de dinainte (sau rămâne la loc).
                let after = match pos {
                    Some(p) if p > 0 => Some(entries[p - 1]),
                    // Prima intrare: cea de după îi ia locul.
                    Some(_) if entries.len() > 1 => Some(i),
                    _ => None,
                };
                self.selected.set(after.map(|a| (r, a)));
                self.delete_entry(r, i);
                glib::Propagation::Stop
            }
            gdk::Key::Escape if pos.is_some() => {
                focus_quick(self);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    }

    /// Schema Vim, în afara câmpurilor de scris („modul normal”).
    /// `None` = tasta nu e a ei și merge mai departe la tastele obișnuite.
    pub(crate) fn vim_key(self: &Rc<Self>, key: gdk::Key, r: PageRef, in_quick: bool, entries: &[usize], sel: Option<usize>, pos: Option<usize>) -> Option<glib::Propagation> {
        let stop = Some(glib::Propagation::Stop);
        let select = |i: Option<usize>| {
            if let Some(i) = i {
                self.selected.set(Some((r, i)));
                gtk::prelude::GtkWindowExt::set_focus(&self.window, None::<&gtk::Widget>);
                self.refresh();
            }
        };
        // Esc în câmpul de scris: înapoi în modul normal, pe ultima intrare.
        if in_quick {
            if key == gdk::Key::Escape {
                self.vim_pending.set(None);
                gtk::prelude::GtkWindowExt::set_focus(&self.window, None::<&gtk::Widget>);
                select(entries.last().copied());
                return stop;
            }
            return None;
        }
        let c = key.to_unicode()?;
        let prev = self.vim_pending.take();
        let action = |name: &str| {
            gtk::prelude::WidgetExt::activate_action(&self.window, name, None).ok();
        };
        match (prev, c) {
            (_, 'j') => select(match pos {
                Some(p) => entries.get(p + 1).or(entries.get(p)).copied(),
                None => entries.first().copied(),
            }),
            (_, 'k') => select(match pos {
                Some(p) => entries.get(p.saturating_sub(1)).copied(),
                None => entries.last().copied(),
            }),
            (Some('g'), 'g') => select(entries.first().copied()),
            (_, 'G') => select(entries.last().copied()),
            (_, 'h') => action("win.prev"),
            (_, 'l') => action("win.next"),
            (_, 't') => self.go(self.today.get()),
            (_, '/') => action("win.search"),
            (_, 'x') if sel.is_some() => self.toggle(r, sel.expect("verificat")),
            (_, 'i' | 'a' | 'c') if sel.is_some() => self.start_edit(r, sel.expect("verificat")),
            (_, 'i' | 'a' | 'o') => {
                self.selected.set(None);
                self.refresh();
                if let Some((_, page)) = self.key_page()
                    && let Some(q) = &page.quick
                {
                    q.grab_focus();
                }
            }
            (Some('d'), 'd') if sel.is_some() => {
                return Some(self.entry_key(gdk::Key::Delete, gdk::ModifierType::empty()));
            }
            (Some('>'), '>') if sel.is_some() => self.indent_entry(r, sel.expect("verificat"), true),
            (Some('<'), '<') if sel.is_some() => self.indent_entry(r, sel.expect("verificat"), false),
            (_, 'g' | 'd' | '>' | '<') => self.vim_pending.set(Some(c)),
            _ => return None,
        }
        stop
    }
}
