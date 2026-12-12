//! UI-level shortcuts, the command palette, and the menu structure (shared with the native macOS
//! menu bar in the desktop app).

use deckcraft_engine::Mods;
use serde_json::json;

use crate::SlideApp;
use crate::theme::{self, Tokens};

/// Shortcuts the UI handles itself (views, show, zoom, palette, file dialogs). True when consumed.
pub fn ui_shortcut(app: &mut SlideApp, key: egui::Key, m: Mods) -> bool {
    use egui::Key::*;
    if key == A && m.cmd && !m.shift && !m.alt && app.slides_list_focused() {
        // The engine can't see which pane has focus, so the UI says so through the scope param.
        let _ = app.run("edit.selectAll", json!({"scope": "slides"}));
        return true;
    }
    let id = match (key, m.cmd, m.shift, m.alt) {
        (F5, _, false, _) => {
            app.start_show(app.show_start_index(), false);
            return true;
        }
        (F5, _, true, _) | (Enter, true, false, false) => {
            let i = app.session.active().map(|d| d.selection.slide).unwrap_or(0);
            app.start_show(i, false);
            return true;
        }
        (Enter, true, true, _) => {
            app.start_show(app.show_start_index(), false);
            return true;
        }
        (S, true, false, false) => {
            app.save();
            return true;
        }
        (S, true, true, false) => "app.saveAsDialog",
        // File tab: Alt+F opens it on Home with the keyboard in its side menu; Ctrl+P on Print.
        (F, false, false, true) => {
            app.open_backstage(crate::backstage::Page::Home);
            if let Some(b) = app.backstage.as_mut() {
                b.focus = Some(0);
            }
            return true;
        }
        (P, true, false, false) => {
            if app.session.active().is_none() {
                return false;
            }
            app.open_backstage(crate::backstage::Page::Print);
            return true;
        }
        (W, true, false, false) => {
            app.close_presentation();
            return true;
        }
        (O, true, false, false) => "app.openDialog",
        (V, true, false, true) if app.session.active().is_some() => {
            app.dialog = Some(crate::dialogs::Dialog::new("pasteSpecial"));
            return true;
        }
        (P, true, true, false) => "app.palette",
        (Comma, true, false, false) => "app.preferences",
        // Ctrl+= is Subscript while text or shapes are selected; it zooms only with nothing to format.
        (Equals, true, false, false) if app.session.active().is_some_and(|d| d.selection.text.is_some() || !d.selection.shapes.is_empty()) => {
            return false;
        }
        (Equals | Plus, true, false, false) => "view.zoomIn",
        (Minus, true, false, false) => "view.zoomOut",
        (Num0, true, false, false) => "view.fit",
        (F1, true, false, false) => "view.collapseRibbon",
        (F9, false, true, false) => "view.gridlines",
        (F9, false, false, true) => "view.guides",
        (K, true, false, false) => {
            app.dialog = Some(crate::dialogs::Dialog::new("hyperlink"));
            return true;
        }
        (F, true, false, false) => "app.find",
        (H, true, false, false) => "app.replace",
        (Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9, false, false, true) => {
            if app.session.mac_keys || app.backstage.is_some() || app.session.active().is_some_and(|d| d.selection.text.is_some()) {
                return false;
            }
            let idx = match key {
                Num1 => 0,
                Num2 => 1,
                Num3 => 2,
                Num4 => 3,
                Num5 => 4,
                Num6 => 5,
                Num7 => 6,
                Num8 => 7,
                Num9 => 8,
                _ => return false,
            };
            return crate::qat::run_index(app, idx);
        }
        _ => return false,
    };
    let _ = app.run(id, json!({}));
    true
}

