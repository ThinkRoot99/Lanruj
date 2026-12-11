// SPDX-License-Identifier: GPL-3.0-or-later
//! Ghidul (F1): toate instrucțiunile, pe capitole, într-o fereastră peste caiet.

use crate::{App, tr};
use adw::prelude::*;
use lanruj_core::Lang;
use std::rc::Rc;

/// (titlu, text) în română și în engleză. Textul e markup Pango (<b>, <i>, <tt>).
const CAPITOLE: [(&str, &str, &str, &str); 22] = [
    (
        "Cum începi",
        "<b>Prima pornire</b>: Lanruj te întreabă limba, hârtia, fontul și mărimea scrisului și dacă vrei jurnalul criptat (cu parolă și cheie de recuperare), apoi deschide ziua de azi cu un mic exemplu al semnelor, pe care îl poți șterge. Toate se pot schimba apoi din Setări.\n\nO zi obișnuită cu Lanruj:\n\n         <b>1.</b> Deschizi aplicația: ești pe ziua de azi, cu cursorul pe rândul de scris, chiar sub ultima intrare.\n         <b>2.</b> Scrii ce ai de făcut, câte un rând, și apeși Enter după fiecare: <tt>. Sună la bancă</tt>,          <tt>o 18:00 Cină cu familia</tt>, <tt>- Prima zăpadă</tt>.\n         <b>3.</b> Când termini o sarcină, dai clic pe punctul din fața ei: devine ×.\n         <b>4.</b> Ca să adaugi o notiță sub o intrare (de exemplu „frig, dar senin” sub „Plimbare”), o scrii pe rândul de scris,          apoi o alegi cu ↑ și apeși <b>Tab</b>: trece sub intrarea de deasupra.\n         <b>5.</b> Vrei să schimbi ceva? Dublu clic pe intrare (sau clic dreapta → Editează).\n         <b>6.</b> Seara, Lanruj îți arată ce n-ai terminat: alegi mâine, altă zi, renunț sau o las (vezi Migrarea).\n         <b>7.</b> Sub zi pui etichete și nota zilei; cu agrafa de la capătul rândului de scris, poze.\n\n         Pentru lucruri care nu țin de o zi anume: planul săptămânii, lista lunii, Planurile pentru lunile care vin          și Indexul pentru ce vrei să găsești ușor mai târziu.",
        "Getting started",
        "<b>First start</b>: Lanruj asks for the language, the paper, the font and text size, and whether you want the journal encrypted (with a password and a recovery key), then opens today with a small example of the signs, which you can delete. All of it can be changed later in Preferences.\n\nA usual day with Lanruj:\n\n         <b>1.</b> Open the app: you are on today, with the cursor on the writing line, right under the last entry.\n         <b>2.</b> Write what you have to do, one line at a time, pressing Enter after each: <tt>. Call the bank</tt>,          <tt>o 18:00 Family dinner</tt>, <tt>- First snow</tt>.\n         <b>3.</b> When you finish a task, click the dot in front of it: it becomes ×.\n         <b>4.</b> To add a note under an entry (for example \"cold but clear\" under \"Walk\"), write it on the writing line,          select it with ↑ and press <b>Tab</b>: it goes under the entry above.\n         <b>5.</b> Want to change something? Double-click the entry (or right-click → Edit).\n         <b>6.</b> In the evening, Lanruj shows what you didn't finish: choose tomorrow, another day, drop or keep (see Migration).\n         <b>7.</b> Under the day add tags and the day rating; with the paperclip at the end of the writing line, pictures.\n\n         For things that don't belong to a day: the week's plan, the month's list, the future log for the coming months,          and the Index for what you want to find easily later.",
    ),
    (
        "Pe scurt",
        "Lanruj e un jurnal în stilul metodei Bullet Journal: scrii scurt, cu semne, și muți ce n-ai terminat.\n\n\
         • <b>Pagina zilei</b> - ce faci azi; alături, ziua de ieri.\n\
         • <b>Jurnal</b> - ce ai trăit și ce gândești, scris pe larg, ca într-un caiet.\n\
         • <b>Pagina săptămânii</b> - planul săptămânii și cele 7 zile pe scurt.\n\
         • <b>Pagina lunii</b> - calendarul lunii și sarcinile ei.\n\
         • <b>Planuri</b> - lunile care vin.\n\
         • <b>Index</b> - zilele și lucrurile de care vrei să-ți amintești.\n\n\
         Totul se salvează imediat, în fișiere Markdown obișnuite.",
        "Short version",
        "Lanruj is a journal in the Bullet Journal style: write short, with signs, and move what you didn't finish.\n\n\
         • <b>Day</b> - what you do today; next to it, yesterday.\n\
         • <b>Journal</b> - what you lived and what you think, written at length, as in a notebook.\n\
         • <b>Week</b> - the week's plan and the 7 days at a glance.\n\
         • <b>Month</b> - the month's calendar and tasks.\n\
         • <b>Future log</b> - the coming months.\n\
         • <b>Index</b> - the days and things you want to remember.\n\n\
         Everything is saved at once, in plain Markdown files.",
    ),
    (
        "Jurnalul",
        "<b>Jurnalul</b> (în bara laterală, sub Pagina zilei) e locul în care scrii pe larg, ca într-un caiet: ce s-a întâmplat, ce ai simțit, ce gândești. Fiecare zi are fișierul ei, <tt>jurnal/2026/2026-11-21.md</tt>, și se salvează singur, la o clipă după ce scrii. Cu săgețile din antet sau cu calendarul treci la altă zi.\n\n\
         <b>Scrisul</b>: selectezi textul și alegi din bară îngroșat (Ctrl+B), cursiv (Ctrl+I), subliniat (Ctrl+U) sau tăiat (Ctrl+D), o culoare a textului sau un marker (butonul A cu linia galbenă; Ctrl+Shift+G deschide meniul, din care alegi cu săgețile; Ctrl+Shift+H pune markerul galben). Fără selecție, butonul se aplică pe ce scrii mai departe; culorile, pe cuvântul de la cursor. Ctrl+Space scoate formatarea. Ctrl+Z anulează.\n\n\
         <b>Fontul</b> (butonul Aa sau Ctrl+Shift+F): fiecare bucată de text poate avea alt font - un rând cu Caveat, altul cu Lora, un titlu cu Patrick Hand. Se pune pe textul selectat sau, fără selecție, pe tot rândul; „Fontul din setări” îl scoate. Fontul ales aici e doar al jurnalului; restul aplicației păstrează fontul din Setări.\n\n\
         <b>Mărimea</b> (tot în meniul Aa): o bucată de text sau un rând poate fi Mic, Normal, Mare, Foarte mare sau Uriaș (Ctrl+] și Ctrl+[); tot jurnalul poate fi mai mare sau mai mic decât restul aplicației (Ctrl+plus, Ctrl+minus, Ctrl+0 înapoi la 100%). Restul aplicației păstrează mărimea din Setări.\n\n\
         <b>Rândurile</b>: primul buton din bară arată felul rândului - text, titlu (Ctrl+Shift+T), subtitlu (Ctrl+Shift+S) sau citat (Ctrl+Shift+Q) - și îl schimbă. Meniul listelor are trei feluri: cu buline (Ctrl+Shift+8), numerotate (Ctrl+Shift+7) și cu căsuțe (Ctrl+Shift+9; Ctrl+Enter sau un clic bifează). Enter continuă lista. <b>Tab</b> face din rând o sublistă, <b>Shift+Tab</b> îl întoarce un nivel mai sus; Enter pe un rând gol urcă și el un nivel, iar la primul nivel termină lista; Backspace chiar după semn face la fel. Listele numerotate merg pe niveluri: 2, 2.1, 2.1.1, apoi 3.\n\n\
         <b>Ora</b> (meniul „+” sau Ctrl+Shift+O): când scrii de mai multe ori în aceeași zi, fiecare scriere începe cu ora ei.\n\n\
         <b>Legăturile</b>: adresele scrise sau lipite (<tt>https://…</tt>, <tt>www.…</tt>, e-mail) devin legături singure. „Legătură web” din meniul „+” (Ctrl+K) pune o adresă pe textul selectat - un cuvânt sau o propoziție; fără selecție, cere textul și adresa; în interiorul unei legături, o schimbă sau o scoate. „Legătură în Lanruj” (Ctrl+L) leagă textul selectat - un cuvânt, o propoziție sau un paragraf întreg - de o zi, de un rând anume (sarcină, eveniment, notă), de planul săptămânii, de pagina lunii, de Planuri, de Index sau de Monitorizare. Legăturile se deschid cu Ctrl+clic.\n\n\
         <b>Pe hârtie</b>: Ctrl+P tipărește jurnalul zilei deschise, iar Ctrl+Shift+E îl salvează ca PDF - textul e așezat pe foi A4, cu fonturile, culorile, titlurile și listele lui, pe câte foi e nevoie.\n\n\
         <b>Și invers</b>: un rând legat din jurnal are pe pagina lui un semn mic; un clic pe el deschide ziua de jurnal care vorbește despre el. Monitorizarea arată jos ce zile din jurnal o pomenesc. Din meniul oricărui rând (clic dreapta), „Scrie în jurnal despre asta” deschide jurnalul de azi cu o legătură spre rând, gata de scris.",
        "The journal",
        "<b>The journal</b> (in the sidebar, under Day) is where you write at length, as in a notebook: what happened, what you felt, what you think. Every day has its own file, <tt>jurnal/2026/2026-11-21.md</tt>, and it saves itself a moment after you write. Use the arrows in the header or the calendar to go to another day.\n\n\
         <b>Writing</b>: select the text and choose bold (Ctrl+B), italic (Ctrl+I), underline (Ctrl+U) or strikethrough (Ctrl+D), a text color or a marker (the A button with the yellow line; Ctrl+Shift+G opens the menu, where you pick with the arrows; Ctrl+Shift+H adds the yellow marker). With no selection, the button applies to what you type next; colors apply to the word at the cursor. Ctrl+Space clears the formatting. Ctrl+Z undoes.\n\n\
         <b>The font</b> (the Aa button or Ctrl+Shift+F): every piece of text can have its own font - one line in Caveat, another in Lora, a heading in Patrick Hand. It goes on the selected text or, with no selection, on the whole line; \"The font from Preferences\" removes it. The font chosen here belongs to the journal only; the rest of the app keeps the font from Preferences.\n\n\
         <b>The size</b> (also in the Aa menu): a piece of text or a line can be Small, Normal, Large, Larger or Huge (Ctrl+] and Ctrl+[); the whole journal can be larger or smaller than the rest of the app (Ctrl+plus, Ctrl+minus, Ctrl+0 back to 100%). The rest of the app keeps the size from Preferences.\n\n\
         <b>Lines</b>: the first button in the bar shows what the line is - text, heading (Ctrl+Shift+T), subheading (Ctrl+Shift+S) or quote (Ctrl+Shift+Q) - and changes it. The list menu has three kinds: bulleted (Ctrl+Shift+8), numbered (Ctrl+Shift+7) and checklists (Ctrl+Shift+9; Ctrl+Enter or a click ticks). Enter continues the list. <b>Tab</b> makes the line a sub-list, <b>Shift+Tab</b> takes it back one level; Enter on an empty line also goes up one level, and on the first level ends the list; Backspace right after the sign does the same. Numbered lists follow the levels: 2, 2.1, 2.1.1, then 3.\n\n\
         <b>The time</b> (the + menu or Ctrl+Shift+O): when you write several times on the same day, each entry starts with its time.\n\n\
         <b>Links</b>: typed or pasted addresses (<tt>https://…</tt>, <tt>www.…</tt>, e-mail) become links by themselves. \"Web link\" in the + menu (Ctrl+K) puts an address on the selected text - a word or a sentence; with no selection, it asks for the text and the address; inside a link, it changes or removes it. \"Link inside Lanruj\" (Ctrl+L) links the selected text - a word, a sentence or a whole paragraph - to a day, to a specific entry (task, event, note), to the week plan, the month page, the future log, the Index or Tracking. Open links with Ctrl+click.\n\n\
         <b>On paper</b>: Ctrl+P prints the open day's journal and Ctrl+Shift+E saves it as PDF - the text is laid out on A4 sheets, with its fonts, colors, headings and lists, on as many sheets as needed.\n\n\
         <b>And the other way round</b>: an entry linked from the journal shows a small sign on its page; click it to open the journal day that talks about it. Tracking shows at the bottom which journal days mention it. From any entry's menu (right-click), \"Write about it in the journal\" opens today's journal with a link to the entry, ready to write.",
    ),
    (
        "Scrierea rapidă",
        "Scrii direct în pagină, pe <b>rândul de scris</b> de după ultima intrare, și apeși <b>Enter</b>: intrarea apare, iar cursorul trece pe rândul următor. Semnul de la început spune ce e:\n\n\
         <tt>. </tt> sarcină, de exemplu <tt>. Sună la bancă</tt>\n\
         <tt>o </tt> eveniment, cu ora dacă vrei: <tt>o 10:00 Dentist</tt>\n\
         <tt>- </tt> notă: <tt>- A plouat toată ziua</tt>\n\
         fără semn: tot notă\n\n\
         După semn: <tt>*</tt> pentru important (★), <tt>!</tt> pentru idee, de exemplu <tt>. * Trimite raportul</tt>.\n\n\
         <b>Unde scrii</b>: în Pagina zilei, pe pagina din dreapta; în Pagina săptămânii, sub planul din stânga; \
         în Pagina lunii, sub sarcinile din dreapta, iar în calendar cu dublu clic pe o zi; în Planuri, fiecare lună are \
         rândul ei de scris, iar ziua stă la început: <tt>. 15 Revizia mașinii</tt>; în pagina unui rând din index, pe pagina din stânga.\n\n\
         <b>Notițe sub o intrare</b>: alegi intrarea cu ↑ ↓ (sau o editezi) și apeși <b>Tab</b>; trece sub cea de deasupra. \
         <b>Shift+Tab</b> o scoate înapoi. La fel din clic dreapta.",
        "Quick writing",
        "Write straight on the page, on the <b>writing line</b> after the last entry, and press <b>Enter</b>: the entry appears and the cursor moves to the next line. The sign at the start says what it is:\n\n\
         <tt>. </tt> task, for example <tt>. Call the bank</tt>\n\
         <tt>o </tt> event, with a time if you like: <tt>o 10:00 Dentist</tt>\n\
         <tt>- </tt> note: <tt>- Rained all day</tt>\n\
         no sign: also a note\n\n\
         After the sign: <tt>*</tt> for important (★), <tt>!</tt> for an idea, for example <tt>. * Send the report</tt>.\n\
         <b>Where to write</b>: on the Day page, on the right-hand page; on the Week page, under the plan on the left; \
         on the Month page, under the tasks on the right, and in the calendar by double-clicking a day; in the future log, each month \
         has its own writing line, with the day first: <tt>. 15 Car service</tt>; on an index line's page, on the left-hand page.\n\n\
         <b>Notes under an entry</b>: select the entry with ↑ ↓ (or edit it) and press <b>Tab</b>; it goes under the one above. \
         <b>Shift+Tab</b> takes it back out. The same from the right-click menu.",
    ),
    (
        "Semnele",
        "• sarcină de făcut   × făcută   ○ eveniment   – notă\n\
         &gt; mutată pe pagina următoare   &lt; programată în altă parte   <s>tăiată</s> renunțată\n\
         ★ importantă   ! idee\n\n\
         Un clic pe semnul unei sarcini o bifează. <b>↻2</b> arată de câte ori a fost mutată; de la a treia \
         mutare (se poate schimba în Setări) apare <b>„mai merită?”</b>, ca să nu amâni la nesfârșit.",
        "Signs",
        "• task to do   × done   ○ event   – note\n\
         &gt; moved to the next page   &lt; scheduled elsewhere   <s>crossed out</s> dropped\n\
         ★ important   ! idea\n\n\
         Click a task's sign to check it. <b>↻2</b> shows how many times it was moved; from the third move on (changeable in Preferences), \
         <b>\"still worth it?\"</b> appears, so you don't postpone forever.",
    ),
    (
        "Paginile",
        "<b>Pagina zilei</b>: săgețile din antet (Alt+← →) merg de la o zi la alta; <b>Azi</b> (Alt+Home) te aduce înapoi. În celelalte secțiuni, <b>Azi</b> deschide jurnalul de azi, săptămâna aceasta sau luna aceasta, fără să schimbe secțiunea. \
         Calendarul mic din bara laterală deschide orice zi; zilele scrise sunt colorate.\n\n\
         <b>Pagina săptămânii</b>: în stânga planul (ce vrei să faci săptămâna asta), în dreapta zilele pe scurt; clic pe o zi o deschide.\n\n\
         <b>Pagina lunii</b>: calendarul (dublu clic pe o zi ca să scrii ce e atunci) și sarcinile lunii.\n\n\
         <b>Planuri</b>: lunile care vin, două câte două. La începutul lunii, ce ai scris acolo trece singur în pagina lunii.\n\n\
         <b>Index</b>: rândurile tale (+ Adaugă în index sau Ctrl+I din orice zi) și, automat, lunile și etichetele. \
         Fiecare rând din index are pagina lui (de exemplu „Concediu”), în care scrii ce ține de el; rândurile care încep cu o dată \
         (<tt>26.11 Delfinariu</tt>) apar și în ziua aceea. Pe zilele din interval apare banda „Concediu · ziua 1 din 8”.",
        "Pages",
        "<b>Day</b>: the arrows in the header (Alt+← →) go from day to day; <b>Today</b> (Alt+Home) brings you back. In the other sections, <b>Today</b> opens today's journal, this week or this month, without leaving the section. \
         The small calendar in the sidebar opens any day; written days are colored.\n\n\
         <b>Week</b>: the plan on the left (what you want to do this week), the days at a glance on the right; click a day to open it.\n\n\
         <b>Month</b>: the calendar (double-click a day to write what's on) and the month's tasks.\n\n\
         <b>Future log</b>: the coming months, two at a time. At the start of the month, what you wrote there moves to the month's page.\n\n\
         <b>Index</b>: your lines (+ Add to index, or Ctrl+I from any day) and, automatically, months and tags. \
         Each index line has its own page (for example \"Holiday\"); lines there that start with a date \
         (<tt>26.11 Dolphinarium</tt>) also show on that day, and the days in range show \"Holiday · day 1 of 8\".",
    ),
    (
        "Migrarea",
        "Seara (de la ora din setări, implicit 21:00) Lanruj îți arată pe rând sarcinile neterminate ale zilei. Pentru fiecare alegi:\n\n\
         <b>M</b> sau Enter - mâine   <b>P</b> - programează (o zi, lista unei luni, Planuri, planul săptămânii)\n\
         <b>R</b> - renunț   <b>L</b> - o las azi   ↑ ↓ - altă sarcină   Esc - mai târziu\n\n\
         La fel, la început de lună pentru lista lunii și lunea pentru planul săptămânii. Oricând: butonul <b>Migrează</b> (Ctrl+M). \
         Te poți răzgândi: alegi din nou și copia de pe pagina nouă dispare.",
        "Migration",
        "In the evening (from the hour in preferences, 9 pm by default) Lanruj shows the day's unfinished tasks one by one. For each you choose:\n\n\
         <b>M</b> or Enter - tomorrow   <b>P</b> - schedule (a day, a month's list, the future log, a week's plan)\n\
         <b>R</b> - drop   <b>L</b> - keep today   ↑ ↓ - another task   Esc - later\n\n\
         The same at the start of a month for its list, and on Mondays for the week's plan. Any time: the <b>Migrate</b> button (Ctrl+M). \
         You can change your mind: choose again and the copy on the new page goes away.",
    ),
    (
        "Editare, mutare, ștergere",
        "<b>Cum editezi o intrare</b>\n\
         <b>1.</b> Dublu clic pe ea (sau o alegi cu ↑ ↓ și apeși Enter; sau clic dreapta → Editează).\n\
         <b>2.</b> Rândul devine un câmp, cu semnul de la început: <tt>. </tt> sarcină, <tt>o </tt> eveniment, <tt>- </tt> notă.\n\
         <b>3.</b> Schimbi textul. Schimbând semnul, o notă devine sarcină sau eveniment (<tt>- dentist</tt> → <tt>. dentist</tt>).\n\
         <b>4.</b> <b>Enter</b> salvează, <b>Esc</b> renunță.\n\n\
         <b>Clic dreapta</b> pe o intrare deschide meniul ei: Editează, <b>Mută…</b>, Culoare…, Adaugă poze sau fișiere…, \
         Sub intrarea de deasupra (Tab), Scoate de sub ea (Shift+Tab), Șterge. Dacă intrarea are legături, sus apar și \
         „Deschide …” / „Scrie la …”.\n\n\
         <b>Mută…</b> duce intrarea pe altă pagină: azi, mâine, planul săptămânii acesteia sau al celei viitoare, lista lunii acesteia \
         sau viitoare, o lună din Planuri ori o zi anume din calendar. O sarcină lasă urma ei (&lt;); notele și evenimentele pleacă de tot, \
         cu tot ce au dedesubt.\n\n\
         <b>Șterge</b> scoate intrarea cu notițele și pozele ei; jos apare <b>Anulează</b>, dacă te-ai răzgândit.\n\n\
         <b>Din tastatură</b>: ↑ de pe rândul de scris alege ultima intrare; ↑ ↓ între intrări; Enter editează; Ctrl+Enter bifează; \
         Tab / Shift+Tab mută sub / scoate; Delete șterge; Esc te întoarce pe rândul de scris.",
        "Edit, move, delete",
        "<b>How to edit an entry</b>\n\
         <b>1.</b> Double-click it (or select it with ↑ ↓ and press Enter; or right-click → Edit).\n\
         <b>2.</b> The line becomes a field, with the leading sign: <tt>. </tt> task, <tt>o </tt> event, <tt>- </tt> note.\n\
         <b>3.</b> Change the text. Changing the sign turns a note into a task or an event (<tt>- dentist</tt> → <tt>. dentist</tt>).\n\
         <b>4.</b> <b>Enter</b> saves, <b>Esc</b> cancels.\n\n\
         <b>Right-click</b> an entry for its menu: Edit, <b>Move…</b>, Color…, Add pictures or files…, \
         Under the entry above (Tab), Out from under it (Shift+Tab), Delete. If the entry has links, \"Open …\" / \"Write to …\" appear on top.\n\n\
         <b>Move…</b> takes the entry to another page: today, tomorrow, this or next week's plan, this or next month's list, \
         a future log month or a specific day. A task leaves its trace (&lt;); notes and events leave entirely, with everything under them.\n\n\
         <b>Delete</b> removes the entry with its notes and pictures; <b>Undo</b> appears at the bottom if you change your mind.\n\n\
         <b>Keyboard</b>: ↑ from the writing line selects the last entry; ↑ ↓ between entries; Enter edits; Ctrl+Enter checks; \
         Tab / Shift+Tab indent / outdent; Delete deletes; Esc goes back to the writing line.",
    ),
    (
        "Culori și legături",
        "<b>Cum colorezi o bucată de text</b>\n\
         <b>1.</b> Intri în editare (dublu clic pe intrare).\n\
         <b>2.</b> Selectezi cu mouse-ul (sau cu Shift+săgeți) cuvintele pe care le vrei colorate.\n\
         <b>3.</b> În bara de sub câmp apeși un <b>A</b> colorat (culoarea textului) sau un pătrat colorat (marker, ca fundal).\n\
         <b>4.</b> Enter salvează.\n\
         Fără selecție, culoarea se pune pe tot textul. Butonul cu ✕ scoate culorile de pe selecție (sau de pe tot).\n\n\
         <b>Toată intrarea deodată</b>: clic dreapta → Culoare… și alegi.\n\n\
         <b>Legături</b>\n\
         • O adresă scrisă (<tt>https://…</tt>) sau o adresă de e-mail devine singură legătură.\n\
         • Pe un cuvânt: în editare îl selectezi, apeși 🔗 din bară (sau <b>Ctrl+K</b>), lipești adresa și apeși Enter. \
         Poți scrie scurt, <tt>exemplu.ro</tt>; Lanruj adaugă <tt>https://</tt>.\n\
         • „Scoate legătura” din aceeași fereastră o scoate de pe textul selectat.\n\
         • Clic pe o legătură o deschide în browser (sau în programul de e-mail).\n\n\
         Noaptea, culorile se luminează singure, ca să se vadă pe hârtia întunecată.",
        "Colors and links",
        "<b>How to color some text</b>\n\
         <b>1.</b> Start editing (double-click the entry).\n\
         <b>2.</b> Select the words with the mouse (or Shift+arrows).\n\
         <b>3.</b> In the bar under the field, press a colored <b>A</b> (text color) or a colored square (marker, as background).\n\
         <b>4.</b> Enter saves.\n\
         With no selection, the color goes on all the text. The ✕ button removes colors from the selection (or from everything).\n\n\
         <b>The whole entry at once</b>: right-click → Color… and pick.\n\n\
         <b>Links</b>\n\
         • A written web address (<tt>https://…</tt>) or e-mail address becomes a link by itself.\n\
         • On a word: while editing, select it, press 🔗 in the bar (or <b>Ctrl+K</b>), paste the address and press Enter. \
         You can type it short, <tt>example.com</tt>; Lanruj adds <tt>https://</tt>.\n\
         • \"Remove link\" in the same window removes it from the selected text.\n\
         • Click a link to open it in the browser (or the e-mail program).\n\n\
         In dark mode, colors brighten by themselves so they show on dark paper.",
    ),
    (
        "Indexul",
        "<b>Adaugi</b> un rând cu <b>+ Adaugă în index</b> sau, din orice zi, cu <b>Ctrl+I</b>: scrii titlul (de exemplu „Concediu”), \
         alegi ziua și, dacă bifezi „Mai multe zile”, ziua de sfârșit.\n\
         <b>Clic</b> pe rând deschide <b>pagina lui</b>: în stânga scrii ce ține de el (ce vizitezi, unde te cazezi), în dreapta vezi zilele lui pe scurt.\n\
         <b>Clic dreapta</b> pe rând: <b>Editează</b> (titlul și zilele) sau <b>Scoate din index</b>.\n\
         Rândurile din pagina lui care încep cu o dată (<tt>26.11 Delfinariu</tt>, <tt>26.11.2026 …</tt> sau doar <tt>26 …</tt>) \
         apar și în ziua aceea, sub banda „Concediu · ziua 4 din 8”.\n\
         <b>Din jurnal</b>: selectezi un text (o propoziție, un titlu), apeși butonul cu calendarul (Ctrl+L) și, la <b>Index</b>, alegi \
         <b>+ Intrare nouă în Index</b> (titlul pornește cu textul selectat; îl schimbi cum vrei) sau o intrare care există deja. \
         O intrare strânge oricâte locuri din jurnal: apar sub titlul ei, în Index, și pe pagina ei, la „Pomenită în jurnal”; clicul pe unul \
         deschide jurnalul exact acolo, cu textul selectat. Schimbarea titlului din Index nu schimbă jurnalul.\n\
         În dreapta Indexului, automat: lunile cu zilele scrise și etichetele cu zilele lor (pagina zilei sau jurnalul ei).\n\n\
         <b>Calendarul lunii</b> (în Pagina lunii): dublu clic pe o zi și scrii ce e atunci; mai multe lucruri pe aceeași zi \
         le desparți cu punct și virgulă (<tt>;</tt>); dacă golești textul, rândul zilei dispare. Clic pe număr deschide ziua.",
        "The Index",
        "<b>Add</b> a line with <b>+ Add to index</b> or, from any day, with <b>Ctrl+I</b>: type the title (for example \"Holiday\"), \
         pick the day and, if you tick \"Several days\", the last day.\n\
         <b>Click</b> the line to open <b>its page</b>: on the left write what belongs to it (what you visit, where you stay), on the right see its days.\n\
         <b>Right-click</b> the line: <b>Edit</b> (title and days) or <b>Remove from index</b>.\n\
         Lines on its page that start with a date (<tt>26.11 Dolphinarium</tt>, <tt>26.11.2026 …</tt> or just <tt>26 …</tt>) \
         also show on that day, under the band \"Holiday · day 4 of 8\".\n\
         <b>From the journal</b>: select some text (a sentence, a heading), press the calendar button (Ctrl+L) and, under <b>Index</b>, choose \
         <b>+ New Index entry</b> (the title starts as the selected text; change it as you like) or an entry that already exists. \
         An entry gathers any number of journal places: they show under its title in the Index, and on its page, under \"Mentioned in the journal\"; \
         clicking one opens the journal at that exact place, with the text selected. Changing the title in the Index never changes the journal.\n\
         On the right of the Index, automatically: months with written days and tags with their days (the day's page or its journal).\n\n\
         <b>Month calendar</b> (Month page): double-click a day and write what's on; separate several things on the same day \
         with <tt>;</tt>; empty the text to remove the day's line. Click the number to open the day.",
    ),
    (
        "Poze și fișiere",
        "Agrafa de la capătul rândului de scris adaugă poze și fișiere; le poți și trage în pagină. Trase peste o intrare (sau clic dreapta pe ea → \
         Adaugă poze…) se leagă de ea și o urmează când o muți.\n\n\
         Clic dreapta pe o poză: numele, mărimea (mică, medie, mare), Leagă de…, Scoate din pagină. \
         Mai multe poze una după alta se arată ca galerie. Clic pe o poză o mărește: + − sau rotița pentru zoom, ← → pentru celelalte, Esc închide.\n\n\
         Pozele mari se micșorează la copiere; originalul tău rămâne neatins.",
        "Pictures and files",
        "The paperclip at the end of the writing line adds pictures and files; you can also drag them onto the page. Dropped on an entry \
         (or right-click it → Add pictures…) they belong to it and follow it when you move it.\n\n\
         Right-click a picture: name, size (small, medium, large), Link to…, Remove from the page. \
         Several pictures in a row show as a gallery. Click a picture to enlarge it: + − or the wheel to zoom, ← → for the others, Esc closes.\n\n\
         Big pictures are scaled down when copied; your original stays untouched.",
    ),
    (
        "Monitorizarea",
        "<b>Monitorizarea</b>, din bara laterală, are activitățile, somnul și serviciul, lună de lună. Săgețile din antet (sau Alt+← →) schimbă luna.\n\n\
         <b>Activități</b>: apasă <b>Activitate nouă</b>, scrie numele și alege cum se notează: cu o <b>bifă</b> (cafea, făcut patul), cu un <b>număr</b> (flotări; apă, cu unitatea „pahare”) sau cu <b>timp</b>. \
         La timpul în secunde (plank), 44 înseamnă 44 de secunde, iar 1:30 un minut și jumătate; la cel în minute (citit, mers), 44 înseamnă 44 de minute, iar 1:30 o oră și jumătate. \
         În loc de cantitate poți scrie <b>x</b>, de exemplu când nu știi câte pahare ai băut; ce înseamnă x alegi la fiecare activitate. Zilele cu x se numără separat.\n\n\
         Clic pe numele unei activități: o editezi, o muți sau o scoți. La editare, ce ai notat se păstrează și alegi în ce luni se aplică schimbarea. Lista trece singură în lunile următoare.\n\n\
         <b>File</b>: cu „+” strângi activitățile pe file (Sănătate, Sport…). Tragi o activitate pe o filă ca s-o muți acolo; clic dreapta pe o filă: o redenumești, o muți sau o scoți. „Toate” le arată pe toate. \
         Dacă nu încap pe lățime, grila se derulează în lateral (bara de jos sau Shift și rotița).\n\n\
         <b>Somn</b>: pentru fiecare zi scrii cât ai dormit noaptea și cât ziua (7:30, 7,5 sau 45m), apoi Enter: de la noapte treci la ziua aceleiași zile, iar de la zi rămâi pe loc. \
         În dreapta, graficul lunii se face singur: noaptea cu albastru, ziua cu ocru deasupra, plus totalurile și mediile.\n\n\
         <b>Serviciu</b>: clic pe o zi pentru <b>Serviciu</b> (24 de ore), <b>Rezervă</b>, <b>Concediu</b> sau <b>Liber</b>; tot în meniu scrii o <b>notă</b> pentru zi \
         și adaugi <b>ore suplimentare</b> (de exemplu 08:00-12:00), cu notă dacă vrei. Cu tastatura, pe ziua aleasă: S, R, C, O, Delete. \
         În dreapta: zilele de serviciu și de rezervă, orele suplimentare, zilele de concediu și totalul orelor lucrate. \
         Notele lunii apar toate sub totaluri. Ce ai trecut aici, cu notele, apare și în pagina zilei, în zilele săptămânii și în calendarul lunii; un clic pe casetă te aduce înapoi aici.\n\n\
         <b>Pe hârtie</b>: în Monitorizare, Ctrl+P tipărește luna pe foi A4 (activitățile și somnul cu graficul; serviciul cu calendarul, totalurile și notele), \
         iar „Pagina ca PDF” (Ctrl+Shift+E) le salvează ca PDF. Zilele care n-au venit rămân goale, ca să le completezi de mână.\n\n\
         Luna stă în <tt>monitorizare/2026-11.md</tt>, ca text simplu.",
        "Tracking",
        "<b>Tracking</b>, in the sidebar, has your activities, sleep and work, month by month. The arrows in the header (or Alt+← →) change the month.\n\n\
         <b>Activities</b>: press <b>New activity</b>, type the name and choose how it is entered: with a <b>tick</b> (coffee, making the bed), a <b>number</b> (push-ups; water, with the unit \"glasses\") or a <b>time</b>. \
         For time in seconds (plank), 44 means 44 seconds and 1:30 a minute and a half; for time in minutes (reading, walking), 44 means 44 minutes and 1:30 an hour and a half. \
         Instead of an amount you can type <b>x</b>, for example when you do not know how many glasses you drank; you choose what x means for each activity. Days with x are counted separately.\n\n\
         Click an activity's name to edit, move or remove it. Editing keeps what you entered, and you choose the months it applies to. The list carries over to the next months.\n\n\
         <b>Tabs</b>: with \"+\" you keep activities together in tabs (Health, Sport…). Drag an activity onto a tab to move it there; right-click a tab to rename, move or remove it. \"All\" shows every activity. \
         When they do not fit, the grid scrolls sideways (the bar at the bottom, or Shift and the mouse wheel).\n\n\
         <b>Sleep</b>: for each day, type how long you slept at night and during the day (7:30, 7.5 or 45m), then Enter: from night you move to the same day's daytime box, and from there you stay put. \
         On the right, the month's chart draws itself: night in blue, daytime sleep in ochre on top, plus the totals and averages.\n\n\
         <b>Work</b>: click a day for <b>Duty</b> (24 hours), <b>Standby</b>, <b>Leave</b> or <b>Free</b>; in the same menu write a <b>note</b> for the day \
         and add <b>overtime</b> (for example 08:00-12:00), with a note if you like. With the keyboard, on the chosen day: D, S, L, O, Delete. \
         On the right: duty and standby days, overtime, leave days and total hours worked. \
         All of the month's notes are listed under the totals. What you enter here, notes included, also appears on the day page, on the week's days and in the month calendar; clicking it brings you back here.\n\n\
         <b>On paper</b>: in Tracking, Ctrl+P prints the month on A4 sheets (activities and sleep with the chart; work with the calendar, totals and notes), \
         and \"Page as PDF\" (Ctrl+Shift+E) saves them as a PDF. Days still to come stay empty, so you can fill them in by hand.\n\n\
         The month is stored in <tt>monitorizare/2026-11.md</tt> as plain text.",
    ),
    (
        "Etichete și nota zilei",
        "Sub fiecare zi: <b>+ etichetă</b> (mai multe, despărțite prin virgulă, sau alese din cele folosite deja; clic pe una o scoate) \
         și <b>nota zilei</b>, cinci puncte de la 1 la 5. Și jurnalul zilei are etichetele lui, sub foaie. \
         Etichetele apar în Index, fiecare cu zilele ei; cele din jurnal au în față iconița jurnalului.",
        "Tags and day rating",
        "Under each day: <b>+ tag</b> (several, comma-separated, or picked from the ones you already use; click one to remove it) \
         and the <b>day rating</b>, five dots from 1 to 5. The day's journal has its own tags too, under the sheet. \
         Tags appear in the Index, each with its days; the journal ones have the journal icon in front.",
    ),
    (
        "Căutarea",
        "<b>Ctrl+F</b> sau lupa caută peste tot: în zile, liste, planuri, pagini din index, etichete, calendarul lunilor, în <b>jurnal</b>, în <b>bilete</b>, în notele din <b>Monitorizare</b> și în titlurile din <b>Index</b>. Rezultatele sunt grupate pe locuri, cele mai noi primele. \
         Literele mari și diacriticele nu contează („sedinta” găsește „Ședință”). Toate cuvintele scrise trebuie să apară; <tt>„cu mama”</tt> între ghilimele caută exact expresia, iar <tt>-tata</tt> lasă deoparte ce conține cuvântul. \
         Filtrele aleg sarcinile, evenimentele, notițele, ★ sau !, ori doar jurnalul, biletele sau Monitorizarea (fără cuvinte, Jurnal arată toate zilele scrise). \
         <b>Enter</b> deschide primul rezultat, <b>↓</b> trece în listă; un rezultat din jurnal se deschide chiar la rândul găsit, cu cuvântul selectat. Esc închide căutarea.",
        "Search",
        "<b>Ctrl+F</b> or the magnifier searches everywhere: days, lists, plans, index pages, tags, month calendars, the <b>journal</b>, the <b>notes</b>, the notes in <b>Tracking</b> and the <b>Index</b> titles. Results come grouped by place, newest first. \
         Case and accents don't matter. Every word you type must appear; <tt>\"with mum\"</tt> in quotes finds the exact phrase, and <tt>-dad</tt> leaves out what contains the word. \
         The filters pick tasks, events, notes, ★ or !, or only the journal, the notes or Tracking (with no words, Journal lists every written day). \
         <b>Enter</b> opens the first result, <b>↓</b> moves into the list; a journal result opens right at the line found, with the word selected. Esc closes the search.",
    ),
    (
        "Exportul și tipărirea",
        "În <b>☰ → Exportă și tipărește</b>:\n\n\
         <b>Pagina ca PDF</b> (Ctrl+Shift+E): ce vezi acum (ziua deschisă, săptămâna, luna, Planurile, Indexul; în jurnal, textul zilei pe foi A4), \
         cu hârtia și culorile tale, întreagă chiar dacă pe ecran trebuie derulată.\n\
         <b>Mai multe zile ca PDF</b>: alegi de la ce zi până la ce zi (cel mult un an); fiecare zi devine o pagină.\n\
         <b>Tipărește</b> (Ctrl+P): aceleași pagini, prin fereastra de tipărire a calculatorului (de acolo se poate salva și ca PDF).\n\
         <b>Tot jurnalul ca arhivă zip</b>: toate fișierele Markdown și pozele, bune ca copie de siguranță sau ca să le muți pe alt calculator. Alegi „fără parolă” sau „cu parolă” (cel puțin 8 caractere; arhiva se deschide cu parola în 7-Zip sau în managerul de arhive). Un jurnal criptat dă mereu o arhivă cu parolă.\n\n\
         În PDF nu apar câmpul de scris, „+ etichetă” și intrarea aleasă. În timpul migrării sau al căutării nu se poate exporta: termină-le întâi.",
        "Export and print",
        "In <b>☰ → Export and print</b>:\n\n\
         <b>Page as PDF</b> (Ctrl+Shift+E): what you see now (the open day, the week, the month, the future log, the Index; in the journal, the day's text on A4 sheets), \
         with your paper and colors, whole even if it needs scrolling on screen.\n\
         <b>Several days as PDF</b>: pick the first and last day (at most a year); each day becomes a page.\n\
         <b>Print</b> (Ctrl+P): the same pages, through the computer's print window (which can also save as PDF).\n\
         <b>The whole journal as zip</b>: every Markdown file and picture, good as a backup or to move to another computer. Choose \"without a password\" or \"with a password\" (at least 8 characters; the archive opens with it in 7-Zip or the archive manager). An encrypted journal always gives a password-protected archive.\n\n\
         The writing line, \"+ tag\" and the selected entry don't appear in the PDF. During a migration or a search you can't export: finish them first.",
    ),
    (
        "Tastele",
        "Toate tastele sunt în <b>☰ → Ajutor → Scurtături de taste</b> (Ctrl+?). Cele mai folosite: Ctrl+F căutare, Ctrl+M migrare, Ctrl+I în index, Ctrl+G mergi la data, Ctrl+P tipărește, \
         Tab sub intrarea de deasupra, Ctrl+K legătură (la editare), Alt+← → zile, Alt+Home azi, F9 bara laterală, F11 fereastra mare, Shift+F11 ecran complet, Ctrl+N bilet nou, F10 meniul, Ctrl+Q ieșire, F1 ghidul acesta.\n\n\
         <b>Bilet nou</b> (becul din antet sau Ctrl+N): scrii în grabă o idee, ca pe o foaie mică; biletul stă în bara laterală, sub meniu, separat de pagini, până îl ștergi. Îl poți trage pe pagină, unde rămâne lipit, și înapoi în bară; un clic îl editează; clic dreapta: Editează, Lipește pe pagină, Pune în ziua de azi (devine idee în pagină), Șterge. Cu bara strânsă, biletele se deschid din butonul galben cu numărul lor. × îl șterge, cu Anulează jos. Ce scrii nu se pierde dacă închizi fereastra; doar „Renunță” aruncă textul. \
         <b>Ecran complet</b> (butonul de lângă bec sau Shift+F11): doar paginile caietului, pe tot ecranul, fără bara laterală, antet și marginile ferestrei; ieși cu butonul din colț, cu Esc sau cu Shift+F11.\n\n\
         <b>Taste ca în Vim</b> (se pornesc din Setări → Caietul): în afara câmpului de scris, <b>j</b> / <b>k</b> aleg intrarea de dedesubt / de deasupra, \
         <b>gg</b> / <b>G</b> prima / ultima, <b>h</b> / <b>l</b> pagina de dinainte / de după, <b>t</b> azi, <b>x</b> bifează, <b>i</b> editează, \
         <b>o</b> scrie o intrare nouă, <b>dd</b> șterge, <b>&gt;&gt;</b> / <b>&lt;&lt;</b> pune sub cea de deasupra / scoate, <b>/</b> caută. \
         <b>Esc</b> te scoate din câmpul de scris înapoi la intrări.",
        "Keys",
        "All keys are in <b>☰ → Help → Keyboard Shortcuts</b> (Ctrl+?). The most used: Ctrl+F search, Ctrl+M migrate, Ctrl+I index, Ctrl+G go to date, Ctrl+P print, \
         Tab under the entry above, Ctrl+K link (while editing), Alt+← → days, Alt+Home today, F9 sidebar, F11 maximize, Shift+F11 full screen, Ctrl+N new note, F10 menu, Ctrl+Q quit, F1 this guide.\n\n\
         <b>New note</b> (the light bulb in the header or Ctrl+N): jot an idea down quickly, like on a small slip of paper; the note stays in the sidebar, under the menu, apart from the pages, until you delete it. You can drag it onto the page, where it stays stuck, and back to the sidebar; click to edit; right-click: Edit, Stick on the page, Put into today's page (it becomes an idea in the page), Delete. With the sidebar collapsed, the notes open from the yellow button with their number. × deletes it, with Undo at the bottom. What you type is kept if you close the window; only \"Discard\" throws it away. \
         <b>Full screen</b> (the button next to the bulb or Shift+F11): only the notebook pages, on the whole screen, without the sidebar, header and window borders; leave with the button in the corner, Esc or Shift+F11.\n\n\
         <b>Vim keys</b> (turned on in Preferences → Notebook): outside the writing line, <b>j</b> / <b>k</b> select the entry below / above, \
         <b>gg</b> / <b>G</b> the first / last, <b>h</b> / <b>l</b> the previous / next page, <b>t</b> today, <b>x</b> check, <b>i</b> edit, \
         <b>o</b> write a new entry, <b>dd</b> delete, <b>&gt;&gt;</b> / <b>&lt;&lt;</b> indent / outdent, <b>/</b> search. \
         <b>Esc</b> takes you out of the writing line back to the entries.",
    ),
    (
        "Unde stă jurnalul",
        "Totul stă în dosarul ascuns <tt>~/.lanruj</tt>, în fișiere Markdown pe care le poți citi și fără aplicație: \
         <tt>2026/11/2026-11-21.md</tt> (o zi), <tt>2026/11/luna.md</tt>, <tt>viitor.md</tt>, <tt>index.md</tt>, \
         <tt>pagini/</tt>, jurnalul în <tt>jurnal/</tt>, Monitorizarea în <tt>monitorizare/</tt>, biletele în <tt>bilete.md</tt>, iar pozele lângă ziua lor.\n\n\
         <b>Pe mai multe calculatoare</b>: instalează Syncthing pe fiecare, leagă calculatoarele între ele (Adaugă dispozitiv, cu codul lui) \
         și partajează dosarul <tt>~/.lanruj</tt>. Se trimite doar ce e nou.\n\n\
         <b>Copii de siguranță</b>: Lanruj face singur copii zip (vezi Setările); pentru siguranță deplină, ține dosarul copiilor pe alt disc sau stick.",
        "Where the journal lives",
        "Everything lives in the hidden folder <tt>~/.lanruj</tt>, in Markdown files you can read without the app: \
         <tt>2026/11/2026-11-21.md</tt> (a day), <tt>2026/11/luna.md</tt>, <tt>viitor.md</tt>, <tt>index.md</tt>, \
         <tt>pagini/</tt>, the journal in <tt>jurnal/</tt>, Tracking in <tt>monitorizare/</tt>, the notes in <tt>bilete.md</tt>, with pictures next to their day.\n\n\
         <b>On several computers</b>: install Syncthing on each, link the computers (Add device, with its ID) \
         and share the folder <tt>~/.lanruj</tt>. Only what's new is sent.\n\n\
         <b>Backups</b>: Lanruj makes zip backups by itself (see Preferences); to be really safe, keep the backup folder on another disk or USB stick.",
    ),
    (
        "Fișierele",
        "Jurnalul se poate citi și scrie și cu alt program (Obsidian, Typora, un editor de text). Cum arată în fișier:\n\n\
         <tt>- [ ] Sună la bancă</tt>  sarcină     <tt>- [x] …</tt> făcută     <tt>- [&gt;] …</tt> mutată     <tt>- [&lt;] …</tt> programată     <tt>- [-] …</tt> renunțată\n\
         <tt>- o 10:00 Dentist</tt>  eveniment     <tt>- Prima zăpadă</tt>  notă     <tt>- [ ] * …</tt> important     <tt>- ! …</tt> idee\n\
         <tt>  - frig, dar senin</tt>  notiță sub intrarea de deasupra (două spații)\n\
         <tt>^k3f9</tt> la sfârșit: semnul unei sarcini mutate (nu-l șterge)\n\
         <tt>==text==</tt> marker galben, <tt>&lt;span style=\"color:#c01c28\"&gt;text&lt;/span&gt;</tt> text colorat\n\
         <tt>[text](https://…)</tt> legătură     <tt>![Nume|220](2026-11-21/poza.jpg)</tt> poză     <tt>[bilet.pdf](…)</tt> fișier\n\
         <tt>Etichete: carte, film</tt> și <tt>Ziua: 4/5</tt> la sfârșitul zilei\n\n\
         Modifică fișierele doar când Lanruj e închis, ca să nu scrie amândouă în același timp.",
        "Files",
        "The journal can also be read and written with another program (Obsidian, Typora, a text editor). How it looks in the file:\n\n\
         <tt>- [ ] Call the bank</tt>  task     <tt>- [x] …</tt> done     <tt>- [&gt;] …</tt> moved     <tt>- [&lt;] …</tt> scheduled     <tt>- [-] …</tt> dropped\n\
         <tt>- o 10:00 Dentist</tt>  event     <tt>- First snow</tt>  note     <tt>- [ ] * …</tt> important     <tt>- ! …</tt> idea\n\
         <tt>  - cold but clear</tt>  note under the entry above (two spaces)\n\
         <tt>^k3f9</tt> at the end: the mark of a moved task (don't delete it)\n\
         <tt>==text==</tt> yellow marker, <tt>&lt;span style=\"color:#c01c28\"&gt;text&lt;/span&gt;</tt> colored text\n\
         <tt>[text](https://…)</tt> link     <tt>![Name|220](2026-11-21/pic.jpg)</tt> picture     <tt>[ticket.pdf](…)</tt> file\n\
         <tt>Tags: book, film</tt> and <tt>Day: 4/5</tt> at the end of a day\n\n\
         Edit the files only while Lanruj is closed, so the two don't write at the same time.",
    ),
    (
        "Setările",
        "<b>☰ → Setări</b> (Ctrl+,) are patru file: <b>Aspect</b>, <b>Jurnal</b>, <b>Siguranță</b> și <b>General</b>.\n\n\
         • <b>Hârtia și scrisul</b>: modelul, culoarea, noaptea, mărimea textului și <b>fontul scrisului</b> (al sistemului sau unul dintre cele șapte care vin cu aplicația: Inter, Noto Sans, Caveat și Patrick Hand de mână, Lora de carte, Courier Prime de mașină de scris, Nunito rotunjit).\n\
         • <b>Migrarea</b>: singură sau doar cu butonul, ora de seară și după câte mutări apare „mai merită?” (3 la început).\n\
         • <b>Fereastra</b>: systray-ul (la închidere, Lanruj rămâne în bara de sus; Ctrl+Q îl oprește).\n\
         • <b>Caietul</b>: pagina arătată la pornire \
         și <b>o singură pagină</b> (doar ziua arătată, fără ziua dinainte alături).\n\
         • <b>Copii de siguranță</b>: o dată pe zi sau pe săptămână (la început: pe săptămână), Lanruj pune tot jurnalul într-o arhivă zip \
         în dosarul <tt>Documente/Lanruj - copii</tt> sau în altul ales de tine, și păstrează ultimele 10. <b>Fă o copie acum</b> o face pe loc.\n\
         • <b>Limba</b>: fereastra se redeschide în limba aleasă.",
        "Preferences",
        "<b>☰ → Preferences</b> (Ctrl+,) has four tabs: <b>Appearance</b>, <b>Journal</b>, <b>Security</b> and <b>General</b>.\n\n\
         • <b>Paper and writing</b>: pattern, colour, dark mode, text size and the <b>writing font</b> (the system one or one of the seven that come with the app: Inter, Noto Sans, Caveat and Patrick Hand for handwriting, Lora for books, Courier Prime for a typewriter look, Nunito rounded).\n\
         • <b>Migration</b>: automatic or only with the button, the evening hour, and after how many moves \"still worth it?\" appears (3 at first).\n\
         • <b>Window</b>: the system tray (when closed, Lanruj stays in the top bar; Ctrl+Q quits).\n\
         • <b>Notebook</b>: the page shown at startup \
         and <b>a single page</b> (only the shown day, without the day before next to it).\n\
         • <b>Backups</b>: once a day or once a week (weekly at first), Lanruj puts the whole journal in a zip archive \
         in the folder <tt>Documents/Lanruj - copii</tt> or another one you choose, and keeps the last 10. <b>Back up now</b> makes one right away.\n\
         • <b>Language</b>: the window reopens in the chosen language.",
    ),
    (
        "Criptarea",
        "În <b>☰ → Setări → Siguranță → Criptarea → Criptează…</b> alegi o parolă (cel puțin 8 caractere). Lanruj îți arată apoi \
         <b>cheia de recuperare</b> (6 grupuri de câte 5 caractere): tipărește-o sau scrie-o pe hârtie, apoi scrie ultimele ei 4 caractere ca să mergi mai departe. \
         Întâi se face o copie a jurnalului, apoi fiecare pagină și fiecare poză se criptează separat (numele fișierelor rămân aceleași).\n\n\
         De atunci, la fiecare pornire Lanruj cere parola. Dacă ai uitat-o: <b>Am uitat parola</b>, scrii cheia de recuperare și alegi o parolă nouă.\n\n\
         De știut: fișierele nu se mai pot citi cu alte programe (Obsidian, Markor); copiile de siguranță și arhiva zip rămân criptate; \
         <b>fără parolă și fără cheia de recuperare jurnalul e pierdut</b>. Tot din Setări schimbi parola sau oprești criptarea (fișierele redevin text).",
        "Encryption",
        "In <b>☰ → Preferences → Security → Encryption → Encrypt…</b> you choose a password (at least 8 characters). Lanruj then shows the \
         <b>recovery key</b> (6 groups of 5 characters): print it or write it on paper, then type its last 4 characters to continue. \
         A backup is made first, then every page and every picture is encrypted separately (file names stay the same).\n\n\
         From then on Lanruj asks for the password at every start. If you forgot it: <b>I forgot the password</b>, type the recovery key and choose a new password.\n\n\
         Good to know: other programs (Obsidian, Markor) can't read the files any more; backups and the zip archive stay encrypted; \
         <b>without the password and the recovery key the journal is lost</b>. Also in Preferences you change the password or turn encryption off (the files become text again).",
    ),
    (
        "Blocarea",
        "În <b>☰ → Setări → Siguranță → Blocarea</b>:\n\n\
         • <b>La deschidere cere</b>: nimic, o parolă sau un PIN de 4 cifre (se trimite singur la a patra cifră). \
         La un jurnal necriptat, blocarea doar ascunde fereastra: fișierele se pot citi în continuare cu alte programe.\n\
         • <b>Se blochează odată cu ecranul</b>: când blochezi calculatorul, Lanruj se ascunde și cere parola sau PIN-ul. \
         Un jurnal <b>criptat</b> se blochează mereu; după blocarea ecranului cere PIN-ul (dacă ai pus unul) sau parola jurnalului.\n\
         • <b>Ține minte parola pe acest calculator</b> (jurnal criptat): parola stă în portofelul de chei GNOME. \
         Portofelul se deschide odată cu sesiunea (la autentificarea automată, în fereastra mică de după pornire), iar Lanruj nu mai cere parola: \
         fereastra lui de parolă se închide singură.\n\
         • <b>Pornește odată cu calculatorul</b>.\n\n\
         Dacă închizi fereastra „Lanruj e blocat”, Lanruj se oprește, iar jurnalul rămâne blocat.",
        "Lock",
        "In <b>☰ → Preferences → Security → Lock</b>:\n\n\
         • <b>When opening, ask for</b>: nothing, a password or a 4-digit PIN (sent by itself at the fourth digit). \
         For an unencrypted journal the lock only hides the window: other programs can still read the files.\n\
         • <b>Lock when the screen locks</b>: when you lock the computer, Lanruj hides and asks for the password or PIN. \
         An <b>encrypted</b> journal always locks; after the screen locks it asks for the PIN (if you set one) or the journal password.\n\
         • <b>Remember the password on this computer</b> (encrypted journal): the password lives in the GNOME keyring. \
         The keyring opens with your session (with automatic login, in the small window after startup), and Lanruj no longer asks: \
         its password window closes by itself.\n\
         • <b>Start with the computer</b>.\n\n\
         Closing the \"Lanruj is locked\" window quits Lanruj; the journal stays locked.",
    ),
    (
        "Sfaturi utile",
        "• <b>Nu trebuie să salvezi nimic</b>: fiecare schimbare se scrie pe loc. Dacă ai șters ceva din greșeală, apasă Anulează în notificarea de jos.\n\
         • <b>Mergi la data…</b> (Ctrl+G) te duce la orice zi; <b>Azi</b> (Alt+Home) te aduce înapoi.\n\
         • <b>F9</b> strânge bara laterală la iconițe (și o deschide); pe o fereastră mică se strânge singură. <b>F11</b> mărește fereastra.\n\
         • Sarcinile mutate de mai multe ori primesc <b>↻</b>; când apare „mai merită?”, gândește-te dacă mai merită.\n\
         • Lucrurile mari (un concediu, un proiect) pune-le în <b>Index</b>: au o pagină a lor, iar rândurile cu dată apar și în zilele lor.\n\
         • Rândurile din fișiere sunt Markdown obișnuit: le poți deschide și cu Obsidian, Typora sau orice editor de text.\n\
         • Cu <b>systray</b> pornit (Setări → Fereastra), închiderea doar ascunde fereastra; Ctrl+Q oprește aplicația.\n\
         • Totul despre taste: Ctrl+? (Scurtături de taste).",
        "Useful tips",
        "• <b>No need to save</b>: every change is written at once. If you deleted something by mistake, press Undo in the notification at the bottom.\n\
         • <b>Go to date…</b> (Ctrl+G) takes you to any day; <b>Today</b> (Alt+Home) brings you back.\n\
         • <b>F9</b> collapses the sidebar to icons (and back); on a small window it collapses by itself. <b>F11</b> maximizes the window.\n\
         • Tasks moved several times get <b>↻</b>; when \"still worth it?\" appears, think it over.\n\
         • Put big things (a holiday, a project) in the <b>Index</b>: they get a page of their own, and dated lines show on their days.\n\
         • The lines in the files are plain Markdown: you can open them with Obsidian, Typora or any text editor.\n\
         • With the <b>system tray</b> on (Preferences → Window), closing only hides the window; Ctrl+Q quits the app.\n\
         • Everything about keys: Ctrl+? (Keyboard Shortcuts).",
    ),
];

