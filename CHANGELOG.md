# Changelog

All notable changes to Lanruj are listed here, newest first.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Lanruj is public and in everyday use since version 0.4.1 (27 November 2026), when the first packages were published. Lanruj is stable: new versions come as new features are ready, and there is no set date for a 1.0.

## [Unreleased]

## [0.9.1] - 2026-12-20

### Changed
- **Tidier code, same app**: unneeded copies of data are gone, functions used nowhere were removed, and the core library shows only what the window part uses. Nothing changes in how Lanruj looks or works; the tests and the interface checks give the same results as in 0.9.0.
- **Rust 1.97 is now the stated minimum** for building Lanruj, the version the AppImage is built with.

## [0.9.0] - 2026-12-11

### Changed
- **Simpler protection**: Preferences → Security has one switch, **Protect the journal with a password**. A protected journal is always encrypted, with one password and a recovery key, and it locks when the screen locks. Under the switch: open without the password on this computer (keyring), a 4-digit PIN after the screen locks, and changing the password.
- The lock without encryption is gone: it only hid the window, while other programs could still read the files. If you used it, Lanruj asks once whether to encrypt the journal or drop the password. On an encrypted journal, a separate opening password is replaced by the journal password.
- The guide has one chapter, Protection, instead of Encryption and Lock.

### Removed
- Moving the data of Inkday, the name Lanruj had before its first public version.

## [0.8.0] - 2026-12-11

### Added
- **Tags in the Journal**: under the journal sheet there is a **+ tag** button, like under each day. In the file they are a `Tags:` line at the end. The Index shows them in the same list as the day tags, with the journal icon in front; a click opens the journal of that day. Journal search finds them too.
- **Tags you already use** appear under the tag field, most used first; one click adds them.

### Changed
- **All the texts of the app are in language files**: `i18n/en/lanruj.ftl` and `i18n/ro/lanruj.ftl`, in the Fluent format, instead of the code. They can be corrected or translated without touching the program; how is explained in `i18n/README.md`. The texts are the same as before.
- **Plurals are right in more places**: for example "20 de fișiere" and "102 zile" in Romanian, and "1 file" instead of "1 file(s)" in English.

## [0.7.1] - 2026-12-10

### Changed
- **Contact address**: all ThinkOpen projects now share one address, contact@thinkopen.ro (About → Support questions, the website).

### Fixed
- **Enter in Tracking → Sleep no longer jumps to the 1st of the month.** Enter in a night box now moves to the same day's daytime box, and Enter in a daytime box keeps you there. Before, Enter tried the next day; on today's row that day is still locked, so the cursor fell back to the first box of the month.
- **A task scheduled on the wrong day can be moved to an earlier day.** Before, Move → On a specific day refused any day before the task's page ("the chosen day must be after the task's day"). Now the task moves there whole, with its notes and its mark, and leaves no trace on the later page, so the ↻ count stays the same.

## [0.7.0] - 2026-12-05

### Changed
- **A calmer Journal toolbar**: one row with nine buttons instead of two rows with 27. Headings, colors, lists, links, fonts and sizes are in menus, most of them with names and shortcuts; the first button shows what kind of line you are on. Everything works as before and all shortcuts are the same.
- **Notes no longer cover the text**: they are in the sidebar, between the menu and the calendar. Drag one onto the page to stick it there, or back to the sidebar; notes you had already moved stay where you put them. With the sidebar collapsed, a yellow button shows them.
- **A shorter main menu**: 7 rows instead of 18, with the rest grouped under Page, Window, Export and print, and Help.
- **Empty pages invite you to write**: a small ink drawing and a short question on today's page, in the journal, on this week and month, and in the other sections. It goes away with the first line and is never printed.

### Fixed
- The web link icon now looks like a chain link.

## [0.6.2] - 2026-12-04