/// The palette's entries for the lowercase query `q`: (id, English label, shortcut). An engine command is hidden when a UI command has the
/// same label: Open…, Save As…, Export… and Audio/Video from File… need a `path` the palette can't give, so the one entry left opens the
/// dialog instead of failing. The query matches the English label, the id and the label as the palette shows it ([`crate::i18n::tid`]),
/// so a query in the interface language finds commands too.
fn palette_items(session: &deckcraft_engine::Session, q: &str) -> Vec<(String, String, Option<&'static str>)> {
    let mut items: Vec<(String, String, Option<&'static str>)> = session
        .commands()
        .into_iter()
        // Commands that need a path or other value fail when the palette runs them with `{}`.
        .filter(|c| c.enabled && !crate::UI_COMMANDS.iter().any(|u| u.1 == c.label) && !deckcraft_engine::cmd::needs_arguments(c.params))
        .map(|c| (c.id.to_string(), c.label.to_string(), c.shortcut))
        .chain(crate::UI_COMMANDS.iter().filter(|c| !deckcraft_engine::cmd::needs_arguments(c.3)).map(|c| (c.0.to_string(), c.1.to_string(), c.2)))
        .filter(|(id, label, _)| {
            q.is_empty()
                || label.to_lowercase().contains(q)
                || id.to_lowercase().contains(q)
                || crate::i18n::tid(id, label).to_lowercase().contains(q)
        })
        .collect();
    items.sort_by_key(|(id, l, _)| !(l.to_lowercase().starts_with(q) || crate::i18n::tid(id, l).to_lowercase().starts_with(q)));
    items.truncate(60);
    items
}

/// ⇧⌘P: search every command by name and run it.
pub fn palette(app: &mut SlideApp, ctx: &egui::Context) {
    let Some((mut query, mut sel)) = app.palette.take() else { return };
    let t = Tokens::get(ctx);
    let mut close = false;
    let mut run: Option<String> = None;
    egui::Window::new("command_palette")
        .title_bar(false)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
        .fixed_size(egui::vec2(520.0, 380.0))
        .show(ctx, |ui| {
            let r = ui
                .add(egui::TextEdit::singleline(&mut query).hint_text(tl!("Search commands…")).desired_width(f32::INFINITY).font(theme::font(15.0)));
            r.request_focus();
            let q = query.to_lowercase();
            let items = palette_items(&app.session, &q);
            let (down, up, enter) =
                ui.input(|i| (i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::Enter)));
            let esc = crate::framework::escape_pressed(ui.ctx());
            if down {
                sel = (sel + 1).min(items.len().saturating_sub(1));
            }
            if up {
                sel = sel.saturating_sub(1);
            }
            if esc {
                close = true;
            }
            if enter && let Some((id, ..)) = items.get(sel) {
                run = Some(id.clone());
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (k, (id, label, sc)) in items.iter().enumerate() {
                    let r = ui.horizontal(|ui| {
                        let resp = ui.selectable_label(k == sel, crate::i18n::tid(id, label));
                        if let Some(s) = sc {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(crate::ribbon::pretty_shortcut(s)).color(t.text_faint));
                            });
                        }
                        resp
                    });
                    if r.inner.clicked() {
                        run = Some(id.clone());
                    }
                }
            });
        });
    if let Some(id) = run {
        if !app.request_system_paste(&id, &json!({})) {
            let _ = app.run(&id, json!({}));
        }
        close = true;
    }
    if !close {
        app.palette = Some((query, sel));
    }
}

/// [`menu_tree`] as a menu bar shows it: menu and item titles in the interface language, command ids
/// and separators (`"-"`) as they are. An item named like its command takes the command's own
/// wording ([`crate::i18n::tid`]); the native macOS menu bar builds its titles from here.
pub fn menu_tree_shown() -> Vec<(String, Vec<(String, &'static str)>)> {
    menu_tree()
        .into_iter()
        .map(|(menu, items)| {
            let items = items
                .into_iter()
                .map(|(label, id)| (if id.is_empty() { label.to_string() } else { menu_label(id, label).to_string() }, id))
                .collect();
            (crate::i18n::tc("menu", menu).to_string(), items)
        })
        .collect()
}

/// A menu item's title in the interface language: the command's label row when the item is named
/// like the command, else the item's own wording.
pub fn menu_label<'a>(id: &str, label: &'a str) -> &'a str {
    let own = deckcraft_engine::find_command(id).map(|c| c.label).or_else(|| crate::UI_COMMANDS.iter().find(|c| c.0 == id).map(|c| c.1));
    if own == Some(label) { crate::i18n::tid(id, label) } else { tl!(label) }
}

