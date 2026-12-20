// SPDX-License-Identifier: GPL-3.0-or-later
//! Paginile goale care așteaptă ceva: un desen mic, în cerneală, și o propoziție scurtă.
//! Dispar la primul rând scris. Zilele trecute fără notițe rămân curate.

use gtk::gsk;
use gtk::prelude::*;

/// Clasa după care se recunoaște desenul (nu se tipărește; rândul de scris stă deasupra lui).
pub const CLASS: &str = "pagina-goala";

/// Desenele: linii pe o foaie de 120 x 90.
pub enum Art {
    Cup,
    Feather,
    Plant,
    List,
    Mountain,
    Plane,
    Book,
    Moon,
}

impl Art {
    fn path(&self) -> &'static str {
        match self {
            Self::Cup => "M 34 40 h 42 v 22 a 15 15 0 0 1 -15 15 H 49 a 15 15 0 0 1 -15 -15 z M 76 46 h 6 a 8 8 0 0 1 0 17 h -7 M 26 83 h 60 M 47 31 c -5 -6 5 -9 0 -16 M 62 31 c -5 -6 5 -9 0 -16",
            Self::Feather => "M 88 10 C 60 14 44 32 38 62 c 24 -4 44 -20 50 -52 z M 38 62 l -8 16 M 38 62 C 50 46 62 34 74 24 M 42 80 c 12 -5 20 4 32 0 s 12 -3 18 -1",
            Self::Plant => "M 60 62 V 30 M 60 42 c -16 2 -24 -6 -24 -18 c 14 -1 23 5 24 18 z M 60 34 c 1 -13 10 -19 23 -18 c 0 12 -8 19 -23 18 z M 42 62 h 36 l -5 20 H 47 z",
            Self::List => "M 38 12 h 44 v 68 H 38 z M 46 29 l 4 4 l 6 -8 M 63 30 h 11 M 46 46 l 4 4 l 6 -8 M 63 47 h 11 M 46 63 l 4 4 l 6 -8 M 63 64 h 11",
            Self::Mountain => "M 20 78 L 50 32 L 68 60 L 77 48 L 100 78 z M 41 46 l 6 5 l 5 -5 l 5 5 l 3 -3 M 84 18 a 8 8 0 1 0 0.1 0 z",
            Self::Plane => "M 26 46 L 94 16 L 76 72 L 54 56 z M 54 56 L 94 16 M 54 56 L 54 76 L 64 63 M 40 70 l -8 5 M 44 80 l -6 4",
            Self::Book => "M 60 28 c -10 -7 -24 -8 -36 -6 v 46 c 12 -2 26 -1 36 6 c 10 -7 24 -8 36 -6 V 22 c -12 -2 -26 -1 -36 6 z M 60 28 v 46 M 33 34 c 7 0 13 1 18 3 M 33 46 c 7 0 13 1 18 3",
            Self::Moon => "M 66 16 a 30 30 0 1 0 26 42 a 25 25 0 0 1 -26 -42 z M 88 18 v 10 M 83 23 h 10 M 100 38 v 6 M 97 41 h 6",
        }
    }
}

/// Desenul cu titlul și propoziția lui.
pub fn invite(art: Art, title: &str, text: &str) -> gtk::Box {
    let b = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .vexpand(true)
        .can_target(false)
        .margin_top(16)
        .margin_bottom(16)
        .css_classes([CLASS])
        .build();
    let area = gtk::DrawingArea::builder().content_width(132).content_height(99).halign(gtk::Align::Center).css_classes(["desen"]).build();
    let path = gsk::Path::parse(art.path());
    area.set_draw_func(move |w, cr, _, _| {
        let Ok(path) = &path else { return };
        let c = w.color();
        cr.set_source_rgba(c.red() as f64, c.green() as f64, c.blue() as f64, c.alpha() as f64);
        cr.scale(1.1, 1.1);
        cr.set_line_width(2.4);
        cr.set_line_cap(gtk::cairo::LineCap::Round);
        cr.set_line_join(gtk::cairo::LineJoin::Round);
        path.to_cairo(cr);
        cr.stroke().ok();
    });
    b.append(&area);
    for (t, class) in [(title, "titlu-gol"), (text, "text-gol")] {
        b.append(&gtk::Label::builder().label(t).wrap(true).justify(gtk::Justification::Center).max_width_chars(44).css_classes([class]).build());
    }
    b
}
