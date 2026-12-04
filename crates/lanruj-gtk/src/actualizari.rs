// SPDX-License-Identifier: GPL-3.0-or-later
//! Versiunile noi, doar pentru AppImage și doar dacă utilizatorul a spus da: o dată pe zi, Lanruj întreabă GitHub care e
//! ultima versiune. La cerere o descarcă, o verifică și o pune în locul fișierului .AppImage; pornirea următoare o rulează.

use crate::{App, VERSION, tr};
use adw::prelude::*;
use gtk::{gio, glib};
use lanruj_core::Lang;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/ThinkRoot99/Lanruj/releases/latest";
const PAGE: &str = "https://github.com/ThinkRoot99/Lanruj/releases/latest";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Release {
    version: String,
    url: String,
    size: u64,
    sha256: String,
}

/// Fișierul .AppImage din care rulează Lanruj; `None` în Flatpak și în varianta de dezvoltare.
fn appimage() -> Option<PathBuf> {
    if !cfg!(feature = "actualizari") {
        return None;
    }
    std::env::var_os("APPIMAGE").filter(|p| !p.is_empty()).map(PathBuf::from)
}

pub fn available() -> bool {
    appimage().is_some()
}

/// „0.10.0” e mai nouă decât „0.9.3”.
fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| s.split('.').map(|p| p.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    n(a) > n(b)
}

/// Adresa întrebată; la probe (doar în versiunea debug), LANRUJ_VERSIUNI o schimbă.
#[cfg(feature = "actualizari")]
fn latest_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(u) = std::env::var("LANRUJ_VERSIUNI") {
        return u;
    }
    LATEST.into()
}

#[cfg(feature = "actualizari")]
fn agent(limit: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent("Lanruj")
        .https_only(!cfg!(debug_assertions))
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_global(limit)
        .build()
        .into()
}

#[cfg(feature = "actualizari")]
fn parse(json: &str) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let asset = v["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with("-x86_64.AppImage")))?;
    Some(Release {
        version: v["tag_name"].as_str()?.trim_start_matches('v').to_string(),
        url: asset["browser_download_url"].as_str()?.to_string(),
        size: asset["size"].as_u64()?,
        sha256: asset["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase(),
    })
}

/// `Err` = GitHub nu a putut fi întrebat (fără internet); se mai încearcă peste o oră.
fn latest() -> Result<Option<Release>, ()> {
    #[cfg(feature = "actualizari")]
    return match agent(Some(Duration::from_secs(30))).get(latest_url()).call() {
        Ok(mut r) => Ok(r.body_mut().read_to_string().ok().and_then(|t| parse(&t))),
        Err(ureq::Error::StatusCode(_)) => Ok(None),
        Err(_) => Err(()),
    };
    #[cfg(not(feature = "actualizari"))]
    {
        let _ = LATEST;
        Err(())
    }
}

/// Descarcă versiunea lângă fișierul de acum, o verifică și abia apoi o pune în locul lui.
/// `Ok(false)` = oprit de utilizator.
fn install(r: &Release, target: &Path, done: &AtomicU64, stop: &AtomicBool) -> std::io::Result<bool> {
    let new = target.with_extension("AppImage.descarcare");
    let res = download(r, &new, done, stop).and_then(|finished| {
        if finished {
            std::fs::set_permissions(&new, std::fs::metadata(target)?.permissions())?;
            std::fs::rename(&new, target)?;
        }
        Ok(finished)
    });
    if !matches!(res, Ok(true)) {
        let _ = std::fs::remove_file(&new);
    }
    res
}

#[cfg(feature = "actualizari")]
fn download(r: &Release, to: &Path, done: &AtomicU64, stop: &AtomicBool) -> std::io::Result<bool> {
    use std::io::{Error, Read, Write};
    let mut from = agent(None).get(&r.url).call().map_err(Error::other)?.into_body().into_reader();
    let mut file = std::fs::File::create(to)?;
    let mut sum = glib::Checksum::new(glib::ChecksumType::Sha256).ok_or_else(|| Error::other("sha256"))?;
    let mut buf = vec![0; 1 << 16];
    let mut size = 0;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let n = from.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        // Mai mult decât scrie în versiune: nu e fișierul așteptat.
        if size > r.size {
            break;
        }
        file.write_all(&buf[..n])?;
        sum.update(&buf[..n]);
        done.store(size, Ordering::Relaxed);
    }
    if size != r.size || sum.string().as_deref() != Some(r.sha256.as_str()) {
        return Err(Error::other("sha256 / size"));
    }
    file.sync_all()?;
    Ok(true)
}