/// The application menu tree: (menu, [(label, command id)]), "-" = separator, in English, in the
/// order PowerPoint for Mac's menu bar has them (the native macOS menu bar adds the app menu and
/// the Window menu's system rows, [`crate::native_menu`]). An id `dialog:<name>` opens that dialog
/// (`app.dialog`). Also the parity catalogue's live side ([`menu_tree_shown`]).
pub fn menu_tree() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            "File",
            vec![
                ("New Presentation", "file.new"),
                ("Open…", "app.openDialog"),
                ("-", ""),
                ("Close", "app.closePresentation"),
                ("Save", "file.save"),
                ("Save As…", "app.saveAsDialog"),
                ("Export…", "app.exportDialog"),
                ("Print…", "app.print"),
                ("-", ""),
                ("Properties", "file.properties"),
            ],
        ),
        (
            "Edit",
            vec![
                ("Undo", "edit.undo"),
                ("Redo", "edit.redo"),
                ("-", ""),
                ("Cut", "edit.cut"),
                ("Copy", "edit.copy"),
                ("Paste", "edit.paste"),
                ("Paste and Match Formatting", "edit.pasteText"),
                ("Paste Special…", "app.pasteSpecial"),
                ("-", ""),
                ("Select All", "edit.selectAll"),
                ("Duplicate", "edit.duplicate"),
                ("Delete Slide", "slide.delete"),
                ("-", ""),
                ("Find…", "app.find"),
                ("Replace…", "app.replace"),
            ],
        ),
        (
            "View",
            vec![
                ("Normal", "view.normal"),
                ("Slide Sorter", "view.sorter"),
                ("Notes Page", "view.notesPage"),
                ("Outline View", "view.outline"),
                ("Reading View", "view.reading"),
                ("Slide Show", "show.start"),
                ("-", ""),
                ("Slide Master", "view.slideMaster"),
                ("Handout Master", "view.handoutMaster"),
                ("Notes Master", "view.notesMaster"),
                ("-", ""),
                ("Ruler", "view.ruler"),
                ("Gridlines", "view.gridlines"),
                ("Guides", "view.guides"),
                ("Grid Options…", "view.gridOptions"),
                ("-", ""),
                ("Zoom…", "view.zoomDialog"),
                ("Zoom In", "view.zoomIn"),
                ("Zoom Out", "view.zoomOut"),
                ("Fit to Window", "view.fit"),
            ],
        ),
        (
            "Insert",
            vec![
                ("New Slide", "slide.new"),
                ("Duplicate Slide", "slide.duplicate"),
                ("-", ""),
                ("Section", "section.add"),
                ("Text Box", "insert.textBox"),
                ("Vertical Text Box", "insert.verticalTextBox"),
                ("Decorative Text", "insert.wordArt"),
                ("Date and Time", "insert.dateTime"),
                ("Slide Number", "insert.slideNumber"),
                ("Equation…", "dialog:equation"),
                ("Symbol…", "dialog:symbol"),
                ("-", ""),
                ("Table…", "insert.table"),
                ("Chart", "insert.chart"),
                ("Picture from File…", "app.insertPictureDialog"),
                ("Photo Album…", "insert.photoAlbum"),
                ("Edit Photo Album…", "insert.photoAlbumEdit"),
                ("Audio from File…", "app.insertAudioDialog"),
                ("Video from File…", "app.insertVideoDialog"),
            ],
        ),
        (
            "Format",
            vec![
                ("Font…", "format.fontDialog"),
                ("Paragraph…", "format.paragraphDialog"),
                ("Bold", "format.bold"),
                ("Italic", "format.italic"),
                ("Underline", "format.underline"),
                ("-", ""),
                ("Align Left", "format.alignLeft"),
                ("Center", "format.alignCenter"),
                ("Align Right", "format.alignRight"),
                ("Justify", "format.justify"),
                ("-", ""),
                ("Size and Position…", "shape.sizePosition"),
                ("Right-to-Left Text Direction", "format.rtl"),
            ],
        ),
        (
            "Arrange",
            vec![
                ("Bring to Front", "arrange.bringToFront"),
                ("Send to Back", "arrange.sendToBack"),
                ("Bring Forward", "arrange.bringForward"),
                ("Send Backward", "arrange.sendBackward"),
                ("-", ""),
                ("Group", "arrange.group"),
                ("Ungroup", "arrange.ungroup"),
                ("Regroup", "arrange.regroup"),
                ("-", ""),
                ("Rotate Left 90°", "arrange.rotateLeft"),
                ("Rotate Right 90°", "arrange.rotateRight"),
                ("Flip Horizontal", "arrange.flipHorizontal"),
                ("Flip Vertical", "arrange.flipVertical"),
            ],
        ),
        (
            "Tools",
            vec![
                ("Spelling…", "review.spelling"),
                ("Thesaurus…", "review.thesaurusPane"),
                ("Language…", "dialog:language"),
                ("-", ""),
                ("AutoCorrect Options…", "dialog:autocorrect"),
            ],
        ),
        (
            "Slide Show",
            vec![
                ("Play from Start", "show.fromStart"),
                ("Play from Current Slide", "show.fromCurrent"),
                ("-", ""),
                ("Hide Slide", "slide.hide"),
                ("Set Up Show…", "show.setup"),
            ],
        ),
        (
            "Window",
            vec![
                ("New Window", "view.newWindow"),
                ("Arrange All", "view.arrangeAll"),
                ("Cascade", "view.cascade"),
                ("-", ""),
                ("Next Window", "window.next"),
            ],
        ),
        (
            "Help",
            vec![
                ("About DeckCraft", "app.about"),
                ("Check for Updates…", "app.checkUpdates"),
                ("Command Palette", "app.palette"),
                ("Community Links", "app.links"),
            ],
        ),
    ]
}

