// SPDX-License-Identifier: GPL-3.0-or-later
//! Monitorizarea: câte un fișier pe lună, `monitorizare/2026-11.md`.
//!
//! ```text
//! # Noiembrie 2026
//!
//! ## Serviciu
//!
//! - 2 serviciu: predare la 8
//! - 3 ore suplimentare 08:00-12:00: inventar
//! - 5 rezervă
//! - 15-17 concediu
//!
//! ## Somn
//!
//! - 1 noapte 7:30
//! - 1 zi 0:45
//!
//! ## Activități
//!
//! Listă: cafea, flotări (număr), plank (timp), citit (timp, minute)
//! Listă (Sănătate): apă (pahar / pahare; x = cantitate necunoscută)
//!
//! - 1 cafea, flotări 30, citit 1h30, apă 6
//! - 2 plank 1:30, apă x
//! ```
//!
//! Fiecare filă de activități are rândul ei „Listă (nume)”; unitatea poate avea și singularul, iar „x” în loc de
//! cantitate e un marcaj, cu înțelesul din listă.
//! Zilele la rând cu același fel de serviciu se scriu ca interval. Secțiunile
//! necunoscute rămân neatinse. Citește și engleza (Work, Sleep, Activities).

use crate::journal::Journal;
use crate::lang::Lang;
use crate::search::fold;
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

/// Ce a fost într-o zi, la serviciu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    /// O zi de serviciu, de 24 de ore.
    Service,
    /// O zi de rezervă.
    Reserve,
    /// Concediu de odihnă.
    Leave,
}

impl Shift {
    pub const HOURS: u32 = 24;

    fn word(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Service, Lang::Ro) => "serviciu",
            (Self::Reserve, Lang::Ro) => "rezervă",
            (Self::Leave, Lang::Ro) => "concediu",
            (Self::Service, Lang::En) => "duty",
            (Self::Reserve, Lang::En) => "standby",
            (Self::Leave, Lang::En) => "leave",
        }
    }

    fn parse(w: &str) -> Option<Self> {
        match fold(w.trim()).as_str() {
            // „tură” și „tură extra” din fișierele vechi sunt zile de serviciu.
            "serviciu" | "duty" | "tura" | "shift" | "tura extra" | "extra" | "extra shift" => Some(Self::Service),
            "rezerva" | "standby" | "reserve" => Some(Self::Reserve),
            "concediu" | "co" | "leave" => Some(Self::Leave),
            _ => None,
        }
    }
}

/// Un interval de ore suplimentare, în minute de la miezul nopții (sfârșitul poate trece de miezul nopții).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn minutes(&self) -> u32 {
        if self.end > self.start { self.end - self.start } else { self.end + 24 * 60 - self.start }
    }

    pub fn text(&self) -> String {
        format!("{}-{}", clock(self.start), clock(self.end))
    }

    pub fn parse(s: &str) -> Option<Self> {
        let (a, b) = s.trim().split_once('-')?;
        Some(Self { start: parse_clock(a)?, end: parse_clock(b)? })
    }
}

/// „08:00”.
pub(crate) fn clock(m: u32) -> String {
    format!("{:02}:{:02}", m / 60 % 24, m % 60)
}

/// „8”, „8:30”, „08.30”, „8h30” → minute de la miezul nopții.
pub(crate) fn parse_clock(s: &str) -> Option<u32> {
    let s = s.trim().replace(['.', 'h', 'H'], ":");
    let (h, m) = s.split_once(':').unwrap_or((&s, "0"));
    let (h, m): (u32, u32) = (h.trim().parse().ok()?, if m.trim().is_empty() { 0 } else { m.trim().parse().ok()? });
    (h <= 24 && m < 60).then_some(h * 60 + m)
}

/// O durată: „7:30”, „7h30”, „7,5”, „7.5”, „7” (ore), „45m” (minute) → minute.
pub fn parse_duration(s: &str) -> Option<u32> {
    let s = s.trim().to_lowercase().replace(' ', "");
    if s.is_empty() {
        return None;
    }
    if let Some(m) = s.strip_suffix("min").or_else(|| s.strip_suffix('m')) {
        return m.parse::<u32>().ok().filter(|m| *m <= 24 * 60);
    }
    let s = s.trim_end_matches(['h', 'o']);
    if let Some((h, m)) = s.split_once(':').or_else(|| s.split_once('h')) {
        let (h, m): (u32, u32) = (h.parse().ok()?, if m.is_empty() { 0 } else { m.parse().ok()? });
        return (h <= 24 && m < 60).then_some(h * 60 + m);
    }
    let f: f64 = s.replace(',', ".").parse().ok()?;
    (0.0..=24.0).contains(&f).then(|| (f * 60.0).round() as u32)
}

/// „7:30”.
pub fn duration(m: u32) -> String {
    format!("{}:{:02}", m / 60, m % 60)
}

/// Ore suplimentare: intervalul și o notă (poate fi goală).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overtime {
    pub span: Span,
    pub note: String,
}

/// Cum se măsoară o activitate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Measure {
    /// Făcută sau nu.
    #[default]
    Check,
    Number,
    /// Cu timp, pentru durate scurte (plank): un număr simplu înseamnă secunde, „1:30” = un minut și jumătate.
    Seconds,
    /// Cu timp, pentru durate lungi (citit): un număr simplu înseamnă minute, „1:30” = o oră și jumătate.
    Minutes,
}

/// O activitate urmărită.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    pub name: String,
    pub measure: Measure,
    /// Unitatea, la plural („pahare”) și, opțional, la singular („pahar”); doar la cele cu număr.
    pub unit: Option<String>,
    pub one: Option<String>,
    /// Ce înseamnă „x” în loc de cantitate („prea mult”).
    pub mark: Option<String>,
    /// Fila în care stă; `None` = doar în „Toate”.
    pub group: Option<String>,
}

/// Ce s-a notat într-o zi la o activitate: cantitatea (bifa = 1, timpul în secunde) sau marcajul „x”.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Amount(u32),
    X,
}

