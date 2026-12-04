// SPDX-License-Identifier: GPL-3.0-or-later
//! Setările aplicației, pe calculatorul acesta: `~/.config/lanruj/setari.ini`.

use gtk::glib;
use lanruj_core::Lang;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    Dots,
    Grid,
    Lines,
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaperColor {
    White,
    Warm,
    Yellow,
    Blue,
    Brown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `None` = limba sistemului.
    pub lang: Option<Lang>,
    pub paper: Paper,
    pub color: PaperColor,
    pub scheme: Scheme,
    /// Ora de la care migrarea de seară pornește singură.
    pub evening_hour: u32,
    /// Migrările pornesc singure (seara, la început de lună și de săptămână).
    pub auto_migrate: bool,
    /// La închidere, Lanruj rămâne în systray.
    pub tray: bool,
    /// Bara laterală strânsă (doar iconițe).
    pub sidebar_compact: bool,
    /// Mărimea textului, în procente (90, 100, 115, 130).
    pub text: u32,
    /// Mărimea textului din jurnal, în procente din mărimea de mai sus (restul aplicației rămâne la ea).
    pub diary_text: u32,
    /// Fontul paginilor: „” = al sistemului, altfel cheia unui font din `fonturi`.
    pub font: String,
    /// Pagina arătată la pornire.
    pub start: Start,
    /// O singură pagină (ca pe o fereastră îngustă) în loc de două alăturate.
    pub one_page: bool,
    /// De la a câta mutare apare „mai merită?”.
    pub worth: u32,
    /// Copiile de siguranță: cât de des, unde și câte se păstrează.
    pub backup: Backup,
    pub backup_dir: Option<PathBuf>,
    pub backup_keep: u32,
    /// Tastele ca în Vim: j/k, h/l, x, dd, >>, i/o, /.
    pub vim: bool,
    /// Încuietoarea: ce cere Lanruj la deschidere (jurnal necriptat) și după blocarea ecranului.
    pub lock: Lock,
    /// Lanruj se încuie când se blochează ecranul (jurnalul criptat se încuie mereu).
    pub lock_on_screen: bool,
    /// Parola jurnalului criptat stă în portofelul de chei (deschis odată cu sesiunea).
    pub remember: bool,
    /// Versiunile noi (doar în AppImage): `None` = nu a fost întrebat încă.
    pub updates: Option<bool>,
    /// Ziua ultimei verificări și versiunea care nu se mai anunță.
    pub updates_checked: String,
    pub updates_skipped: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    None,
    Password,
    Pin,
}