### Changed
- **Today stays in the current section** ([#8](https://github.com/ThinkRoot99/Lanruj/issues/8)): the Today button (Alt+Home) opens the current month in Tracking, this week, this month or today's journal, instead of always going to the day page. It is shown only when you are not already there.

## [0.6.1] - 2026-12-04

### Fixed
- **Activity names cut off in Tracking**: when one activity had a name long enough for two lines ("In bed by 11"), the names above the columns were hidden. Long names now take two lines and all names are visible.

## [0.6.0] - 2026-12-04

### Added
- **Total hours slept** ([#3](https://github.com/ThinkRoot99/Lanruj/issues/3)): Tracking shows the month's total sleep (at night, during the day and together) and each day's total; the printed month shows them too.
- **An "x" instead of an amount** ([#4](https://github.com/ThinkRoot99/Lanruj/issues/4)): in every activity with a number or a time, a day can have `x` instead of the amount, with a meaning you choose ("amount unknown", "too much"). Days with `x` are counted separately and do not change the total or the average.
- **Editing activities** ([#5](https://github.com/ThinkRoot99/Lanruj/issues/5)): click an activity's name to edit, move or remove it. Its name, kind, unit, the meaning of `x` and its tab can be changed, for this month only, from this month on or in all months; everything already entered is kept. Removing an activity now asks first.
- **Time in minutes** ([#5](https://github.com/ThinkRoot99/Lanruj/issues/5)): for reading or walking, `44` means 44 minutes and `1:30` an hour and a half. Activities in seconds, such as a plank, work as before.
- **Activity tabs** ([#6](https://github.com/ThinkRoot99/Lanruj/issues/6)): activities can be grouped in your own tabs (Health, Sport…), which can be renamed, moved and removed. Activities are moved between tabs and reordered by dragging or from their menu.
- **New versions of the AppImage** ([#7](https://github.com/ThinkRoot99/Lanruj/issues/7)): if you allow it, the AppImage checks GitHub once a day for a new version and, when you ask it to, downloads it, checks it and replaces the old file. It asks first and is off until you say yes. The Flatpak is updated by the system and has no such check. Each release also gets a `.zsync` file, for Gear Lever and AppImageUpdate.
- **ThinkOpen Flatpak repository**: Lanruj now installs from the signed repository at https://flatpak.thinkopen.ro/ and updates through the software centre or `flatpak update`. The `lanruj.flatpak` file on the releases page links itself to the repository. The README explains installing, moving an older installation made from the file, and removing the repository.

### Changed
- **The activity grid scrolls sideways** ([#6](https://github.com/ThinkRoot99/Lanruj/issues/6)) instead of squeezing its columns; the days and the names stay in place. The names no longer show the unit. With many activities, the printed month uses as many sheets as it needs, tab by tab.

### Fixed
- **Romanian totals** ([#5](https://github.com/ThinkRoot99/Lanruj/issues/5)): "20 de spălări" and "15 din 30 de zile", with "de" where it belongs, and an optional singular for the unit ("1 spălare").
- **An emptied activity list stays empty**: after removing the last activity of a month, the previous month's list no longer comes back.
- **English quotes for journal places**: in English, the journal places listed in the Index and on pages ("Mentioned in the journal") now use English quotation marks instead of Romanian ones.

## [0.5.0] - 2026-12-01

### Changed
- **Writing straight on the page** ([#1](https://github.com/ThinkRoot99/Lanruj/issues/1), an idea from Billy): the writing field at the bottom of the page is gone. You now write on the page itself, on the line right after the last entry, which looks like the text in the Journal (no frame, no background): type, press Enter, the entry appears and the cursor stays on the next line. The signs, ↑ ↓ to select, Tab for notes, the paperclip for pictures and the Vim keys work as before.

### Added
- **Journal text in the Index** ([#2](https://github.com/ThinkRoot99/Lanruj/issues/2)): in the journal, select some text, press the calendar button (Ctrl+L) and choose **+ New Index entry** or an existing entry under **Index**. The entry starts with the selected text as its title, which can be edited from the Index without changing the journal. One entry gathers several journal places; they are listed under it in the Index and on its page ("Mentioned in the journal"), and each opens the journal at that exact place, with the text selected. Text linked to the Index before this version is listed under "From the journal, not yet an entry", with a button to make it one.
- **"Mentioned in the journal" on every page**: a day, the week plan, the month, the future log or an Index page now shows the journal texts linked to it; clicking one opens the journal at that place.
- **A separate development build**: anything built from source, without `LANRUJ_PACHET=1`, is a development build that never touches the installed Lanruj: its own application id (`io.github.ThinkRoot99.Lanruj.Devel`), a striped header bar, and its own journal, settings, lock, backups and caches (in `~/.local/share/lanruj-dezvoltare` or `LANRUJ_DIR`). The Flatpak and AppImage recipes build with `LANRUJ_PACHET=1`.

## [0.4.3] - 2026-11-27

### Added
- **Keyboard shortcuts, explained**: `docs/keyboard-shortcuts.md` and its Romanian version `docs/scurtaturi-de-taste.md` describe every key combination and what it does, grouped as in the app; they are also in the project wiki.

### Changed
- **Website and contact address**: the website is now https://lanruj.thinkopen.ro and the contact address lanruj@thinkopen.ro (About → Support questions, the AppStream data, the website).
- **README**: a screenshot of the app, and who makes Lanruj: it is built by Claude, the AI made by Anthropic, and tested by ThinkRoot.

## [0.4.2] - 2026-11-27

### Changed
- **README**: how to install, update and uninstall the AppImage and the Flatpak (for you only, without a password, or for all users), and what stays behind (settings, the journal, the backups).

### Fixed
- **AppImage: no more font warnings** on distributions with a newer fontconfig than the package (such as Arch and CachyOS): the AppImage always uses its own font configuration, which still reads the system's fonts and your settings in `~/.config/fontconfig`.

## [0.4.1] - 2026-11-27

### Added
- **Packages**: a Flatpak (GNOME 51) and an AppImage, both on the GitHub releases page. The AppImage carries everything it needs, glibc included, so it runs on Debian 13, Ubuntu 24.04 and Linux Mint 22 or newer, Fedora, openSUSE Leap 16 and Arch; it draws without the graphics card. The recipes are in `flatpak/` and `appimage/` (`sh appimage/construieste.sh`, with podman; `appimage/proba.sh` starts the AppImage on bare images of these distributions).
- **The AppImage in the menu**: at every start it puts its launcher and icons in `~/.local/share`, so it shows in the applications menu of any desktop, and the launcher follows the file if you move it.

### Changed
- **Contact address**: lanruj@thinkopen.site (About → Support questions).
- **"Blocarea"** instead of "Încuierea" in Romanian, as on the website: the setting, the lock windows ("Lanruj e blocat"), "Se blochează odată cu ecranul" and the guide; the guide also shows the Security tab on the way to Lock and Encryption.
- **The app's texts proofread** in both languages: grammar ("acesteia", "Mutată de 3 ori" / "Moved 3 times"), clearer hints and messages, the tracking totals named as days, "Linii" for lined paper, and a guide brought up to date (printing a day, where the journal, Tracking and notes are kept).
- **English by default**: the first start opens in English, whatever the system language, and a new installation starts in English; Romanian is one click away, and "Follow system" stays available in Preferences.
- **About**: like other GNOME apps - the author with "© 2026 ThinkRoot", Credits, Legal (the licence in a short sentence, the seven fonts under the SIL Open Font License, the note about the Bullet Journal method) and a link for help questions by e-mail; the old description and the Details page are gone.

### Fixed
- **The tray icon in packages**: its picture is now inside the program, so it also shows in Flatpak and AppImage, where the project folder does not exist.

## [0.4.0] - 2026-11-27

### Added
- **Subheadings in the journal** (the t button, Ctrl+Shift+S), below headings: saved as `### …`, while a `### ` followed only by a time (`### 08:30`) stays the time of an entry.
- **Text size in the journal**: a piece of text or a line can be Small, Normal, Large, Larger or Huge (the A↕ button, Ctrl+] and Ctrl+[), saved as `<span style="font-size:…%">`; the whole journal has its own size (Ctrl+plus, Ctrl+minus, Ctrl+0), remembered in the settings. The rest of the app keeps the size from Preferences.
- **The journal in the Index**: a Journal section lists the months with journal days, each opening that day's journal; a day page has a button to its journal.

### Changed
- **Printing a day** (Ctrl+P, PDF) takes only the open day, not yesterday's page next to it.

## [0.3.0] - 2026-11-21 (afternoon)

### Added
- **Fonts in the journal**: any piece of text can have its own font (the Aa button or Ctrl+Shift+F), on the selection or the whole line, saved as `<span style="font-family:…">`; the rest of the app keeps the font from Preferences.
- **Printing the journal**: Ctrl+P and Ctrl+Shift+E on the journal print or save the open day's text, laid out on A4 sheets with its fonts, colors, headings and lists, and page numbers.
- **Journal toolbar in groups**: text style, colors, lines, lists, then time and links; each group wraps as a whole on narrow windows. Clearing the formatting keeps the links. The keyboard shortcuts window describes every key exactly, with its own sections for pages and the journal. Printing and PDF say plainly that the journal can't be exported yet.
- **Journal writing**: typed or pasted web addresses, `www.` addresses and e-mails become links by themselves; the link button (Ctrl+K) asks for the text and the address, or changes and removes a link; lists change level with Tab and Shift+Tab, Enter on an empty line and Backspace after the sign go up one level, and numbered lists follow the levels (2, 2.1, 2.1.1); keyboard shortcuts for everything (headings, quotes, lists, colors, markers, clearing).
- **Search everywhere**: the journal, the notes, Tracking notes and Index titles, besides the pages; exact phrases in quotes and `-word` to leave words out; Enter opens the first result, ↓ moves into the list, and journal results open at the line found.
- **Journal**: a page for writing at length, as in a notebook, one file per day (`jurnal/YYYY/YYYY-MM-DD.md`, plain Markdown, encrypted when the journal is), saved automatically. Bold, italic, underline, strikethrough, text colors and markers, headings, quotes, bulleted, numbered and check lists, the time for each entry of the day, web links.
- **Journal links**: any selected text can link to a day, a specific task, event or note, the week plan, the month page, the future log, the Index or Tracking (Ctrl+L, opened with Ctrl+click); linked entries show a sign that leads back to the journal, Tracking lists the journal days that mention it, and every entry's menu has "Write about it in the journal".
- **Notes** (light bulb in the header, Ctrl+N): ideas jotted down quickly, shown like small yellow slips of paper on the notebook on every page, kept apart from the pages until you delete them. Notes can be dragged anywhere, edited, turned into an idea in today's page, or deleted with Undo; text being written is never lost when the window is closed. Saved in `bilete.md`, encrypted when the journal is.
- **Full screen** (button in the header, Shift+F11): only the notebook pages, without the sidebar, header and window borders; Esc leaves it.
- **Writing font** in Preferences: the system font or one of seven fonts that come with the app (Inter, Noto Sans, Caveat, Patrick Hand, Lora, Courier Prime, Nunito), applied to the notebook pages only. Handwriting fonts are shown slightly larger so they stay easy to read.
- **First start**: a short welcome in three steps (language; paper, font and text size; optional encryption with a recovery key), after which today's page opens with a small example of the signs.
- **Tracking**, with three tabs, month by month:
  - **Activities**: your own list, ticked (coffee, making the bed), counted (push-ups; water in glasses) or timed (plank), day by day, with how many days you did each one and, for counted ones, the total and daily average. The list carries over to the following months.
  - **Sleep**: how long you slept at night and during the day, with an automatic chart of the month and the averages.
  - **Work**: duty (24 hours), standby, leave and overtime (from-to, for example 08:00-12:00), each with an optional note, the month's totals and a list of all the month's notes. Duty, standby, leave and overtime also appear on the day page, the week's days and the month calendar.
  Each month is saved as `monitorizare/YYYY-MM.md`, encrypted when the journal is.
- **Tracking on paper**: Ctrl+P (or "Page as PDF") in Tracking prints the month on two A4 sheets: activities and sleep, with the sleep chart; work, with the calendar, totals and the month's notes. Days still to come stay empty, to be filled in by hand.
- A guide chapter about tracking.

### Changed
- Preferences are arranged in four tabs: Appearance, Journal, Security and General.
- The two pages of the notebook always have the same width, however much text they hold.

## [0.2.0] - 2026-11-21

### Added
- **Website** (not published yet): an English home page and a Romanian page (`lang/ro.html`), with styles, scripts and images in `assets/`. The chosen language is remembered in the visitor's browser. It includes a features section, frequently asked questions and a download section, plus small touches such as a hand-drawn ink underline, a margin note, an animated migration example and sections that fade in as you scroll.
- Screenshots for the website, taken from an English sample journal (`site/tools/jurnal_en.py`).
- **Lock**: Lanruj can ask for a password or a 4-digit PIN when it opens, and can lock itself when the screen locks. An encrypted journal always locks with the screen.
- **Keyring**: the password of an encrypted journal can be kept in the GNOME keyring, so the journal opens as soon as the keyring is unlocked.
- **Start with the computer** option.
- **Password-protected zip export** (AES-256). An encrypted journal always exports a password-protected archive.
- **Encryption** (optional): every page and picture is encrypted separately with age, and file names stay the same. The journal key is locked with your password and with a recovery key, which is shown only once and confirmed by typing its last four characters. The password can be changed, and encryption can be turned off again. A backup is made before the files are converted.
- **"Lanruj is locked" window** at startup, with "I forgot the password", which opens the journal with the recovery key and sets a new password.
- **Vim key scheme** (optional): `j` `k` `gg` `G` `h` `l` `t` `x` `i` `o` `dd` `>>` `<<` `/`, with Esc to leave the writing field.
- **New preferences**: text size, start page, single-page view, the number of moves before "still worth it?" appears, and automatic backups (daily or weekly, in a folder of your choice, keeping the last copies).
- **Export and print**: the current page as a PDF, exactly as it looks and in full even when it scrolls; several days as one PDF; printing; the whole journal as a zip archive.
- Guide chapters for export, encryption and lock.
- **Index**: a manual index where each line has its own page, plus an automatic list of months and tags. Index topics also appear on their days, weeks and months.
- **Links**: web addresses, `[text](address)` and e-mail addresses become links that open with one click.
- **Pictures and files**: attached to a page or under an entry, with names, three sizes, a gallery and a built-in viewer with zoom.
- **Notes under an entry** (Tab and Shift+Tab) and **Go to date** (Ctrl+G).
- **Guide** (F1): every instruction, in chapters, with search.

### Changed
- **The app is now called Lanruj** ("jurnal" written backwards), because the previous name was already used by other apps. The app ID is now `io.github.ThinkRoot99.Lanruj`. On first start, existing data (journal, settings, state, backups, keys and autostart entry) is moved to the new locations once, without overwriting anything.

### Fixed
- No empty gap under small and medium pictures in a maximised window.
- Zoom in the picture viewer works again.
- Links open directly with the default program outside Flatpak.

## [0.1.0] - 2026-11-20

### Added
- **App icon**: a pen nib writing on a dotted page, with small and symbolic versions.
- **Core and the Day page**: quick writing with signs (`.` task, `o` event, `-` note, `*` important, `!` idea), with yesterday and today side by side. Everything is saved as Markdown files.
- **Migration**: unfinished tasks are sorted one by one (today, schedule, drop, keep), at the end of the day, the week and the month.
- Editing and deleting entries, with undo.
- **Month page** with a calendar and monthly tasks, and a Today button.
- **Future log**, with entries that move into their month on the first day of that month.
- **"Move…"** for any entry, and new names in the sidebar.
- **Week page**, with the week plan next to the days of the week.
- **Preferences**: paper pattern and colour, dark mode, migration and language (English and Romanian).
- **System tray** (optional) when the window is closed, and a keyboard shortcuts window.
- **Keyboard selection** of entries: arrows choose, Enter edits, Delete deletes, Ctrl+Enter checks.
- **Collapsible sidebar** (F9), with a fixed width.
- **Search** across the whole journal (Ctrl+F), with filters and accent-insensitive matching.
- **Main menu** with every action that has a key; F10 opens and closes it, and F11 maximises the window.
- **Colours**: coloured text and highlighter, shown directly in the editing field.

### Fixed
- Buttons and Enter stopped working right after start-up, because the window state was released too early.
- The tray icon showed three dots instead of the Lanruj icon.