/// Totalul unei activități: zilele cu o cantitate, zilele cu „x” și suma cantităților.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Count {
    pub activity: Activity,
    pub days: u32,
    pub marks: u32,
    pub sum: u32,
}

/// Un timp, în secunde: „1:30”, „1:02:00”, „90s”, „2m”, „1h30”, „1 h 30 min” sau un număr simplu.
/// `minutes`: numărul simplu e în minute, iar „1:30” înseamnă ore și minute; altfel secunde, respectiv minute și secunde.
pub(crate) fn parse_time(s: &str, minutes: bool) -> Option<u32> {
    let s = s.trim().to_lowercase().replace(' ', "");
    if s.is_empty() {
        return None;
    }
    let total = |h: u32, m: u32, sec: u32| h.checked_mul(3600)?.checked_add(m.checked_mul(60)?)?.checked_add(sec);
    if s.contains(':') {
        let parts: Vec<u32> = s.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
        return match parts.as_slice() {
            [h, m] if minutes && *m < 60 => total(*h, *m, 0),
            [m, sec] if !minutes && *sec < 60 => total(0, *m, *sec),
            [h, m, sec] if *m < 60 && *sec < 60 => total(*h, *m, *sec),
            _ => None,
        };
    }
    // Bucăți „număr + literă”; numărul fără literă de la sfârșit e în unitatea următoare („1h30” = 30 de minute).
    let (mut rest, mut sum, mut next) = (s.as_str(), 0u32, if minutes { 60 } else { 1 });
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let n: u32 = rest[..digits].parse().ok()?;
        rest = &rest[digits..];
        let letters = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
        let size = match &rest[..letters] {
            "h" => 3600,
            "m" | "min" => 60,
            "s" | "sec" => 1,
            "" => next,
            _ => return None,
        };
        rest = &rest[letters..];
        next = if size == 3600 { 60 } else { 1 };
        sum = sum.checked_add(n.checked_mul(size)?)?;
    }
    Some(sum)
}

/// Secunde → „1:30” sau „1:02:00”.
pub(crate) fn seconds_text(s: u32) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Secunde → „1 h 30 min”, „44 min”, „2 h”.
pub(crate) fn minutes_text(s: u32) -> String {
    let parts: Vec<String> = [(s / 3600, "h"), (s / 60 % 60, "min"), (s % 60, "s")].iter().filter(|(n, _)| *n > 0).map(|(n, u)| format!("{n} {u}")).collect();
    if parts.is_empty() { "0 min".into() } else { parts.join(" ") }
}

/// Secunde → „1h30”, „44m”, „90s”: la fel de limpede oricum s-ar măsura activitatea.
fn clear_time(s: u32) -> String {
    match (s / 3600, s / 60 % 60, s % 60) {
        (h, 0, 0) if h > 0 => format!("{h}h"),
        (0, m, 0) => format!("{m}m"),
        (h, m, 0) => format!("{h}h{m:02}"),
        _ => format!("{s}s"),
    }
}

/// Împarte la virgulele din afara parantezelor.
fn split_list(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth <= 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// „Listă: …” sau „Listă (Sănătate): …” → fila și activitățile.
fn list_line(line: &str) -> Option<(Option<String>, &str)> {
    let rest = ["Listă", "Lista", "List"].iter().find_map(|p| line.strip_prefix(p))?.trim_start();
    if let Some(r) = rest.strip_prefix('(') {
        let (group, r) = r.split_once(')')?;
        let group = group.trim();
        return Some(((!group.is_empty()).then(|| group.to_string()), r.trim_start().strip_prefix(':')?));
    }
    Some((None, rest.strip_prefix(':')?))
}

impl Activity {
    pub fn check(name: &str) -> Self {
        Self { name: name.to_string(), ..Default::default() }
    }

    pub fn timed(&self) -> bool {
        matches!(self.measure, Measure::Seconds | Measure::Minutes)
    }

    pub fn counted(&self) -> bool {
        self.measure != Measure::Check
    }

    /// Cantitatea, ca text: „30”, „1:30”, „1 h 30 min”.
    pub fn amount_text(&self, n: u32) -> String {
        match self.measure {
            Measure::Seconds => seconds_text(n),
            Measure::Minutes => minutes_text(n),
            _ => n.to_string(),
        }
    }

    /// Valoarea unei zile, ca text: cantitatea sau „x”.
    pub fn value_text(&self, v: Value) -> String {
        match v {
            Value::Amount(n) => self.amount_text(n),
            Value::X => "x".into(),
        }
    }

    /// Ce s-a scris într-o zi: „30”, „1:30”, „x”.
    pub fn parse_value(&self, s: &str) -> Option<Value> {
        let s = s.trim();
        if self.counted() && matches!(s, "x" | "X" | "×") {
            return Some(Value::X);
        }
        match self.measure {
            Measure::Seconds => parse_time(s, false),
            Measure::Minutes => parse_time(s, true),
            _ => s.parse().ok(),
        }
        .map(Value::Amount)
    }

    /// Valoarea, când felul activității se schimbă de la `from` la al ei: ce mai are înțeles se păstrează.
    fn convert(&self, from: Measure, v: Value) -> Value {
        use Measure::*;
        let n = match v {
            _ if self.measure == Check => return Value::Amount(1),
            // O bifă nu are cantitate: devine „x”.
            _ if from == Check => return Value::X,
            Value::X => return Value::X,
            Value::Amount(n) => n,
        };
        Value::Amount(match (from, self.measure) {
            (Number, Minutes) => n.saturating_mul(60),
            (Minutes, Number) => n.div_ceil(60),
            _ => n,
        })
    }

    /// „cafea”, „flotări (număr)”, „apă (pahar / pahare; x = necunoscut)”, „citit (timp, minute)”.
    fn parse(s: &str, group: Option<&str>) -> Option<Self> {
        let (name, rest) = s.split_once('(').unwrap_or((s, ""));
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let mut a = Self { name: name.to_string(), group: group.map(str::to_string), ..Default::default() };
        if !s.contains('(') {
            return Some(a);
        }
        a.measure = Measure::Number;
        for part in rest.trim().trim_end_matches(')').split(';').map(str::trim) {
            if let Some((_, m)) = part.split_once('=').filter(|(x, _)| x.trim().eq_ignore_ascii_case("x")) {
                a.mark = Some(m.trim().to_string()).filter(|m| !m.is_empty());
                continue;
            }
            match fold(part).replace(' ', "").as_str() {
                "timp" | "time" => a.measure = Measure::Seconds,
                "timp,minute" | "time,minutes" => a.measure = Measure::Minutes,
                "numar" | "number" | "" => {}
                _ => match part.split_once(" / ") {
                    Some((one, many)) => (a.one, a.unit) = (Some(one.trim().to_string()), Some(many.trim().to_string())),
                    None => a.unit = Some(part.to_string()),
                },
            }
        }
        Some(a)
    }

    fn text(&self, lang: Lang) -> String {
        let ro = lang == Lang::Ro;
        let mut spec = match (self.measure, &self.unit, &self.one) {
            (Measure::Check, ..) => return self.name.clone(),
            (Measure::Seconds, ..) => (if ro { "timp" } else { "time" }).to_string(),
            (Measure::Minutes, ..) => (if ro { "timp, minute" } else { "time, minutes" }).to_string(),
            (_, Some(u), Some(one)) => format!("{one} / {u}"),
            (_, Some(u), None) => u.clone(),
            (_, None, _) => (if ro { "număr" } else { "number" }).to_string(),
        };
        if let Some(m) = &self.mark {
            spec.push_str(&format!("; x = {m}"));
        }
        format!("{} ({spec})", self.name)
    }
}

/// Pune elementul de la `from` pe locul celui de la `to`.
fn place<T>(v: &mut Vec<T>, from: usize, to: usize) {
    let x = v.remove(from);
    v.insert(to, x);
}

/// Pentru ce luni e o schimbare a listei de activități.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Luna aceasta și următoarele.
    Onward,
    /// Doar luna aceasta.
    Month,
    /// Toate lunile, și cele trecute.
    All,
    /// Luna aceasta și cele de după ea în care nu s-a notat încă nimic.
    Unstarted,
}

