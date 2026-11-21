# Localization parity with PowerPoint

> **Last reviewed:** 2026-10-24 · **Last updated:** 2026-11-21 · **Change:** minor (upstream's Serbian in Cyrillic and Latin merged with the Japanese work; previous: minor, upstream's proofing language for the whole presentation merged with the Japanese work: `format.languageAll` and `format.language` with nothing selected both documented; previous: major, interface catalogs through craft-i18n, Japanese interface, Japanese text laid out as PowerPoint for Mac lays it out; previous: minor, opt-in native LXGW WenKai Lite fallback and interface CJK tests, local implementation only, managed validation pending; previous: minor, one proofing language for the whole presentation; previous: minor, IME composition underlined in table cells; previous: minor, IME composition and CJK interface text, #101; previous: major, created) · **Target:** Microsoft PowerPoint for Mac 16.113 (Microsoft 365)

DeckCraft's interface is drawn through the [craft-i18n](https://github.com/storytold/craft-i18n)
catalogs (`crates/ui-egui/src/i18n`): strings stay English in the code and are looked up when the
UI is drawn, so commands, the control channel, the CLI and MCP never see translated text. The
language follows the system (#15), Preferences ▸ Interface language or `DECKCRAFT_LANGUAGE`.
English and **Japanese** are offered; a language appears once craft-i18n has its
`locales/<code>/deckcraft.tsv`. The Japanese catalog is on craft-i18n's `deckcraft-ja` branch until
it merges and `craft-i18n.rev` moves to it; a build without `CRAFT_I18N_DIR` is English only.
Requests: #30 and PR #34 (Ukrainian, open). Dimension score: **~20% ready** (estimated: the
infrastructure and Japanese done, Japanese not yet reviewed by a native speaker, ten key languages
to go), **45–75 h** to parity plus native-speaker review.

## How the numbers are measured

- **UI strings:** ~1,625 user-visible string literals (measured 2026-10-24 the same way as on
  2026-10-10, when there were ~1,050: distinct capitalized literals in `crates/ui-egui/src`,
  `crates/engine/src/cmd` and `crates/model/src`, outside tests, including the command labels).
  A language's figure is how many of them have a row in its catalog (`deckcraft.tsv` or the
  shared `common.tsv`). The ones without a Japanese row are, apart from engine messages, document
  content (placeholder names, theme and section names, sample text), font names, language names
  written in their own language, and engine help text that only the control channel shows.
- **Drawn untranslated:** `crates/ui-egui/src/i18n/audit.rs` lays the window out in a
  pseudo-language on every ribbon tab (at 2,560 and 900 pt), with each of 37 dialogs, every task
  pane, the File tab, the slide show and Presenter View open, and lists the text drawn without
  going through translation.