/// Whether `id` is a command the UI can run: an engine command or a UI command.
pub fn is_known_command(id: &str) -> bool {
    deckcraft_engine::find_command(id).is_some() || crate::UI_COMMANDS.iter().any(|c| c.0 == id)
}

#[cfg(test)]
mod tests {
    use super::{menu_tree, menu_tree_shown, palette_items};

    /// The menu bar's titles are translated; ids, separators and the English tree stay as they are.
    #[test]
    fn the_menu_bar_titles_are_translated_and_the_ids_kept() {
        use crate::i18n::{Lang, fixture_lang, set_current};
        let english = menu_tree_shown();
        let tree = menu_tree();
        assert_eq!(english.len(), tree.len());
        for ((menu, items), (en_menu, en_items)) in english.iter().zip(&tree) {
            assert_eq!(menu, en_menu);
            assert_eq!(items.iter().map(|(l, id)| (l.as_str(), *id)).collect::<Vec<_>>(), *en_items);
        }
        set_current(fixture_lang(
            "x-fixture",
            "\tInsert\tInsert-FX\n\tVertical Text Box\tVertical-FX\n\tNew Presentation\tNew-FX\n@id\tfile.new\tNew-ID\n\tSection\tSection-FX\n@id\tsection.add\tAdd-ID\n",
        ));
        let shown = menu_tree_shown();
        set_current(Lang::EN);
        let insert = shown.iter().find(|(m, _)| m == "Insert-FX").expect("the Insert menu is translated");
        assert!(insert.1.contains(&("Vertical-FX".to_string(), "insert.verticalTextBox")));
        // An item worded otherwise than its command (Section, for Add Section) takes its own row.
        assert!(insert.1.contains(&("Section-FX".to_string(), "section.add")));
        assert!(insert.1.iter().any(|(l, id)| l == "-" && id.is_empty()), "separators stay");
        let file = &shown.first().expect("a File menu").1;
        // "New Presentation" is file.new's own label: its `@id` row wins.
        assert!(file.contains(&("New-ID".to_string(), "file.new")));
        assert_eq!(menu_tree(), tree, "the English tree is unchanged");
    }

    /// #79: the palette listed two "Export…" entries and the first (`file.export`) failed with "missing `path`".
    #[test]
    fn palette_has_one_export_entry_that_opens_the_dialog() {
        let session = deckcraft_engine::Session::with_new();
        for query in ["exp", "export"] {
            let exports: Vec<_> = palette_items(&session, query).into_iter().filter(|(_, label, _)| label == "Export…").collect();
            assert_eq!(exports.len(), 1, "query {query}");
            assert_eq!(exports[0].0, "app.exportDialog");
        }
        // Open…, Save As…, Audio/Video from File… and Notes had the same duplicates: every UI command is the only entry with its label.
        // Commands that need a value (Set Zoom's percent) are left out of the palette.
        for (id, label, _, params) in crate::UI_COMMANDS {
            if deckcraft_engine::cmd::needs_arguments(params) {
                continue;
            }
            let same: Vec<_> = palette_items(&session, &label.to_lowercase()).into_iter().filter(|(_, l, _)| l == label).collect();
            assert_eq!(same.len(), 1, "{label}");
            assert_eq!(same[0].0, *id, "{label}");
        }
    }
}