/// Ce s-a întâmplat la serviciu într-o zi, pentru celelalte pagini (zi, săptămână, lună).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkOnDay {
    Day(Shift, String),
    Overtime(Span, String),
}

/// Somnul unei zile, în minute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sleep {
    pub night: Option<u32>,
    pub day: Option<u32>,
}

/// Luna de monitorizare.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracking {
    pub work: BTreeMap<u32, Shift>,
    /// Notele zilelor de serviciu, rezervă sau concediu.
    pub work_notes: BTreeMap<u32, String>,
    pub overtime: BTreeMap<u32, Vec<Overtime>>,
    pub sleep: BTreeMap<u32, Sleep>,
    /// Activitățile urmărite, în ordinea lor.
    pub activities: Vec<Activity>,
    /// Filele de activități, în ordinea lor.
    pub groups: Vec<String>,
    /// Luna are lista ei, chiar dacă e goală (altfel o ia pe cea dinainte).
    pub listed: bool,
    /// Ce s-a notat în fiecare zi la fiecare activitate.
    pub done: BTreeMap<u32, BTreeMap<String, Value>>,
    /// Alte secțiuni, ca text, ca să nu se piardă la scriere.
    pub other: Vec<String>,
}

/// Totalurile serviciului.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub shifts: u32,
    pub reserve: u32,
    pub leave: u32,
    /// Minute suplimentare.
    pub overtime: u32,
}

impl Totals {
    /// Minutele lucrate: turele și orele suplimentare.
    pub fn worked(&self) -> u32 {
        self.shifts * Shift::HOURS * 60 + self.overtime
    }
}

#[derive(PartialEq)]
enum Sec {
    None,
    Work,
    Sleep,
    Activities,
    Other,
}

fn section(h: &str) -> Sec {
    match fold(h.trim()).as_str() {
        "serviciu" | "work" => Sec::Work,
        "somn" | "sleep" => Sec::Sleep,
        "activitati" | "activities" => Sec::Activities,
        _ => Sec::Other,
    }
}

/// „15-17” → (15, 17); „3” → (3, 3).
fn days(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    let (a, b): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
    let (a, b) = (a.min(b), a.max(b).min(31));
    (a >= 1).then_some((a, b))
}