#[cfg(not(feature = "actualizari"))]
fn download(_: &Release, _: &Path, _: &AtomicU64, _: &AtomicBool) -> std::io::Result<bool> {
    Ok(false)
}

/// Ce înseamnă verificarea, pentru prima pornire, întrebare și setări.
pub fn explain(lang: Lang) -> &'static str {
    tr(
        lang,
        "O dată pe zi, Lanruj întreabă GitHub care e ultima versiune. Nu trimite nimic altceva, dar GitHub vede cererea, ca la orice pagină deschisă.",
        "Once a day, Lanruj asks GitHub for the latest version number. Nothing else is sent, but GitHub sees the request, as with any page you open.",
    )
}

impl App {
    /// La pornire: întrebarea (o singură dată), apoi verificarea, o dată pe zi.
    pub fn start_updates(self: &Rc<Self>) {
        if !available() {
            return;
        }
        if self.settings.borrow().updates.is_none() {
            self.ask_updates();
        }
        let weak = Rc::downgrade(self);
        let tick = move || {
            let Some(app) = weak.upgrade() else { return glib::ControlFlow::Break };
            app.check_updates();
            glib::ControlFlow::Continue
        };
        tick();
        glib::timeout_add_seconds_local(3600, tick);
    }

    fn ask_updates(self: &Rc<Self>) {
        let lang = self.lang;
        let d = adw::AlertDialog::new(Some(tr(lang, "Verifici versiunile noi?", "Check for new versions?")), Some(explain(lang)));
        d.add_responses(&[("nu", tr(lang, "Nu", "No")), ("da", tr(lang, "Da, o dată pe zi", "Yes, once a day"))]);
        d.set_close_response("mai-tarziu");
        // Niciun răspuns nu e ales dinainte.
        d.set_default_response(None);
        let weak = Rc::downgrade(self);
        d.connect_response(None, move |_, r| {
            let Some(app) = weak.upgrade() else { return };
            if r == "da" || r == "nu" {
                app.set_updates(r == "da");
            }
        });
        d.present(Some(&self.window));
    }

    pub fn set_updates(self: &Rc<Self>, on: bool) {
        self.settings.borrow_mut().updates = Some(on);
        self.save_settings();
        self.check_updates();
    }

    fn save_settings(&self) {
        if let Err(e) = self.settings.borrow().save() {
            self.error(&e);
        }
    }