- **Script support** is about slide text (what users type and import), separately from the UI:
  bidi and shaping live in `crates/text` (UAX #9, HarfRust, UAX #14 line breaking).
- **PowerPoint's languages:** `Contents/Resources/*.lproj` in PowerPoint 16.113.4: ar, cs, da, de,
  el, en, en_GB, es, es_MX, fi, fr, fr_CA, he, hu, id, it, ja, ko, nl, no, pl, pt (Brazil), pt_PT,
  ru, sk, sv, th, tr, zh_CN, zh_TW (26 languages). PowerPoint for **Mac** has no Hindi or Vietnamese
  UI; PowerPoint for Windows has both.

## The twelve key languages

| Language | Code | UI strings translated | Dialogs / tooltips / help | Script support (slide text) | Native review | Status | PowerPoint for Mac UI | Hours to full |
|---|---|---|---|---|---|---|---|---|
| English | en | ~1,050 / ~1,050 (100%) | yes / yes / no help | full | yes | **full** | yes | 0 |
| Simplified Chinese (Mandarin) | zh-Hans | 0 (0%) | no | native candidate optionally embeds LXGW WenKai Lite via craft-fonts, with existing per-character fallback; other builds use system CJK fonts (Noto CJK remains excluded); UAX #14 breaking; IME composition (#101); no true vertical layout | no | none | yes | 6–10 (incl. IME) |
| Spanish | es | 0 (0%) | no | full (Latin) | no | none | yes (es, es-MX) | 3–5 |
| Hindi | hi | 0 (0%) | no | Devanagari shaping through HarfRust, untested; no bundled Devanagari font | no | none | **no** (Windows only) | 4–7 |
| Arabic | ar | 0 (0%) | no | bidi, contextual shaping, kashida justification, RTL bullets and caret (#4); **UI not mirrored**; browser export shows boxes (#81) | no | none | yes | 10–16 (incl. UI mirroring) |
| French | fr | 0 (0%) | no | full (Latin) | no | none | yes (fr, fr-CA) | 3–5 |
| Portuguese | pt | 0 (0%) | no | full (Latin) | no | none | yes (pt-BR, pt-PT) | 3–5 |
| Indonesian | id | 0 (0%) | no | full (Latin) | no | none | yes | 3–5 |
| Japanese | ja | ~1,485 / ~1,625 (91%; the rest is document content and engine messages) | yes / yes / no help | as PowerPoint for Mac on measured probes (see [Japanese](#japanese)) | no | **beta** (catalog not yet in craft-i18n's main branch) | yes | 1–3 (native review, engine messages) |
| German | de | 0 (0%) | no | full (Latin) | no | none | yes | 3–5 |
| Korean | ko | 0 (0%) | no | system Hangul fonts, in the interface too; IME composition (#101) | no | none | yes | 4–7 |
| Vietnamese | vi | 0 (0%) | no | stacked diacritics through HarfRust | no | none | **no** (Windows only) | 3–5 |

Other languages shipped: **0** (Ukrainian is in review as PR #34). craft-i18n's shared
`common.tsv` already has 1,100–1,300 rows in most of these languages (the Craft apps' common
vocabulary); they show in DeckCraft once the language has a `deckcraft.tsv`. PowerPoint for Mac ships 16 more
than the twelve above: Czech, Danish, Greek, Finnish, Hebrew, Hungarian, Italian, Dutch, Norwegian,
Polish, Russian, Slovak, Swedish, Thai, Turkish and Traditional Chinese.

The infrastructure exists (2026-10-24): catalogs embedded at build time from `CRAFT_I18N_DIR`,
a language setting that follows the system (#15), plurals and named-placeholder templates through
the `craft-i18n` crate, `@msg` rows for status messages, context rows for words with two meanings,
the pseudo-language audit and a missing-translation report. Ribbon groups fold into drop-down
buttons and then scroll when a translation makes a tab wider than the window
(`crates/ui-egui/src/ribbon_fit.rs`). Adding a language is a `deckcraft.tsv` in craft-i18n and
one row in `LANGUAGES`. IME composition landed with #101 (slide text, table cells, notes and text
fields; one undo step per composition, underlined in place).

## Japanese

Measured against PowerPoint for Mac 16.113 (2026-10-24) on decks we wrote ourselves, exported to
PDF and read back for glyph positions and fonts. DeckCraft now draws these the same way:

- **Justification** (`algn="just"`) the East Asian way when a line has text in a Chinese, Japanese
  or Korean run: spaces stretch first (up to 0.8 of their advance), the rest spreads after every
  character; lines without one are justified the Western way. Within 0.04 pt of PowerPoint on the
  probe decks. Distributed alignment spreads whole characters.
- **Line breaking:** kinsoku is on unless `eaLnBrk="0"`, with the deck's own lists
  (`p:kinsoku`, kept on round trip) for runs in its language; hanging punctuation on unless
  `hangingPunct="0"` (a justified line still reaches the margin before its hanging comma);
  `latinLnBrk="1"` breaks Latin words anywhere.
- **Fonts:** the theme's `Jpan` font fills an empty `a:ea` for runs whose `lang` or `altLang` is
  Japanese; characters both scripts use (quotes, ×, °, ①, ■…) take PowerPoint's font slot; kana
  and kanji are never kerned; Japanese font names (ＭＳ ゴシック, 游ゴシック, ヒラギノ角ゴシック)
  resolve to installed faces or stand-ins of their kind; the Font dialog and ribbon have Asian text
  fonts and show fonts by their Japanese names.
- **Date fields** in Japanese runs use the `ja-JP` formats (2026年10月24日(土), 令和8年10月24日,
  令和八年十月二十四日, 16時12分); Insert ▸ Date and Time lists them.
- **Vertical text:** `eaVert` keeps kanji, kana and full-width punctuation upright and turns
  half-width Latin; `wordArtVert`/`wordArtVertRtl` stack every character; Text Direction on the
  ribbon, arrow keys and resize-to-fit follow the direction.
- **Editing:** the macOS input method keeps its conversion, reads the slide text around the caret
  and reconverts a selection (winit vendored with the patch, `vendor/patches/winit`); typed text is
  tagged with the East Asian editing language; Change Case converts half-width and full-width
  forms and katakana/hiragana; Find matches half-width and full-width forms; Japanese words for
  double-click, spelling skips Japanese and checks a run's Latin words in its Latin language.
- **Decks:** a new deck carries PowerPoint's East Asian defaults when East Asian editing is on
  (`ja-JP` default language, the Japanese theme fonts); `altLang`, `kumimoji`, `a:defPPr` and
  `p:kinsoku` round-trip; Shift_JIS text outlines and metafile text read as Japanese; the numbering
  gallery has the East Asian schemes; slide size and the ruler offer centimetres and A4/JIS paper.

Not yet the same:

- Stacked (`wordArtVert`) characters advance by about 1.63 em in PowerPoint, more than DeckCraft.
- Half-width characters in fixed-pitch faces (ＭＳ ゴシック) don't sit on PowerPoint's cells.
- Reconversion on Windows (TSF) and on Linux; the underline side in vertical text is not yet
  observed.
- Chinese and Korean named date formats; Chinese and Korean interface catalogs.
- Engine messages built in English grammar (file errors, Print's range errors, Compare's detail
  lines) show in English; the native macOS menu bar has translated titles
  (`menus::menu_tree_shown`) but the app does not install it yet.
- A native speaker has not reviewed the catalog.

## Proofing languages

PowerPoint checks spelling in dozens of languages and lets each run carry a proofing language.
DeckCraft keeps `a:rPr/@lang` on round trip and checks each run in its own language against the
Hunspell dictionaries installed on the system (`crates/engine/src/spell.rs`), falling back to a
built-in list of common English misspellings when there is none (`review.spelling`); see
[gaps.md](gaps.md#proofing-spelling-thesaurus-autocorrect).
Review › Language sets the proofing language of the selected text or, with *Whole presentation*,
of every text in the file and the default for new text (`format.languageAll`).
With nothing selected, `format.language` sets only the default language for new text (`a:defPPr`,
the language the status bar shows then) and writes the old default on the text that had it by
inheritance, so a Japanese deck switched to English keeps its Japanese text Japanese.
in its language, so fonts draw their forms for it (OpenType `locl`: the Serbian б, г, д, п, т).
Serbian is offered in both scripts (`sr-Cyrl-RS`, `sr-Latn-RS`). The run's language tag picks the
dictionary, and only one in the script the tag names: LibreOffice's `sr` and `sr-Latn`, Hunspell's
`sr_RS` and `sr_Latn_RS`, Fedora's `sr_RS@latin`, and the Serbo-Croatian `sh_RS`/`sh_YU` for Latin.
A dictionary of the other script would flag every word, so it is never used.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-21 | minor | Merged upstream's Serbian (Cyrillic and Latin) proofing with the Japanese work |
| 2026-10-31 | minor | Review › Language offers Serbian (Cyrillic and Latin); each run's language tag picks a dictionary in the script it names |
| 2026-10-30 | minor | Merged upstream's whole-presentation proofing language with the Japanese work: Review › Language's *Whole presentation* (`format.languageAll`) and `format.language` with nothing selected (the default for new text; existing text keeps its language) are both described |
| 2026-10-24 | major | Interface catalogs through craft-i18n; Japanese interface (~91% of ~1,625 strings, the rest content); ribbon groups fold to fit translations; Japanese text measured against PowerPoint for Mac and matched (justification, kinsoku, fonts, dates, vertical text, IME) |
| 2026-10-24 | minor | Local 0.37 candidate adds an opt-in native LXGW WenKai Lite glyph fallback and CJK interface-test coverage. This records local implementation only: managed tests, formatting, clippy, wasm-size and native GUI qualification remain pending. Browser font budget and uniform Chinese typography are unchanged. |
| 2026-10-21 | minor | Review › Language can set the proofing language of the whole presentation |
| 2026-10-14 | minor | IME composition in a table cell is underlined in place; the candidate window sits on that cell's caret |
| 2026-10-12 | minor | IME composition for Chinese, Japanese and Korean, and interface text in any installed script (#101) |
| 2026-10-10 | major | Created: twelve-language table, ~1,050 UI strings measured, PowerPoint for Mac's 26 languages from its bundle |