impl Tracking {
    pub fn parse(text: &str) -> Self {
        let mut t = Self::default();
        let mut sec = Sec::None;
        for line in text.lines() {
            if line.starts_with("# ") {
                continue;
            }
            if let Some(h) = line.strip_prefix("## ") {
                sec = section(h);
                if sec == Sec::Other {
                    t.other.push(line.to_string());
                }
                continue;
            }
            let item = line.trim().strip_prefix("- ");
            match sec {
                Sec::Work => {
                    let Some(rest) = item else { continue };
                    let (d, word) = rest.split_once(' ').unwrap_or((rest, ""));
                    // Nota stă după „: ” (orele „08:00” nu au spațiu după două puncte).
                    let (word, note) = word.split_once(": ").map(|(w, n)| (w, n.trim().to_string())).unwrap_or((word, String::new()));
                    let f = fold(word);
                    if let Some(span) = f.strip_prefix("ore suplimentare ").or_else(|| f.strip_prefix("overtime ")).and_then(Span::parse) {
                        if let Some((a, _)) = days(d) {
                            t.overtime.entry(a).or_default().push(Overtime { span, note });
                        }
                    } else if let (Some((a, b)), Some(k)) = (days(d), Shift::parse(word)) {
                        for n in a..=b {
                            t.work.insert(n, k);
                            if !note.is_empty() {
                                t.work_notes.insert(n, note.clone());
                            }
                        }
                    }
                }
                Sec::Sleep => {
                    let Some(rest) = item else { continue };
                    let mut w = rest.split_whitespace();
                    let (Some(d), Some(kind), Some(v)) = (w.next().and_then(|d| d.parse::<u32>().ok()), w.next(), w.next()) else { continue };
                    let Some(min) = parse_duration(v) else { continue };
                    let e = t.sleep.entry(d).or_default();
                    match fold(kind).as_str() {
                        "noapte" | "night" => e.night = Some(min),
                        "zi" | "day" => e.day = Some(min),
                        _ => {}
                    }
                }
                Sec::Activities => {
                    if let Some((group, list)) = list_line(line) {
                        t.listed = true;
                        if let Some(g) = &group {
                            t.add_group(g);
                        }
                        t.activities.extend(split_list(list).into_iter().filter_map(|a| Activity::parse(a, group.as_deref())));
                    } else if let Some(rest) = item {
                        let (d, names) = rest.split_once(' ').unwrap_or((rest, ""));
                        let Ok(d) = d.parse::<u32>() else { continue };
                        for a in names.split(',').map(str::trim).filter(|a| !a.is_empty()) {
                            let (name, v) = t.read_done(a);
                            if !t.activities.iter().any(|x| x.name == name) {
                                t.activities.push(Activity::check(&name));
                            }
                            t.done.entry(d).or_default().insert(name, v);
                        }
                    }
                }
                Sec::Other => t.other.push(line.to_string()),
                Sec::None => {}
            }
        }
        while t.other.last().is_some_and(|l| l.trim().is_empty()) {
            t.other.pop();
        }
        t.arrange();
        t
    }

    /// „flotări 30”, „plank 1:30”, „apă x” sau doar numele.
    fn read_done(&self, a: &str) -> (String, Value) {
        let whole = (a.to_string(), Value::Amount(1));
        if self.activities.iter().any(|x| x.name == a) {
            return whole;
        }
        let Some((name, v)) = a.rsplit_once(' ').map(|(n, v)| (n.trim(), v)) else { return whole };
        let value = match self.activities.iter().find(|x| x.name == name) {
            Some(x) => x.parse_value(v),
            // O activitate care nu e în listă: se citește doar un număr sau un timp.
            None => v.parse().ok().or_else(|| v.contains(':').then(|| parse_time(v, false)).flatten()).map(Value::Amount),
        };
        value.map(|v| (name.to_string(), v)).unwrap_or(whole)
    }

    /// Activitățile stau în ordinea filelor: întâi cele fără filă.
    fn arrange(&mut self) {
        let groups = &self.groups;
        self.activities.sort_by_key(|a| a.group.as_ref().and_then(|g| groups.iter().position(|x| x == g)).map_or(0, |i| i + 1));
    }

    fn position(&self, name: &str) -> Option<usize> {
        self.activities.iter().position(|a| a.name == name)
    }

    pub fn has_activity(&self, name: &str) -> bool {
        self.activities.iter().any(|a| a.name.to_lowercase() == name.to_lowercase())
    }

    /// Adaugă o activitate, dacă nu există deja.
    pub fn add_activity(&mut self, a: Activity) {
        if self.has_activity(&a.name) {
            return;
        }
        if let Some(g) = &a.group {
            self.add_group(g);
        }
        self.listed = true;
        self.activities.push(a);
        self.arrange();
    }

    /// Scoate activitatea, cu tot ce s-a notat la ea.
    pub fn remove_activity(&mut self, name: &str) {
        self.listed = true;
        self.activities.retain(|a| a.name != name);
        for day in self.done.values_mut() {
            day.remove(name);
        }
        self.done.retain(|_, day| !day.is_empty());
    }

    /// Schimbă activitatea `old`; valorile notate se păstrează.
    pub fn edit_activity(&mut self, old: &str, new: &Activity) {
        let Some(i) = self.position(old) else { return };
        // Numele nou e deja al altei activități: nu se amestecă.
        if self.activities.iter().enumerate().any(|(k, a)| k != i && a.name.to_lowercase() == new.name.to_lowercase()) {
            return;
        }
        let from = self.activities[i].measure;
        for day in self.done.values_mut() {
            if let Some(v) = day.remove(old) {
                day.insert(new.name.clone(), if from == new.measure { v } else { new.convert(from, v) });
            }
        }
        if let Some(g) = &new.group {
            self.add_group(g);
        }
        self.activities[i] = new.clone();
        self.arrange();
    }

    /// Pune activitatea pe locul alteia (și în fila ei).
    pub fn place_activity(&mut self, name: &str, target: &str) {
        let (Some(from), Some(to)) = (self.position(name), self.position(target)) else { return };
        self.activities[from].group = self.activities[to].group.clone();
        place(&mut self.activities, from, to);
        self.arrange();
    }

    /// Mută activitatea în altă filă (`None` = fără filă).
    pub fn set_group(&mut self, name: &str, group: Option<&str>) {
        if let Some(i) = self.position(name) {
            self.activities[i].group = group.map(str::to_string);
            self.arrange();
        }
    }

    pub fn add_group(&mut self, name: &str) {
        if !self.groups.iter().any(|g| g == name) {
            self.groups.push(name.to_string());
            self.listed = true;
        }
    }

    pub fn rename_group(&mut self, old: &str, new: &str) {
        let Some(i) = self.groups.iter().position(|g| g == old) else { return };
        if self.groups.iter().any(|g| g == new) {
            self.groups.remove(i);
        } else {
            self.groups[i] = new.to_string();
        }
        for a in self.activities.iter_mut().filter(|a| a.group.as_deref() == Some(old)) {
            a.group = Some(new.to_string());
        }
        self.arrange();
    }

    /// Pune fila pe locul alteia.
    pub fn place_group(&mut self, name: &str, target: &str) {
        let at = |n: &str| self.groups.iter().position(|g| g == n);
        let (Some(from), Some(to)) = (at(name), at(target)) else { return };
        place(&mut self.groups, from, to);
        self.arrange();
    }