pub fn show(app: &Rc<App>) {
    let lang = app.lang;
    let dialog = adw::Dialog::builder().content_width(760).content_height(700).title(tr(lang, "Ghid", "Guide")).build();
    let header = adw::HeaderBar::new();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 18);
    body.set_margin_top(12);
    body.set_margin_bottom(24);
    body.set_margin_start(18);
    body.set_margin_end(18);
    // Căutarea în ghid: rămân doar capitolele care conțin toate cuvintele.
    let search = gtk::SearchEntry::builder().placeholder_text(tr(lang, "Caută în ghid", "Search the guide")).build();
    body.append(&search);
    // Cuprinsul: un buton pentru fiecare capitol.
    let toc = adw::WrapBox::builder().child_spacing(6).line_spacing(6).build();
    body.append(&toc);
    let mut heads: Vec<gtk::Label> = Vec::new();
    let mut sections: Vec<(gtk::Box, String)> = Vec::new();
    for (tro, bro, ten, ben) in CAPITOLE {
        let (title, text) = if lang == Lang::Ro { (tro, bro) } else { (ten, ben) };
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
    for (i, (tro, _, ten, _)) in CAPITOLE.iter().enumerate() {
        let b = gtk::Button::builder().label(if lang == Lang::Ro { *tro } else { *ten }).css_classes(["ghid-capitol"]).build();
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
