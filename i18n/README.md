# Lanruj translations

Every text of the app is in one file per language, in the [Fluent](https://projectfluent.org) format:

- `en/lanruj.ftl`: English, the base language. A text missing from another language is shown in English.
- `ro/lanruj.ftl`: Romanian.

Each line is `name = text`. Only the text after `=` is translated; the name stays the same in every language. The files are grouped by part of the app (`## jurnal`, `## migrare`…), in the same order.

```ftl
jurnal-cuvinte =
    { $n ->
        [one] 1 word
       *[other] { $n } words
    }
```

- `{ $n }`, `{ $nume }` and the like are values filled in by the app (a number, a name, a path). Keep them as they are.
- `{ $n -> … }` chooses a form by number. The forms are the plural categories of the language (`one`, `few`, `many`, `other`; see the [CLDR plural rules](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html)); the one marked with `*` is the default.
- `<b>`, `<i>` and `<tt>` are formatting (bold, italic, monospace) and stay around the same words.
- `{"{"}`, `{"   "}` and the like keep characters that Fluent would otherwise read differently: braces, and spaces at the start or end of a line.
- `zile-doua-litere`, `zile-trei-litere` and `zile-intregi` are the seven days of the week, from Monday, separated by spaces.
- `prima-exemplu-…` are the example lines written on the first day; they keep the signs of the day file (`- [ ] `, `- o `, `- `).

The files are built into the program, so a change shows after the next build (`cargo build`). `cargo test` checks that both files read without errors and have the same names.

## What is not in these files

- The names of the days and months and the words in the journal files (`Etichete:`/`Tags:`, the page titles) are in `crates/lanruj-core/src/lang.rs`, because they are also the format of the Markdown files.
- The one-letter keys in Tracking → Work (S/R/C in Romanian, D/S/L in English) are in the code, next to the keys they answer to.
- A new language needs, besides its `lanruj.ftl`, one entry in the code: the `Lang` list (`lang.rs`), the two `include_str!` in `crates/lanruj-core/src/i18n.rs` and the language list in Preferences (`setari.rs`).