    /// Scoate fila; activitățile ei rămân, fără filă.
    pub fn remove_group(&mut self, name: &str) {
        self.groups.retain(|g| g != name);
        for a in self.activities.iter_mut().filter(|a| a.group.as_deref() == Some(name)) {
            a.group = None;
        }
        self.arrange();
    }

    fn has_list(&self) -> bool {
        self.listed || !self.activities.is_empty()
    }

    pub fn to_markdown(&self, year: i32, month: u32, lang: Lang) -> String {
        let ro = lang == Lang::Ro;
        let mut out = format!("# {}\n", lang.month_title(year, month));
        // Serviciul: zilele (cu intervale) și orele suplimentare, în ordinea zilelor.
        if !self.work.is_empty() || !self.overtime.is_empty() {
            out.push_str(if ro { "\n## Serviciu\n\n" } else { "\n## Work\n\n" });
            let mut lines: Vec<(u32, String)> = Vec::new();
            let ds: Vec<u32> = self.work.keys().copied().collect();
            let note = |d: &u32| self.work_notes.get(d).map_or("", String::as_str);
            let mut i = 0;
            while i < ds.len() {
                let k = self.work[&ds[i]];
                let mut j = i;
                // Doar zilele fără notă se strâng într-un interval.
                while j + 1 < ds.len() && ds[j + 1] == ds[j] + 1 && self.work[&ds[j + 1]] == k && note(&ds[j]).is_empty() && note(&ds[j + 1]).is_empty() {
                    j += 1;
                }
                let d = if j > i { format!("{}-{}", ds[i], ds[j]) } else { ds[i].to_string() };
                let n = note(&ds[i]);
                let n = if n.is_empty() { String::new() } else { format!(": {n}") };
                lines.push((ds[i], format!("- {d} {}{n}\n", k.word(lang))));
                i = j + 1;
            }
            for (d, list) in &self.overtime {
                for o in list {
                    let n = if o.note.is_empty() { String::new() } else { format!(": {}", o.note) };
                    lines.push((*d, format!("- {d} {} {}{n}\n", if ro { "ore suplimentare" } else { "overtime" }, o.span.text())));
                }
            }
            lines.sort_by_key(|(d, _)| *d);
            for (_, l) in lines {
                out.push_str(&l);
            }
        }
        if self.sleep.values().any(|s| s.night.is_some() || s.day.is_some()) {
            out.push_str(if ro { "\n## Somn\n\n" } else { "\n## Sleep\n\n" });
            for (d, s) in &self.sleep {
                if let Some(n) = s.night {
                    out.push_str(&format!("- {d} {} {}\n", if ro { "noapte" } else { "night" }, duration(n)));
                }
                if let Some(z) = s.day {
                    out.push_str(&format!("- {d} {} {}\n", if ro { "zi" } else { "day" }, duration(z)));
                }
            }
        }
        if self.has_list() {
            out.push_str(if ro { "\n## Activități\n\n" } else { "\n## Activities\n\n" });
            let word = if ro { "Listă" } else { "List" };
            for g in std::iter::once(None).chain(self.groups.iter().map(Some)) {
                let list: Vec<String> = self.activities.iter().filter(|a| a.group.as_ref() == g).map(|a| a.text(lang)).collect();
                let head = match g {
                    // Rândul fără filă lipsește doar când toate activitățile sunt în file.
                    None if list.is_empty() && !self.groups.is_empty() => continue,
                    None => format!("{word}:"),
                    Some(g) => format!("{word} ({g}):"),
                };
                out.push_str(format!("{head} {}", list.join(", ")).trim_end());
                out.push('\n');
            }
            let rows: Vec<String> = self
                .done
                .iter()
                .filter_map(|(d, s)| {
                    // În ordinea listei; cele cu număr îl au după nume. Timpul în minute se scrie „1h30”, ca să fie limpede.
                    let names: Vec<String> = self
                        .activities
                        .iter()
                        .filter_map(|a| s.get(&a.name).filter(|v| **v != Value::Amount(0)).map(|v| (a, *v)))
                        .map(|(a, v)| match (a.measure, v) {
                            (Measure::Check, _) => a.name.clone(),
                            (Measure::Minutes, Value::Amount(n)) => format!("{} {}", a.name, clear_time(n)),
                            _ => format!("{} {}", a.name, a.value_text(v)),
                        })
                        .collect();
                    (!names.is_empty()).then(|| format!("- {d} {}\n", names.join(", ")))
                })
                .collect();
            if !rows.is_empty() {
                out.push('\n');
                out.push_str(&rows.concat());
            }
        }
        if !self.other.is_empty() {
            out.push('\n');
            out.push_str(&self.other.join("\n"));
            out.push('\n');
        }
        out
    }

    pub fn totals(&self) -> Totals {
        let mut t = Totals::default();
        for k in self.work.values() {
            match k {
                Shift::Service => t.shifts += 1,
                Shift::Reserve => t.reserve += 1,
                Shift::Leave => t.leave += 1,
            }
        }
        t.overtime = self.overtime.values().flatten().map(|o| o.span.minutes()).sum();
        t
    }

    /// Media somnului (noaptea, ziua), în minute, din zilele trecute.
    pub fn sleep_average(&self) -> (Option<u32>, Option<u32>) {
        let avg = |v: Vec<u32>| (!v.is_empty()).then(|| v.iter().sum::<u32>() / v.len() as u32);
        (avg(self.sleep.values().filter_map(|s| s.night).collect()), avg(self.sleep.values().filter_map(|s| s.day).collect()))
    }

    /// Cât s-a dormit în toată luna (noaptea, ziua), în minute.
    pub fn sleep_total(&self) -> (u32, u32) {
        (self.sleep.values().filter_map(|s| s.night).sum(), self.sleep.values().filter_map(|s| s.day).sum())
    }

