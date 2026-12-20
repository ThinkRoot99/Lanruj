// SPDX-License-Identifier: GPL-3.0-or-later
//! Textele interfeței, din fișierele de limbă `i18n/<limbă>/lanruj.ftl` (formatul Fluent,
//! <https://projectfluent.org>). Engleza e limba de bază: un text care lipsește dintr-o
//! traducere se arată în engleză.
//!
//! Fișierele sunt puse în program la compilare, deci aplicația nu caută nimic pe disc.

use crate::Lang;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// O valoare pusă într-un text (număr sau șir).
pub type Arg<'a> = FluentValue<'a>;

const RO: &str = include_str!("../../../i18n/ro/lanruj.ftl");
const EN: &str = include_str!("../../../i18n/en/lanruj.ftl");

type Bundle = FluentBundle<FluentResource>;

fn make(locale: &str, src: &str) -> Bundle {
    let res = FluentResource::try_new(src.to_string()).unwrap_or_else(|(res, errors)| {
        eprintln!("lanruj: fișierul de limbă „{locale}” are greșeli: {errors:?}");
        res
    });
    let mut b = FluentBundle::new_concurrent(vec![locale.parse().expect("limbă")]);
    // Fără semnele invizibile de izolare în jurul valorilor (GTK le-ar arăta ca spații).
    b.set_use_isolating(false);
    if let Err(errors) = b.add_resource(res) {
        eprintln!("lanruj: fișierul de limbă „{locale}” are texte de două ori: {errors:?}");
    }
    b
}

fn bundle(lang: Lang) -> &'static Bundle {
    static RO_B: OnceLock<Bundle> = OnceLock::new();
    static EN_B: OnceLock<Bundle> = OnceLock::new();
    match lang {
        Lang::Ro => RO_B.get_or_init(|| make("ro", RO)),
        Lang::En => EN_B.get_or_init(|| make("en", EN)),
    }
}

fn format(lang: Lang, id: &str, args: Option<&FluentArgs>) -> String {
    for l in [lang, Lang::En] {
        let b = bundle(l);
        if let Some(p) = b.get_message(id).and_then(|m| m.value()) {
            let mut errors = Vec::new();
            return b.format_pattern(p, args, &mut errors).into_owned();
        }
    }
    debug_assert!(false, "lipsește textul „{id}”");
    id.to_string()
}

/// Un text fără valori, în limba aleasă. Fiecare text se pregătește o singură dată.
pub fn t(lang: Lang, id: &str) -> &'static str {
    static CACHE: OnceLock<Mutex<HashMap<(Lang, String), &'static str>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let mut c = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(s) = c.get(&(lang, id.to_string())) {
        return s;
    }
    let s: &'static str = Box::leak(format(lang, id, None).into_boxed_str());
    c.insert((lang, id.to_string()), s);
    s
}

/// Un text cu valori: `tf(lang, "zile", &[("n", 5.into())])`.
pub fn tf(lang: Lang, id: &str, args: &[(&str, FluentValue)]) -> String {
    let mut a = FluentArgs::new();
    for (k, v) in args {
        a.set(*k, v.clone());
    }
    format(lang, id, Some(&a))
}

/// Toate numele textelor dintr-o limbă (pentru verificarea traducerilor).
#[cfg(test)]
fn ids(lang: Lang) -> Vec<String> {
    let src = match lang {
        Lang::Ro => RO,
        Lang::En => EN,
    };
    let res = FluentResource::try_new(src.to_string()).unwrap_or_else(|(r, _)| r);
    res.entries()
        .filter_map(|e| match e {
            fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fisierele_de_limba_se_citesc_fara_greseli_si_au_aceleasi_texte() {
        for (name, src) in [("ro", RO), ("en", EN)] {
            if let Err((_, errors)) = FluentResource::try_new(src.to_string()) {
                panic!("{name}: {errors:?}");
            }
        }
        let mut ro = ids(Lang::Ro);
        let mut en = ids(Lang::En);
        ro.sort();
        en.sort();
        let only_ro: Vec<_> = ro.iter().filter(|i| !en.contains(i)).collect();
        let only_en: Vec<_> = en.iter().filter(|i| !ro.contains(i)).collect();
        assert!(only_ro.is_empty() && only_en.is_empty(), "doar în ro: {only_ro:?}; doar în en: {only_en:?}");
        let mut dup = ro.clone();
        dup.dedup();
        assert_eq!(dup.len(), ro.len(), "texte cu același nume");
    }
}
