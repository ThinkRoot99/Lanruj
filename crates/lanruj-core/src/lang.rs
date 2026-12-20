// SPDX-License-Identifier: GPL-3.0-or-later
//! Limba aplicației: română sau engleză. Datele reale vin din numele
//! fișierelor, deci schimbarea limbii nu strică nimic din jurnal.

use chrono::{Datelike, NaiveDate, Weekday};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Ro,
    En,
}

const ZILE_RO: [&str; 7] = ["Luni", "Marți", "Miercuri", "Joi", "Vineri", "Sâmbătă", "Duminică"];
const ZILE_EN: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const LUNI_RO: [&str; 12] = [
    "ianuarie", "februarie", "martie", "aprilie", "mai", "iunie", "iulie", "august", "septembrie",
    "octombrie", "noiembrie", "decembrie",
];
const LUNI_EN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

impl Lang {
    /// Limba sistemului: română dacă LANG începe cu „ro”, altfel engleză.
    pub fn from_env() -> Self {
        let v = std::env::var("LC_ALL")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("LANG").ok())
            .unwrap_or_default();
        if v.starts_with("ro") { Self::Ro } else { Self::En }
    }

    /// „1 pahar”, „5 pahare”, „20 de pahare”, „101 pahare”.
    pub fn count(self, n: u32, one: &str, many: &str) -> String {
        match self {
            _ if n == 1 => format!("1 {one}"),
            Self::Ro if n.is_multiple_of(100) || n % 100 >= 20 => format!("{n} de {many}"),
            _ => format!("{n} {many}"),
        }
    }

    pub fn weekday(self, w: Weekday) -> &'static str {
        let i = w.num_days_from_monday() as usize;
        match self {
            Self::Ro => ZILE_RO[i],
            Self::En => ZILE_EN[i],
        }
    }

    pub fn month(self, m: u32) -> &'static str {
        let i = (m - 1) as usize;
        match self {
            Self::Ro => LUNI_RO[i],
            Self::En => LUNI_EN[i],
        }
    }

    /// „Vineri, 20 noiembrie 2026” / „Friday, 20 November 2026”
    pub fn day_title(self, d: NaiveDate) -> String {
        format!("{}, {} {} {}", self.weekday(d.weekday()), d.day(), self.month(d.month()), d.year())
    }

    /// „Vineri, 20 noiembrie” (fără an), pentru antetul ferestrei.
    pub fn day_title_short(self, d: NaiveDate) -> String {
        format!("{}, {} {}", self.weekday(d.weekday()), d.day(), self.month(d.month()))
    }

    /// „Noiembrie 2026”
    pub fn month_title(self, year: i32, month: u32) -> String {
        let m = self.month(month);
        let mut c = m.chars();
        let first = c.next().map(|f| f.to_uppercase().collect::<String>()).unwrap_or_default();
        format!("{}{} {}", first, c.as_str(), year)
    }

    /// „Săptămâna 47” / „Week 47”
    pub fn week_title(self, week: u32) -> String {
        match self {
            Self::Ro => format!("Săptămâna {week}"),
            Self::En => format!("Week {week}"),
        }
    }

    /// „16-22 noiembrie 2026”, „30 noiembrie - 6 decembrie 2026”, „28 decembrie 2026 - 3 ianuarie 2027”
    pub fn week_range(self, monday: NaiveDate) -> String {
        let sunday = monday + chrono::Duration::days(6);
        if monday.year() != sunday.year() {
            format!("{} {} {} - {} {} {}", monday.day(), self.month(monday.month()), monday.year(), sunday.day(), self.month(sunday.month()), sunday.year())
        } else if monday.month() != sunday.month() {
            format!("{} {} - {} {} {}", monday.day(), self.month(monday.month()), sunday.day(), self.month(sunday.month()), sunday.year())
        } else {
            format!("{}-{} {} {}", monday.day(), sunday.day(), self.month(monday.month()), monday.year())
        }
    }

    pub(crate) fn tags_label(self) -> &'static str {
        match self {
            Self::Ro => "Etichete",
            Self::En => "Tags",
        }
    }

    pub fn rating_label(self) -> &'static str {
        match self {
            Self::Ro => "Ziua",
            Self::En => "Day",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titluri() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        assert_eq!(Lang::Ro.day_title(d), "Vineri, 20 noiembrie 2026");
        assert_eq!(Lang::En.day_title(d), "Friday, 20 November 2026");
        assert_eq!(Lang::Ro.month_title(2026, 11), "Noiembrie 2026");
        let m = NaiveDate::from_ymd_opt(2026, 11, 16).unwrap();
        assert_eq!(Lang::Ro.week_range(m), "16-22 noiembrie 2026");
        assert_eq!(Lang::Ro.week_range(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()), "30 noiembrie - 6 decembrie 2026");
        assert_eq!(Lang::Ro.week_range(NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()), "28 decembrie 2026 - 3 ianuarie 2027");
    }

    #[test]
    fn numarare() {
        for (n, t) in [(0, "0 de zile"), (1, "1 zi"), (19, "19 zile"), (20, "20 de zile"), (100, "100 de zile"), (101, "101 zile"), (119, "119 zile"), (120, "120 de zile")] {
            assert_eq!(Lang::Ro.count(n, "zi", "zile"), t);
        }
        assert_eq!(Lang::En.count(20, "day", "days"), "20 days");
    }
}