    /// Totalurile activităților, în ordinea lor.
    pub fn activity_counts(&self) -> Vec<Count> {
        self.activities
            .iter()
            .map(|a| {
                let mut c = Count { activity: a.clone(), days: 0, marks: 0, sum: 0 };
                for v in self.done.values().filter_map(|s| s.get(&a.name)) {
                    match v {
                        Value::X => c.marks += 1,
                        Value::Amount(0) => {}
                        Value::Amount(n) => {
                            c.days += 1;
                            c.sum = c.sum.saturating_add(*n);
                        }
                    }
                }
                c
            })
            .collect()
    }

    /// Toate notele lunii, pe zile: (ziua, ce a fost, nota).
    pub fn work_notes_list(&self) -> Vec<(u32, WorkOnDay)> {
        let mut out: Vec<(u32, WorkOnDay)> = Vec::new();
        for (d, n) in &self.work_notes {
            if let Some(k) = self.work.get(d) {
                out.push((*d, WorkOnDay::Day(*k, n.clone())));
            }
        }
        for (d, list) in &self.overtime {
            for o in list.iter().filter(|o| !o.note.is_empty()) {
                out.push((*d, WorkOnDay::Overtime(o.span, o.note.clone())));
            }
        }
        out.sort_by_key(|(d, _)| *d);
        out
    }

    /// Ce s-a întâmplat la serviciu în ziua `day`: ziua (cu nota) și orele suplimentare.
    pub fn work_on(&self, day: u32) -> Vec<WorkOnDay> {
        let mut out = Vec::new();
        if let Some(k) = self.work.get(&day) {
            out.push(WorkOnDay::Day(*k, self.work_notes.get(&day).cloned().unwrap_or_default()));
        }
        for o in self.overtime.get(&day).into_iter().flatten() {
            out.push(WorkOnDay::Overtime(o.span, o.note.clone()));
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.work.is_empty() && self.overtime.is_empty() && self.sleep.is_empty() && !self.has_list() && self.other.is_empty()
    }
}

impl Journal {
    pub fn tracking_path(&self, year: i32, month: u32) -> PathBuf {
        self.root().join("monitorizare").join(format!("{year:04}-{month:02}.md"))
    }

    /// Luna; dacă nu are încă listă de activități, o ia de la cea mai apropiată lună dinainte.
    pub fn load_tracking(&self, year: i32, month: u32) -> io::Result<Tracking> {
        let mut t = self.read_tracking(year, month)?;
        if !t.has_list() {
            let mut idx = year * 12 + month as i32 - 1;
            for _ in 0..24 {
                idx -= 1;
                let prev = self.read_tracking(idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32)?;
                if prev.has_list() {
                    (t.activities, t.groups) = (prev.activities, prev.groups);
                    break;
                }
            }
        }
        Ok(t)
    }

    fn read_tracking(&self, year: i32, month: u32) -> io::Result<Tracking> {
        match self.read_text(&self.tracking_path(year, month)) {
            Ok(t) => Ok(Tracking::parse(&t)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Tracking::default()),
            Err(e) => Err(e),
        }
    }

    /// Schimbă luna lui `date` cu `f` și o salvează (o lună goală nu lasă fișier).
    pub fn update_tracking(&self, year: i32, month: u32, lang: Lang, f: impl FnOnce(&mut Tracking)) -> io::Result<Tracking> {
        let mut t = self.load_tracking(year, month)?;
        f(&mut t);
        let path = self.tracking_path(year, month);
        if t.is_empty() {
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
        } else {
            self.write_text(&path, &t.to_markdown(year, month, lang))?;
        }
        Ok(t)
    }

    /// Schimbă lista de activități în lunile din `scope`. Lunile fără listă proprie o iau pe cea dinainte, deci se schimbă singure.
    pub fn update_activities(&self, year: i32, month: u32, scope: Scope, lang: Lang, f: impl Fn(&mut Tracking)) -> io::Result<()> {
        if scope == Scope::Month {
            // Luna următoare păstrează lista de până acum.
            let (y, m) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
            let mut next = self.read_tracking(y, m)?;
            if !next.has_list() {
                let now = self.load_tracking(year, month)?;
                (next.activities, next.groups) = (now.activities, now.groups);
                if next.has_list() {
                    self.write_text(&self.tracking_path(y, m), &next.to_markdown(y, m, lang))?;
                }
            }
        }
        self.update_tracking(year, month, lang, &f)?;
        for (y, m) in self.tracking_months() {
            let later = (y, m) > (year, month);
            let mut t = self.read_tracking(y, m)?;
            let wanted = match scope {
                Scope::Month => false,
                Scope::Onward => later,
                Scope::All => (y, m) != (year, month),
                Scope::Unstarted => later && t.done.is_empty(),
            };
            if !wanted || !t.has_list() {
                continue;
            }
            let old = t.clone();
            f(&mut t);
            if t != old {
                self.write_text(&self.tracking_path(y, m), &t.to_markdown(y, m, lang))?;
            }
        }
        Ok(())
    }

    /// Schimbă ziua `date` la serviciu (cu `None` o face liberă, fără notă).
    #[cfg(test)]
    fn set_shift(&self, date: NaiveDate, kind: Option<Shift>, lang: Lang) -> io::Result<Tracking> {
        self.update_tracking(date.year(), date.month(), lang, |t| match kind {
            Some(k) => {
                t.work.insert(date.day(), k);
            }
            None => {
                t.work.remove(&date.day());
                t.work_notes.remove(&date.day());
            }
        })
    }

