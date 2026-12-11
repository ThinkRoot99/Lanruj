// SPDX-License-Identifier: GPL-3.0-or-later
//! Ghidul (F1): toate instrucțiunile, pe capitole, într-o fereastră peste caiet.

use crate::{App, tr};
use adw::prelude::*;
use std::rc::Rc;

/// (titlul, textul) fiecărui capitol, din fișierele de limbă. Textul e markup Pango (<b>, <i>, <tt>).
const CAPITOLE: [(&str, &str); 22] = [
    ("ghid-getting-started-titlu", "ghid-getting-started-text"),
    ("ghid-short-version-titlu", "ghid-short-version-text"),
    ("ghid-the-journal-titlu", "ghid-the-journal-text"),
    ("ghid-quick-writing-titlu", "ghid-quick-writing-text"),
    ("ghid-signs-titlu", "ghid-signs-text"),
    ("ghid-pages-titlu", "ghid-pages-text"),
    ("ghid-migration-titlu", "ghid-migration-text"),
    ("ghid-edit-move-delete-titlu", "ghid-edit-move-delete-text"),
    ("ghid-colors-and-links-titlu", "ghid-colors-and-links-text"),
    ("ghid-the-index-titlu", "ghid-the-index-text"),
    ("ghid-pictures-and-files-titlu", "ghid-pictures-and-files-text"),
    ("ghid-tracking-titlu", "ghid-tracking-text"),
    ("ghid-tags-and-day-rating-titlu", "ghid-tags-and-day-rating-text"),
    ("ghid-search-titlu", "ghid-search-text"),
    ("ghid-export-and-print-titlu", "ghid-export-and-print-text"),
    ("ghid-keys-titlu", "ghid-keys-text"),
    ("ghid-where-the-journal-lives-titlu", "ghid-where-the-journal-lives-text"),
    ("ghid-files-titlu", "ghid-files-text"),
    ("ghid-preferences-titlu", "ghid-preferences-text"),
    ("ghid-encryption-titlu", "ghid-encryption-text"),
    ("ghid-lock-titlu", "ghid-lock-text"),
    ("ghid-useful-tips-titlu", "ghid-useful-tips-text"),
];

pub fn show(app: &Rc<App>) {
    let lang = app.lang;
    let dialog = adw::Dialog::builder().content_width(760).content_height(700).title(tr(lang, "ghid-guide")).build();
    let header = adw::HeaderBar::new();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 18);
    body.set_margin_top(12);
    body.set_margin_bottom(24);
    body.set_margin_start(18);
    body.set_margin_end(18);
    // Căutarea în ghid: rămân doar capitolele care conțin toate cuvintele.
    let search = gtk::SearchEntry::builder().placeholder_text(tr(lang, "ghid-search-the-guide")).build();
    body.append(&search);
    // Cuprinsul: un buton pentru fiecare capitol.
    let toc = adw::WrapBox::builder().child_spacing(6).line_spacing(6).build();
    body.append(&toc);
    let mut heads: Vec<gtk::Label> = Vec::new();
    let mut sections: Vec<(gtk::Box, String)> = Vec::new();
    for (title_id, text_id) in CAPITOLE {
        let (title, text) = (tr(lang, title_id), tr(lang, text_id));
        let h = gtk::Label::builder().label(title).xalign(0.0).css_classes(["title-3"]).build();
        let t = gtk::Label::builder().label(text).use_markup(true).wrap(true).xalign(0.0).selectable(true).css_classes(["ghid-text"]).build();
        let sec = gtk::Box::new(gtk::Orientation::Vertical, 6);
        sec.append(&h);
        sec.append(&t);
        body.append(&sec);
        heads.push(h);
        // Textul fără etichete de markup, pentru căutare.
        let plain = gtk::pango::parse_markup(text, '\0').map(|(_, t, _)| t.to_string()).unwrap_or_else(|_| text.to_string());
        sections.push((sec.clone(), lanruj_core::search::fold(&format!("{title} {plain}"))));
    }
    let clamp = adw::Clamp::builder().maximum_size(700).child(&body).build();
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&clamp).build();
    for (i, (title_id, _)) in CAPITOLE.iter().enumerate() {
        let b = gtk::Button::builder().label(tr(lang, title_id)).css_classes(["ghid-capitol"]).build();
        let (sc, h) = (scroll.clone(), heads[i].clone());
        b.connect_clicked(move |_| {
            // Derulează până la titlul capitolului.
            if let Some(p) = h.compute_point(&sc.child().expect("conținut"), &gtk::graphene::Point::new(0.0, 0.0)) {
                sc.vadjustment().set_value((p.y() as f64 - 8.0).max(0.0));
            }
        });
        toc.append(&b);
    }
    let tc = toc.clone();
    search.connect_search_changed(move |e| {
        let words: Vec<String> = lanruj_core::search::fold(&e.text()).split_whitespace().map(str::to_string).collect();
        for (sec, text) in &sections {
            sec.set_visible(words.iter().all(|w| text.contains(w.as_str())));
        }
        tc.set_visible(words.is_empty());
    });
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&scroll));
    dialog.set_child(Some(&view));
    dialog.present(Some(&app.window_widget()));
    search.grab_focus();
}