pub const LOCKS: [(Lock, &str, &str, &str); 3] = [
    (Lock::None, "nimic", "Nimic", "Nothing"),
    (Lock::Password, "parola", "O parolă", "A password"),
    (Lock::Pin, "pin", "Un PIN de 4 cifre", "A 4-digit PIN"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Day,
    Week,
    Month,
    Plans,
    Index,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backup {
    Off,
    Daily,
    Weekly,
}

pub const TEXT_SIZES: [(u32, &str, &str, &str); 4] = [
    (90, "mic", "Mic", "Small"),
    (100, "normal", "Normal", "Normal"),
    (115, "mare", "Mare", "Large"),
    (130, "foarte-mare", "Foarte mare", "Larger"),
];

pub const STARTS: [(Start, &str, &str, &str); 5] = [
    (Start::Day, "zi", "Pagina zilei", "Day page"),
    (Start::Week, "saptamana", "Pagina săptămânii", "Week page"),
    (Start::Month, "luna", "Pagina lunii", "Month page"),
    (Start::Plans, "planuri", "Planuri", "Plans"),
    (Start::Index, "index", "Index", "Index"),
];

pub const BACKUPS: [(Backup, &str, &str, &str); 3] = [
    (Backup::Off, "nu", "Nu", "Off"),
    (Backup::Daily, "zilnic", "O dată pe zi", "Once a day"),
    (Backup::Weekly, "saptamanal", "O dată pe săptămână", "Once a week"),
];

impl Default for Settings {
    fn default() -> Self {
        Settings { lang: Some(Lang::En), paper: Paper::Dots, color: PaperColor::Warm, scheme: Scheme::System, evening_hour: 21, auto_migrate: true, tray: false, sidebar_compact: false, text: 100, diary_text: 100, font: String::new(), start: Start::Day, one_page: false, worth: 3, backup: Backup::Weekly, backup_dir: None, backup_keep: 10, vim: false, lock: Lock::None, lock_on_screen: false, remember: false, updates: None, updates_checked: String::new(), updates_skipped: String::new() }
    }
}

pub const PAPERS: [(Paper, &str, &str, &str); 4] = [
    (Paper::Dots, "puncte", "Puncte", "Dots"),
    (Paper::Grid, "patratele", "Pătrățele", "Grid"),
    (Paper::Lines, "dungi", "Linii", "Lines"),
    (Paper::Plain, "alba", "Fără model", "Plain"),
];

pub const COLORS: [(PaperColor, &str, &str, &str); 5] = [
    (PaperColor::White, "alb", "Alb", "White"),
    (PaperColor::Warm, "cald", "Alb cald", "Warm white"),
    (PaperColor::Yellow, "galbui", "Gălbui", "Pale yellow"),
    (PaperColor::Blue, "albastru", "Albastru pal", "Pale blue"),
    (PaperColor::Brown, "maro", "Maro pal", "Pale brown"),
];

pub const SCHEMES: [(Scheme, &str, &str, &str); 3] = [
    (Scheme::System, "sistem", "Ca sistemul", "Follow system"),
    (Scheme::Light, "zi", "Mereu zi", "Always light"),
    (Scheme::Dark, "noapte", "Mereu noapte", "Always dark"),
];

pub const LANGS: [(Option<Lang>, &str, &str, &str); 3] = [
    (None, "auto", "Ca sistemul", "Follow system"),
    (Some(Lang::Ro), "ro", "Română", "Română"),
    (Some(Lang::En), "en", "English", "English"),
];

/// Există deja setări (deci nu e prima pornire)?
pub fn exists() -> bool {
    path().is_file()
}

fn path() -> PathBuf {
    // La probe (LANRUJ_DIR), setările stau lângă jurnalul de probă.
    if let Some(d) = std::env::var_os("LANRUJ_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d).join(".setari.ini");
    }
    glib::user_config_dir().join("lanruj").join("setari.ini")
}

/// Încuietoarea (parola sau PIN-ul de deschidere), încuiată cu ea însăși: `incuietoare.age`.
pub fn lock_file() -> PathBuf {
    if let Some(d) = std::env::var_os("LANRUJ_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d).join(".incuietoare.age");
    }
    glib::user_config_dir().join("lanruj").join("incuietoare.age")
}

fn find<T: Copy + PartialEq, const N: usize>(table: &[(T, &str, &str, &str); N], key: &str, default: T) -> T {
    table.iter().find(|(_, k, _, _)| *k == key).map(|(v, ..)| *v).unwrap_or(default)
}

fn key_of<T: Copy + PartialEq, const N: usize>(table: &[(T, &'static str, &'static str, &'static str); N], v: T) -> &'static str {
    table.iter().find(|(x, ..)| *x == v).map(|(_, k, ..)| *k).unwrap_or("")
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let kf = glib::KeyFile::new();
        if kf.load_from_file(path(), glib::KeyFileFlags::NONE).is_err() {
            return s;
        }
        let get = |k: &str| kf.string("lanruj", k).ok().map(|v| v.to_string());
        if let Some(v) = get("limba") {
            s.lang = find(&LANGS, &v, None);
        }
        if let Some(v) = get("hartie") {
            s.paper = find(&PAPERS, &v, s.paper);
        }
        if let Some(v) = get("culoare") {
            s.color = find(&COLORS, &v, s.color);
        }
        if let Some(v) = get("noapte") {
            s.scheme = find(&SCHEMES, &v, s.scheme);
        }
        if let Ok(h) = kf.integer("lanruj", "ora-migrarii")
            && (0..24).contains(&h)
        {
            s.evening_hour = h as u32;
        }
        if let Ok(b) = kf.boolean("lanruj", "migrare-automata") {
            s.auto_migrate = b;
        }
        if let Ok(b) = kf.boolean("lanruj", "systray") {
            s.tray = b;
        }
        if let Ok(b) = kf.boolean("lanruj", "bara-stransa") {
            s.sidebar_compact = b;
        }
        if let Some(v) = get("text") {
            s.text = find(&TEXT_SIZES, &v, s.text);
        }
        if let Some(v) = get("font") {
            s.font = v;
        }
        if let Some(v) = get("pornire") {
            s.start = find(&STARTS, &v, s.start);
        }
        if let Ok(b) = kf.boolean("lanruj", "o-pagina") {
            s.one_page = b;
        }
        if let Ok(n) = kf.integer("lanruj", "jurnal-text")
            && (70..=250).contains(&n)
        {
            s.diary_text = n as u32;
        }
        if let Ok(n) = kf.integer("lanruj", "mai-merita")
            && (2..=10).contains(&n)
        {
            s.worth = n as u32;
        }
        if let Some(v) = get("copii") {
            s.backup = find(&BACKUPS, &v, s.backup);
        }
        if let Some(v) = get("copii-dosar").filter(|v| !v.is_empty()) {
            s.backup_dir = Some(PathBuf::from(v));
        }
        if let Ok(n) = kf.integer("lanruj", "copii-pastrate")
            && (1..=100).contains(&n)
        {
            s.backup_keep = n as u32;
        }
        if let Ok(b) = kf.boolean("lanruj", "taste-vim") {
            s.vim = b;
        }
        if let Some(v) = get("incuietoare") {
            s.lock = find(&LOCKS, &v, s.lock);
        }
        if let Ok(b) = kf.boolean("lanruj", "incuie-la-ecran") {
            s.lock_on_screen = b;
        }
        if let Ok(b) = kf.boolean("lanruj", "tine-minte-parola") {
            s.remember = b;
        }
        s.updates = kf.boolean("lanruj", "versiuni-noi").ok();
        s.updates_checked = get("versiuni-verificate").unwrap_or_default();
        s.updates_skipped = get("versiune-amanata").unwrap_or_default();
        // Fără fișierul încuietorii, nu e nicio încuietoare (de exemplu după ce a fost șters).
        if s.lock != Lock::None && !lock_file().is_file() {
            s.lock = Lock::None;
        }
        s
    }

    pub fn save(&self) -> std::io::Result<()> {
        let kf = glib::KeyFile::new();
        kf.set_string("lanruj", "limba", key_of(&LANGS, self.lang));
        kf.set_string("lanruj", "hartie", key_of(&PAPERS, self.paper));
        kf.set_string("lanruj", "culoare", key_of(&COLORS, self.color));
        kf.set_string("lanruj", "noapte", key_of(&SCHEMES, self.scheme));
        kf.set_integer("lanruj", "ora-migrarii", self.evening_hour as i32);
        kf.set_boolean("lanruj", "migrare-automata", self.auto_migrate);
        kf.set_boolean("lanruj", "systray", self.tray);
        kf.set_boolean("lanruj", "bara-stransa", self.sidebar_compact);
        kf.set_string("lanruj", "text", key_of(&TEXT_SIZES, self.text));
        kf.set_string("lanruj", "font", &self.font);
        kf.set_string("lanruj", "pornire", key_of(&STARTS, self.start));
        kf.set_boolean("lanruj", "o-pagina", self.one_page);
        kf.set_integer("lanruj", "mai-merita", self.worth as i32);
        kf.set_integer("lanruj", "jurnal-text", self.diary_text as i32);
        kf.set_string("lanruj", "copii", key_of(&BACKUPS, self.backup));
        kf.set_string("lanruj", "copii-dosar", &self.backup_dir.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default());
        kf.set_integer("lanruj", "copii-pastrate", self.backup_keep as i32);
        kf.set_boolean("lanruj", "taste-vim", self.vim);
        kf.set_string("lanruj", "incuietoare", key_of(&LOCKS, self.lock));
        kf.set_boolean("lanruj", "incuie-la-ecran", self.lock_on_screen);
        kf.set_boolean("lanruj", "tine-minte-parola", self.remember);
        if let Some(b) = self.updates {
            kf.set_boolean("lanruj", "versiuni-noi", b);
            kf.set_string("lanruj", "versiuni-verificate", &self.updates_checked);
            kf.set_string("lanruj", "versiune-amanata", &self.updates_skipped);
        }
        let p = path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        kf.save_to_file(&p).map_err(std::io::Error::other)
    }

    /// Dosarul copiilor de siguranță: cel ales sau „Documente/Lanruj - copii”.
    pub fn backup_folder(&self) -> PathBuf {
        if let Some(d) = &self.backup_dir {
            return d.clone();
        }
        if let Some(d) = std::env::var_os("LANRUJ_DIR").filter(|d| !d.is_empty()) {
            return PathBuf::from(d).join(".copii");
        }
        let docs = glib::user_special_dir(glib::UserDirectory::Documents).unwrap_or_else(glib::home_dir);
        docs.join("Lanruj - copii")
    }

    pub fn lang(&self) -> Lang {
        self.lang.unwrap_or_else(Lang::from_env)
    }

    /// Clasele CSS ale ferestrei pentru hârtie: „hartie-puncte”, „culoare-cald”.
    pub fn css_classes(&self) -> [String; 2] {
        [format!("hartie-{}", key_of(&PAPERS, self.paper)), format!("culoare-{}", key_of(&COLORS, self.color))]
    }
}