    /// Ce s-a întâmplat la serviciu în ziua `date` (pentru pagina zilei, a săptămânii și a lunii).
    pub fn work_on(&self, date: NaiveDate) -> Vec<WorkOnDay> {
        self.read_tracking(date.year(), date.month()).map(|t| t.work_on(date.day())).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LUNA: &str = "# Noiembrie 2026\n\n## Serviciu\n\n- 2 serviciu: predare la 8\n- 3 ore suplimentare 08:00-12:00: inventar\n- 5 rezervă\n- 15-17 concediu\n- 18 serviciu\n- 18 ore suplimentare 22:00-02:00\n\n## Somn\n\n- 1 noapte 7:30\n- 1 zi 0:45\n- 2 noapte 6:30\n\n## Activități\n\nListă: cafea, citit, flotări (număr), apă (pahare)\n\n- 1 cafea, citit, flotări 30, apă 6\n- 2 cafea, apă 4\n\n## Note\n\nceva\n";

    #[test]
    fn citire_si_scriere() {
        let t = Tracking::parse(LUNA);
        assert_eq!(t.totals(), Totals { shifts: 2, reserve: 1, leave: 3, overtime: 8 * 60 });
        assert_eq!(t.totals().worked(), 56 * 60);
        assert_eq!(t.work_notes[&2], "predare la 8");
        assert_eq!(t.overtime[&3][0].note, "inventar");
        assert_eq!(t.sleep[&1], Sleep { night: Some(450), day: Some(45) });
        assert_eq!(t.sleep_average(), (Some(420), Some(45)));
        let c = t.activity_counts();
        assert_eq!((c[0].days, c[2].days, c[2].sum, c[3].sum), (2, 1, 30, 10), "cafea 2 zile; flotări o zi, 30; apă 10 pahare");
        assert_eq!(c[3].activity.unit.as_deref(), Some("pahare"));
        assert_eq!(t.to_markdown(2026, 11, Lang::Ro), LUNA, "se scrie înapoi la fel");
        assert_eq!(t.work_on(3), vec![WorkOnDay::Overtime(Span { start: 480, end: 720 }, "inventar".into())]);
        assert_eq!(t.work_on(2), vec![WorkOnDay::Day(Shift::Service, "predare la 8".into())]);
        // Fișierele vechi: „tură” și „tură extra” sunt zile de serviciu.
        let old = Tracking::parse("## Serviciu\n\n- 11 tură\n- 12 tură extra\n");
        assert_eq!((old.work[&11], old.work[&12]), (Shift::Service, Shift::Service));
        // Engleza.
        let en = Tracking::parse("# November 2026\n\n## Work\n\n- 2 duty\n- 3 overtime 8-12\n- 4 standby\n\n## Sleep\n\n- 1 night 7.5\n\n## Activities\n\nList: coffee, push-ups (number)\n\n- 1 coffee, push-ups 20\n");
        assert_eq!(en.totals(), Totals { shifts: 1, reserve: 1, leave: 0, overtime: 240 });
        assert_eq!(en.sleep[&1].night, Some(450));
        assert_eq!(en.activity_counts()[1].sum, 20);
        // Activitate cu timp: plank.
        let pl = Tracking::parse("## Activități\n\nListă: plank (timp)\n\n- 1 plank 1:30\n- 2 plank 2:00\n");
        assert!(pl.activities[0].timed());
        assert_eq!(pl.activity_counts()[0].sum, 210);
        assert!(pl.to_markdown(2026, 11, Lang::Ro).contains("Listă: plank (timp)\n\n- 1 plank 1:30\n- 2 plank 2:00\n"));
        assert_eq!(t.work_notes_list().len(), 2, "nota serviciului din 2 și a orelor din 3");
    }

    #[test]
    fn durate() {
        for (s, m) in [("7:30", 450), ("7h30", 450), ("7,5", 450), ("7.5", 450), ("7", 420), ("45m", 45), ("0:45", 45), ("8h", 480)] {
            assert_eq!(parse_duration(s), Some(m), "{s}");
        }
        assert_eq!(parse_duration("abc"), None);
        assert_eq!(Span::parse("08:00-12:00").unwrap().minutes(), 240);
        assert_eq!(Span::parse("22-2").unwrap().minutes(), 240);
        for (s, sec) in [("1:30", 90), ("90s", 90), ("2m", 120), ("1h", 3600), ("1h30", 5400), ("1:02:00", 3720), ("45", 45), ("1 min 30 s", 90)] {
            assert_eq!(parse_time(s, false), Some(sec), "{s}");
        }
        for (s, min) in [("44", 44), ("1:30", 90), ("1h30", 90), ("2h", 120), ("44m", 44), ("1 h 30 min", 90), ("12 h", 720)] {
            assert_eq!(parse_time(s, true), Some(min * 60), "{s}");
        }
        for s in ["", "abc", "1:75", "h", "5x", "99999999999", "99999999h"] {
            assert_eq!((parse_time(s, true), parse_time(s, false)), (None, None), "{s}");
        }
        // Ce se arată într-o căsuță se citește înapoi la fel.
        for n in [1, 59, 60, 90, 2640, 3600, 5400, 45000, 3661] {
            assert_eq!(parse_time(&minutes_text(n), true), Some(n));
            assert_eq!(parse_time(&clear_time(n), true), Some(n));
            assert_eq!(parse_time(&seconds_text(n), false), Some(n));
        }
        assert_eq!((seconds_text(90), seconds_text(3720)), ("1:30".into(), "1:02:00".into()));
    }

    #[test]
    fn lista_trece_in_luna_urmatoare_si_fisier_sters() {
        let root = std::env::temp_dir().join(format!("lanruj-monitor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let j = Journal::new(&root);
        j.update_tracking(2026, 11, Lang::Ro, |t| t.activities = vec![Activity::check("cafea"), Activity { name: "apă".into(), measure: Measure::Number, unit: Some("pahare".into()), ..Default::default() }]).unwrap();
        let dec = j.load_tracking(2026, 12).unwrap().activities;
        assert_eq!(dec.len(), 2, "decembrie primește lista din noiembrie");
        assert_eq!(dec[1].unit.as_deref(), Some("pahare"));
        let d = NaiveDate::from_ymd_opt(2026, 10, 2).unwrap();
        j.set_shift(d, Some(Shift::Service), Lang::Ro).unwrap();
        assert_eq!(j.work_on(d), vec![WorkOnDay::Day(Shift::Service, String::new())]);
        j.set_shift(d, None, Lang::Ro).unwrap();
        assert!(!j.tracking_path(2026, 10).exists(), "o lună goală nu lasă fișier");
        std::fs::remove_dir_all(root).unwrap();
    }

    const FILE: &str = "# Noiembrie 2026\n\n## Activități\n\nListă: cafea, vitamina 3, plank (timp)\nListă (Sănătate): apă (pahar / pahare; x = cantitate necunoscută), viteză (km/h)\nListă (Acasă): citit (timp, minute; x = da, dar nu știu cât)\nListă (Goală):\n\n- 1 cafea, vitamina 3, plank 1:30, apă 6, citit 1h30\n- 2 plank x, apă x, citit 44m\n";

    #[test]
    fn marcaje_unitati_si_file() {
        let t = Tracking::parse(FILE);
        assert_eq!(t.to_markdown(2026, 11, Lang::Ro), FILE, "se scrie înapoi la fel");
        assert_eq!(t.groups, ["Sănătate", "Acasă", "Goală"]);
        let c = t.activity_counts();
        assert_eq!((c[1].days, c[1].sum), (1, 1), "un nume care se termină cu un număr rămâne nume");
        assert_eq!((c[3].days, c[3].marks, c[3].sum), (1, 1, 6));
        assert_eq!((c[3].activity.one.as_deref(), c[3].activity.unit.as_deref()), (Some("pahar"), Some("pahare")));
        assert_eq!(c[4].activity.unit.as_deref(), Some("km/h"));
        assert_eq!(c[5].sum, (90 + 44) * 60);
        assert_eq!(c[5].activity.mark.as_deref(), Some("da, dar nu știu cât"));
        assert_eq!(t.sleep_total(), (0, 0));
    }

    #[test]
    fn schimbarea_activitatilor() {
        let mut t = Tracking::parse(FILE);
        let mut apa = t.activities[3].clone();
        // Numele nou păstrează zilele; numele altei activități nu se ia.
        apa.name = "lichide".into();
        t.edit_activity("apă", &apa);
        assert_eq!(t.done[&1]["lichide"], Value::Amount(6));
        t.edit_activity("lichide", &Activity::check("Cafea"));
        assert!(t.has_activity("lichide"));
        // Bifă → număr: „x”; număr → bifă: 1; număr → minute: numărul e în minute.
        t.edit_activity("cafea", &Activity { measure: Measure::Number, ..Activity::check("cafea") });
        assert_eq!(t.done[&1]["cafea"], Value::X);
        t.edit_activity("lichide", &Activity { measure: Measure::Minutes, ..Activity::check("lichide") });
        assert_eq!((t.done[&1]["lichide"], t.done[&2]["lichide"]), (Value::Amount(360), Value::X));
        t.edit_activity("lichide", &Activity::check("lichide"));
        assert_eq!((t.done[&1]["lichide"], t.done[&2]["lichide"]), (Value::Amount(1), Value::Amount(1)));
        // Filele: ordinea, numele, mutarea și scoaterea.
        t.place_group("Acasă", "Sănătate");
        assert_eq!(t.groups, ["Acasă", "Sănătate", "Goală"]);
        t.rename_group("Sănătate", "Corp");
        t.set_group("cafea", Some("Corp"));
        t.place_activity("viteză", "citit");
        assert_eq!(t.activities[t.position("viteză").unwrap()].group.as_deref(), Some("Acasă"));
        t.remove_group("Corp");
        assert!(t.has_activity("cafea") && t.groups == ["Acasă", "Goală"]);
        assert_eq!(Tracking::parse(&t.to_markdown(2026, 11, Lang::Ro)), t);
    }

    #[test]
    fn schimbarea_pe_luni() {
        let root = std::env::temp_dir().join(format!("lanruj-monitor-luni-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let j = Journal::new(&root);
        let names = |y, m| j.load_tracking(y, m).unwrap().activities.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(",");
        for m in [10, 11] {
            j.update_tracking(2026, m, Lang::Ro, |t| {
                t.add_activity(Activity::check("apa"));
                t.done.entry(1).or_default().insert("apa".into(), Value::Amount(1));
            })
            .unwrap();
        }
        let rename = |to: &'static str| move |t: &mut Tracking| t.edit_activity(&t.activities[0].name.clone(), &Activity::check(to));
        j.update_activities(2026, 11, Scope::Month, Lang::Ro, rename("doar")).unwrap();
        assert_eq!((names(2026, 10), names(2026, 11), names(2026, 12), names(2027, 1)), ("apa".into(), "doar".into(), "apa".into(), "apa".into()));
        j.update_activities(2026, 11, Scope::Onward, Lang::Ro, rename("de-acum")).unwrap();
        assert_eq!((names(2026, 10), names(2026, 11), names(2026, 12)), ("apa".into(), "de-acum".into(), "de-acum".into()));
        j.update_activities(2026, 11, Scope::All, Lang::Ro, rename("toate")).unwrap();
        assert_eq!((names(2026, 10), names(2027, 2)), ("toate".into(), "toate".into()));
        // O activitate nouă ajunge și în lunile cu listă proprie, dar neîncepute; nu și în cele trecute.
        j.update_activities(2026, 11, Scope::Unstarted, Lang::Ro, |t| t.add_activity(Activity::check("nou"))).unwrap();
        assert_eq!((names(2026, 10), names(2026, 12)), ("toate".into(), "toate,nou".into()));
        // Scoasă și ultima activitate, lista rămâne goală (nu revine din luna dinainte).
        j.update_activities(2026, 11, Scope::Unstarted, Lang::Ro, |t| {
            t.remove_activity("toate");
            t.remove_activity("nou");
        })
        .unwrap();
        assert_eq!((names(2026, 11), names(2026, 10)), (String::new(), "toate".into()));
        std::fs::remove_dir_all(root).unwrap();
    }
}