    fn check_updates(self: &Rc<Self>) {
        let today = chrono::Local::now().date_naive().to_string();
        {
            let s = self.settings.borrow();
            if s.updates != Some(true) || s.updates_checked == today {
                return;
            }
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let found = gio::spawn_blocking(latest).await;
            let (Some(app), Ok(Ok(found))) = (weak.upgrade(), found) else { return };
            app.settings.borrow_mut().updates_checked = today;
            app.save_settings();
            if let Some(r) = found.filter(|r| newer(&r.version, VERSION) && r.version != app.settings.borrow().updates_skipped) {
                app.offer_update(r);
            }
        });
    }

    fn offer_update(self: &Rc<Self>, r: Release) {
        let lang = self.lang;
        let Some(file) = appimage() else { return };
        let name = file.file_name().unwrap_or_default().to_string_lossy().to_string();
        let mb = r.size.div_ceil(1_000_000);
        let (title, body) = match lang {
            Lang::Ro => (format!("A apărut Lanruj {}", r.version), format!("Acum ai versiunea {VERSION}. Actualizarea descarcă {mb} MB și înlocuiește fișierul {name}; numele lui rămâne același. Jurnalul nu se atinge.")),
            Lang::En => (format!("Lanruj {} is out", r.version), format!("You have version {VERSION}. The update downloads {mb} MB and replaces the file {name}, which keeps its name. Your journal is not touched.")),
        };
        let d = adw::AlertDialog::new(Some(&title), Some(&body));
        d.set_extra_child(Some(&gtk::LinkButton::with_label(PAGE, tr(lang, "Ce e nou", "What's new"))));
        d.add_responses(&[("nu", tr(lang, "Nu acum", "Not now")), ("da", tr(lang, "Actualizează", "Update now"))]);
        d.set_response_appearance("da", adw::ResponseAppearance::Suggested);
        d.set_close_response("mai-tarziu");
        let weak = Rc::downgrade(self);
        d.connect_response(None, move |_, resp| {
            let Some(app) = weak.upgrade() else { return };
            match resp {
                "da" => app.run_update(r.clone(), file.clone()),
                // Versiunea aceasta nu se mai anunță.
                "nu" => {
                    app.settings.borrow_mut().updates_skipped = r.version.clone();
                    app.save_settings();
                }
                _ => {}
            }
        });
        d.present(Some(&self.window));
    }

    fn run_update(self: &Rc<Self>, r: Release, file: PathBuf) {
        let lang = self.lang;
        let d = adw::AlertDialog::new(Some(tr(lang, "Se descarcă versiunea nouă…", "Downloading the new version…")), None);
        let bar = gtk::ProgressBar::new();
        d.set_extra_child(Some(&bar));
        d.add_response("stop", tr(lang, "Oprește", "Cancel"));
        d.set_close_response("stop");
        let (done, stop) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
        let s = stop.clone();
        d.connect_response(None, move |_, _| s.store(true, Ordering::Relaxed));
        d.present(Some(&self.window));
        let (b, dn, size) = (bar.downgrade(), done.clone(), r.size.max(1));
        glib::timeout_add_local(Duration::from_millis(200), move || match b.upgrade() {
            Some(b) => {
                b.set_fraction(dn.load(Ordering::Relaxed) as f64 / size as f64);
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let version = r.version.clone();
            let res = gio::spawn_blocking(move || install(&r, &file, &done, &stop)).await;
            let Some(app) = weak.upgrade() else { return };
            d.force_close();
            let (title, body) = match res {
                Ok(Ok(false)) => return,
                Ok(Ok(true)) => (
                    match lang {
                        Lang::Ro => format!("Lanruj {version} e gata"),
                        Lang::En => format!("Lanruj {version} is ready"),
                    },
                    tr(lang, "Închide Lanruj (Ctrl+Q) și deschide-l din nou ca să treci la ea.", "Quit Lanruj (Ctrl+Q) and open it again to switch to it.").to_string(),
                ),
                other => {
                    eprintln!("lanruj: actualizarea: {other:?}");
                    (
                        tr(lang, "Actualizarea nu a reușit", "The update did not work").to_string(),
                        tr(lang, "Fișierul tău a rămas neschimbat. Poți încerca din nou mâine sau poți descărca versiunea de pe GitHub.", "Your file was not changed. You can try again tomorrow, or download the version from GitHub.").to_string(),
                    )
                }
            };
            let d = adw::AlertDialog::new(Some(&title), Some(&body));
            d.add_response("bine", tr(lang, "Bine", "OK"));
            d.present(Some(&app.window));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versiuni() {
        assert!(newer("0.10.0", "0.9.3") && newer("1.0", "0.9.9") && newer("0.5.1", "0.5.0"));
        assert!(!newer("0.5.0", "0.5.0") && !newer("0.4.9", "0.5.0") && !newer("", "0.5.0"));
    }

    #[cfg(feature = "actualizari")]
    #[test]
    fn raspunsul_github() {
        let j = r#"{"tag_name":"v0.6.0","assets":[{"name":"lanruj.flatpak"},{"name":"Lanruj-0.6.0-x86_64.AppImage.zsync"},{"name":"Lanruj-0.6.0-x86_64.AppImage","size":3,"digest":"sha256:AB","browser_download_url":"https://x/y"}]}"#;
        assert_eq!(parse(j), Some(Release { version: "0.6.0".into(), url: "https://x/y".into(), size: 3, sha256: "ab".into() }));
        assert_eq!(parse("{}"), None);
    }
}
