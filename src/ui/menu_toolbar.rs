use egui::{
    vec2, Color32, CornerRadius, Frame, Margin, Rect, Sense, Stroke, Ui,
};

use stoll_kalip_editoru::catalog::UiTheme;
use stoll_kalip_editoru::model::{FormDocument, InputFormat, LineSide, UndoStack};

use crate::ui::grid_table::flush_active_grid_edit;
use crate::ui::icons::{paint_icon, paint_studio_glyph, IconKind, StudioGlyph};
use crate::ui::theme::{
    apply_win32_theme, bold_font, card_bg, colors, regular_font, set_classic_theme, ui_radius,
    win32_numeric_text_edit,
};
use crate::ui::{AppAction, OpenDocSummary, SignMode, TableMode, UiState};

/// Render the top Menu Bar (`Dosya`, `Düzenle`, `Görünüm`, `Çizgiler-Giriş`, `Tablolar`, `Pencere`, `?`).
pub fn show_menu_bar(
    ui: &mut Ui,
    doc: &mut FormDocument,
    undo: &mut UndoStack,
    state: &mut UiState,
    open_docs: &[OpenDocSummary],
    compare_active: bool,
    actions: &mut Vec<AppAction>,
) {
    let editable = !compare_active;
    let can_undo = editable && undo.can_undo();
    let can_redo = editable && undo.can_redo();
    let elem = doc.elements.get(state.selected_elem);
    let mirrored = elem.map(|e| e.mirrored).unwrap_or(true);

    Frame::NONE
        .fill(colors::MENU_BG)
        .inner_margin(Margin {
            left: 2,
            right: 4,
            top: 2,
            bottom: 2,
        })
        .show(ui, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // ── Dosya ───────────────────────────────────────────────────────
                ui.menu_button("Dosya", |ui| {
                    ui.set_min_width(240.0);
                    if menu_item(ui, "Yeni", "Ctrl+N", true) {
                        actions.push(AppAction::NewFile);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Aç  .shv Kalıbı [mm] ...", "Ctrl+O", true) {
                        actions.push(AppAction::OpenShv);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Aç  .shp Kalıbı  [İlmek] ...", "", true) {
                        actions.push(AppAction::OpenShp);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Kalıpları Karşılaştır (Hayalet) ...", "", true) {
                        actions.push(AppAction::OpenCompareDialog);
                        ui.close_menu();
                    }
                    ui.separator();

                    ui.add_enabled_ui(editable, |ui| {
                        ui.menu_button("Veri al ...", |ui| {
                            if ui.button(".dxf-kesimi ...").clicked() {
                                actions.push(AppAction::ImportDxf);
                                ui.close_menu();
                            }
                            if ui.button("Harici tablo (.csv / .tsv) ...").clicked() {
                                actions.push(AppAction::ImportExternalTable);
                                ui.close_menu();
                            }
                            let _ = menu_item(ui, ".shpx-kesimi ...", "", false);
                            let _ = menu_item(ui, ".GKS ölçülendirme kalıbı ...", "", false);
                        });

                        ui.menu_button("Veri aktar ...", |ui| {
                            if ui.button(".shp/.shv M1-Formatında").clicked() {
                                actions.push(AppAction::SaveAs);
                                ui.close_menu();
                            }
                            if ui.button("Çizgi tablosu (.csv) ...").clicked() {
                                actions.push(AppAction::ExportCsvTable);
                                ui.close_menu();
                            }
                            let _ = menu_item(ui, ".shpx-kesimi ...", "", false);
                            let _ = menu_item(ui, ".ssf ...", "", false);
                        });
                    });
                    ui.separator();

                    ui.menu_button("Aç  standart özellikler ...", |ui| {
                        ui.menu_button("Stoll", |ui| {
                            for (label, kind) in [
                                ("Standart", "defaultform.shp"),
                                ("k&w beden", "defaultformk&wbody.shp"),
                                ("k&w kol", "defaultformk&wsleeve.shp"),
                                ("k&w yaka kesimi", "defaultformk&wneck.shp"),
                            ] {
                                if ui.button(label).clicked() {
                                    actions.push(AppAction::OpenPresetFile { kind });
                                    ui.close_menu();
                                }
                            }
                        });
                        ui.menu_button("Kendinin / Özel", |ui| {
                            for (label, kind) in [
                                ("Standart", "defaultform_user.shp"),
                                ("k&w beden", "defaultformk&wbody_user.shp"),
                                ("k&w kol", "defaultformk&wsleeve_user.shp"),
                                ("k&w yaka kesimi", "defaultformk&wneck_user.shp"),
                            ] {
                                if ui.button(label).clicked() {
                                    actions.push(AppAction::OpenPresetFile { kind });
                                    ui.close_menu();
                                }
                            }
                        });
                    });
                    ui.separator();

                    ui.add_enabled_ui(editable, |ui| {
                        ui.menu_button("çevrim ve giriş formatı ...", |ui| {
                            let fmt = doc.header.input_format;
                            if ui
                                .add_enabled(fmt != InputFormat::Steps, egui::Button::new("İlmekler => Basamaklar"))
                                .clicked()
                            {
                                actions.push(AppAction::ConvertFormat(InputFormat::Steps));
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(fmt != InputFormat::Stitches, egui::Button::new("Basamaklar => İlmekler"))
                                .clicked()
                            {
                                actions.push(AppAction::ConvertFormat(InputFormat::Stitches));
                                ui.close_menu();
                            }
                        });
                    });
                    ui.separator();

                    if menu_item(ui, "Kaydet", "Ctrl+S", editable) {
                        actions.push(AppAction::Save);
                        ui.close_menu();
                    }
                    let any_dirty = open_docs.iter().any(|d| d.dirty);
                    if menu_item(ui, "Tümünü Kaydet", "Ctrl+Shift+S", any_dirty) {
                        actions.push(AppAction::SaveAll);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Adıyla kaydet...", "F12", editable) {
                        actions.push(AppAction::SaveAs);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Yeniden hesapla ve adıyla kayıt et...", "", editable) {
                        actions.push(AppAction::RecalcSaveAs);
                        ui.close_menu();
                    }
                    ui.separator();

                    if menu_item(ui, "DXF-Çizim aracı...", "", false) {
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Sayfa görünümü", "", editable) {
                        actions.push(AppAction::ShowPrintPreview);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Yazdır...", "", editable) {
                        actions.push(AppAction::PrintDocument);
                        ui.close_menu();
                    }
                    ui.separator();

                    if menu_item(ui, "Ayarları Dışa Aktar...", "", true) {
                        actions.push(AppAction::ExportSettingsBundle);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Ayarları İçe Aktar...", "", true) {
                        actions.push(AppAction::ImportSettingsBundle);
                        ui.close_menu();
                    }
                    ui.separator();

                    if state.recent_files.is_empty() {
                        menu_item(ui, "Son dosya", "", false);
                    } else {
                        let recent = state.recent_files.clone();
                        for (idx, path) in recent.iter().take(6).enumerate() {
                            let lbl = format!("{}  {}", idx + 1, path.display());
                            if ui.button(lbl).clicked() {
                                actions.push(AppAction::OpenPath(path.clone()));
                                ui.close_menu();
                            }
                        }
                    }
                    ui.separator();

                    if menu_item(ui, "Kapat", "Ctrl+W", true) {
                        actions.push(AppAction::CloseActiveDoc);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Bitir", "Alt+F4", true) {
                        actions.push(AppAction::Exit);
                        ui.close_menu();
                    }
                });

                // ── Düzenle ─────────────────────────────────────────────────────
                ui.menu_button("Düzenle", |ui| {
                    ui.set_min_width(240.0);
                    let in_markers = state.table_mode.is_markers();
                    let has_copied = if in_markers {
                        !state.copied_markers.is_empty()
                    } else {
                        !state.copied_lines.is_empty()
                    };
                    let has_sel = !state.selected_rows.is_empty();
                    let can_del = if in_markers {
                        has_sel
                    } else {
                        doc.elements
                            .get(state.selected_elem)
                            .map(|el| {
                                let side = state.table_mode.side();
                                state
                                    .selected_rows
                                    .iter()
                                    .any(|&r| r < el.lines(side).len() && !el.is_base_line_row(side, r))
                            })
                            .unwrap_or(false)
                    };

                    if menu_item(ui, "Geri Al", "Ctrl+Z", can_undo) {
                        actions.push(AppAction::Undo);
                        ui.close_menu();
                    }
                    if menu_item(ui, "İleri Al", "Ctrl+Y", can_redo) {
                        actions.push(AppAction::Redo);
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Kopyala", "Ctrl+C", editable && has_sel) {
                        actions.push(if in_markers {
                            AppAction::CopySelectedMarkers
                        } else {
                            AppAction::CopySelectedLines
                        });
                        ui.close_menu();
                    }
                    if menu_item(ui, "Ekle+Yapıştır", "Ctrl+Shift+V", editable && has_copied) {
                        actions.push(if in_markers {
                            AppAction::PasteInsertMarkers
                        } else {
                            AppAction::PasteInsertLines
                        });
                        ui.close_menu();
                    }
                    if menu_item(ui, "Üzerine Yapıştır", "Ctrl+V", editable && has_copied) {
                        actions.push(if in_markers {
                            AppAction::PasteReplaceMarkers
                        } else {
                            AppAction::PasteReplaceLines
                        });
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Seçili Satırı Sil", "Delete", editable && can_del) {
                        actions.push(if in_markers {
                            AppAction::DeleteSelectedMarker
                        } else {
                            AppAction::DeleteSelectedLines
                        });
                        ui.close_menu();
                    }
                });

                // ── Görünüm ─────────────────────────────────────────────────────
                ui.menu_button("Görünüm", |ui| {
                    ui.set_min_width(230.0);
                    if ui
                        .checkbox(&mut state.always_on_top, "Her zaman ön planda")
                        .clicked()
                    {
                        actions.push(AppAction::ToggleAlwaysOnTop);
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.show_graphics, "Grafiği göster")
                        .clicked()
                    {
                        actions.push(AppAction::ToggleGraphics);
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(
                            &mut state.hide_readonly_columns,
                            "Düzenlenemeyen sütunları gizle",
                        )
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(
                            &mut state.preset_name_as_comment,
                            "Yorum olarak standart nitelikler",
                        )
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.checkbox(&mut state.show_detail_columns, "Detay sütunları göster (14 sütun)");
                    ui.checkbox(&mut state.show_dimensions, "Kanvas ölçü etiketleri");
                    ui.separator();
                    if ui
                        .checkbox(&mut state.show_status_bar, "Statü çubuğu")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .checkbox(&mut state.toolbars.standard, "Araç çubuğu")
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button("Görünüm Teması", |ui| {
                        ui.set_min_width(190.0);
                        let mut next_theme = state.user_settings.ui_theme;
                        if ui
                            .radio_value(&mut next_theme, UiTheme::Modern, "Modern Stüdyo")
                            .clicked()
                        {
                            state.user_settings.ui_theme = UiTheme::Modern;
                            set_classic_theme(false);
                            apply_win32_theme(ui.ctx());
                            actions.push(AppAction::SaveUserSettings);
                            ui.close_menu();
                        }
                        if ui
                            .radio_value(
                                &mut next_theme,
                                UiTheme::StollClassic,
                                "Klasik Stoll M1plus",
                            )
                            .clicked()
                        {
                            state.user_settings.ui_theme = UiTheme::StollClassic;
                            set_classic_theme(true);
                            apply_win32_theme(ui.ctx());
                            actions.push(AppAction::SaveUserSettings);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Satır Özellikleri", |ui| {
                        ui.set_min_width(220.0);
                        ui.horizontal(|ui| {
                            ui.label("Satır yüksekliği:");
                            let cur_rh = state.user_settings.grid_row_height.unwrap_or(28.0);
                            if ui.small_button(" - ").clicked() {
                                let next = (cur_rh - 1.0).clamp(16.0, 48.0).round();
                                state.user_settings.grid_row_height = Some(next);
                                actions.push(AppAction::SaveUserSettings);
                            }
                            ui.label(format!("{:.0} px", cur_rh));
                            if ui.small_button(" + ").clicked() {
                                let next = (cur_rh + 1.0).clamp(16.0, 48.0).round();
                                state.user_settings.grid_row_height = Some(next);
                                actions.push(AppAction::SaveUserSettings);
                            }
                            if ui.small_button("Otomatik").clicked() {
                                state.user_settings.grid_row_height = None;
                                actions.push(AppAction::SaveUserSettings);
                            }
                        });
                        if ui
                            .checkbox(
                                &mut state.user_settings.bold_grid_values,
                                "Tablo değerlerini koyu yaz",
                            )
                            .changed()
                        {
                            actions.push(AppAction::SaveUserSettings);
                        }
                    });
                });

                // ── Çizgiler-Giriş ──────────────────────────────────────────────
                ui.menu_button("Çizgiler-Giriş", |ui| {
                    ui.set_min_width(220.0);
                    if ui
                        .radio_value(
                            &mut state.sign_mode,
                            SignMode::Cartesian,
                            "+: Sağa doğru, -: Sola doğru",
                        )
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    if ui
                        .radio_value(
                            &mut state.sign_mode,
                            SignMode::Knitting,
                            "+: Arttır, -: Reglan",
                        )
                        .clicked()
                    {
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.add_enabled_ui(editable, |ui| {
                        let mut tip_a = doc.header.hand_knitting_method;
                        if ui
                            .checkbox(&mut tip_a, "Kalıb örnekleri için tip A")
                            .changed()
                        {
                            undo.push("Kalıb örnekleri için tip A", doc);
                            doc.header.hand_knitting_method = tip_a;
                            doc.dirty = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.menu_button("Başlama", |ui| {
                            let mut fst = doc.header.form_start_type;
                            if ui
                                .radio_value(&mut fst, 1, "Önce arttır sonra ör")
                                .changed()
                            {
                                undo.push("Başlama tipi", doc);
                                doc.header.form_start_type = fst;
                                doc.dirty = true;
                                ui.close_menu();
                            }
                            if ui
                                .radio_value(&mut fst, 2, "Önce ör sonra arttır")
                                .changed()
                            {
                                undo.push("Başlama tipi", doc);
                                doc.header.form_start_type = fst;
                                doc.dirty = true;
                                ui.close_menu();
                            }
                        });
                    });
                });

                // ── Tablolar ────────────────────────────────────────────────────
                let switch_table_mode = |doc: &mut FormDocument,
                                         undo: &mut UndoStack,
                                         state: &mut UiState,
                                         mode: TableMode,
                                         side: LineSide| {
                    flush_active_grid_edit(doc, undo, state);
                    state.table_mode = mode;
                    state.active_table_side = side;
                    let len = doc
                        .elements
                        .get(state.selected_elem)
                        .map(|el| {
                            if mode.is_markers() {
                                match side {
                                    LineSide::Left => el.left_points.len(),
                                    LineSide::Right => el.right_points.len(),
                                }
                            } else {
                                el.lines(side).len()
                            }
                        })
                        .unwrap_or(0);
                    if len > 0 {
                        state.select_single_row(0);
                    } else {
                        state.selected_rows.clear();
                        state.focused_cell = None;
                    }
                };
                ui.menu_button("Tablolar", |ui| {
                    ui.set_min_width(200.0);
                    if menu_radio_item(
                        ui,
                        "Sol çizgiler",
                        "F7",
                        state.table_mode == TableMode::LeftLines,
                        true,
                    ) {
                        switch_table_mode(doc, undo, state, TableMode::LeftLines, LineSide::Left);
                        ui.close_menu();
                    }
                    if menu_radio_item(
                        ui,
                        "Sağ çizgiler",
                        "F8",
                        state.table_mode == TableMode::RightLines,
                        !mirrored,
                    ) {
                        switch_table_mode(doc, undo, state, TableMode::RightLines, LineSide::Right);
                        ui.close_menu();
                    }
                    if menu_radio_item(
                        ui,
                        "Sol işaretler",
                        "F9",
                        state.table_mode == TableMode::LeftMarkers,
                        true,
                    ) {
                        switch_table_mode(doc, undo, state, TableMode::LeftMarkers, LineSide::Left);
                        ui.close_menu();
                    }
                    if menu_radio_item(
                        ui,
                        "Sağ işaretler",
                        "F10",
                        state.table_mode == TableMode::RightMarkers,
                        !mirrored,
                    ) {
                        switch_table_mode(
                            doc,
                            undo,
                            state,
                            TableMode::RightMarkers,
                            LineSide::Right,
                        );
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Sol ile sağ tarafı değiştir", "", !mirrored) {
                        actions.push(AppAction::SwapLeftRight);
                        ui.close_menu();
                    }
                });

                // ── Pencere (Çoklu açık kalıp yönetimi) ────────────────────────
                let win_title = if open_docs.len() > 1 {
                    format!("Pencere ({})", open_docs.len())
                } else {
                    "Pencere".to_string()
                };
                ui.menu_button(win_title, |ui| {
                    ui.set_min_width(270.0);
                    let multi = open_docs.len() > 1;
                    let any_dirty = open_docs.iter().any(|d| d.dirty);
                    if menu_item(ui, "Sonraki Kalıp", "Ctrl+Tab", multi) {
                        actions.push(AppAction::NextDoc);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Önceki Kalıp", "Ctrl+Shift+Tab", multi) {
                        actions.push(AppAction::PrevDoc);
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Tümünü Kaydet", "Ctrl+Shift+S", any_dirty) {
                        actions.push(AppAction::SaveAll);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Aktif Kalıbı Kapat", "Ctrl+W", true) {
                        actions.push(AppAction::CloseActiveDoc);
                        ui.close_menu();
                    }
                    if !open_docs.is_empty() {
                        ui.separator();
                        for (idx, d) in open_docs.iter().enumerate() {
                            let star = if d.dirty { " *" } else { "" };
                            let lbl = format!("{}. {}{}", idx + 1, d.title, star);
                            if menu_radio_item(ui, &lbl, "", d.active, true) {
                                actions.push(AppAction::SwitchToDoc(idx));
                                ui.close_menu();
                            }
                        }
                    }
                });

                // ── ? ───────────────────────────────────────────────────────────
                ui.menu_button("?", |ui| {
                    ui.set_min_width(210.0);
                    if menu_item(ui, "Yardım konuları", "F1", true) {
                        actions.push(AppAction::ShowHelp);
                        ui.close_menu();
                    }
                    if menu_item(ui, "Hakkında & Güncellemeler...", "", true) {
                        actions.push(AppAction::ShowAbout);
                        ui.close_menu();
                    }
                });
            });
        });

    // Thin divider below menu bar
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.top()),
            egui::pos2(rect.right(), rect.top()),
        ],
        Stroke::new(1.0_f32, colors::BORDER_LIGHT),
    );
}

/// Render the streamlined Modern Light Studio single-row toolbar.
pub fn show_toolbar(
    ui: &mut Ui,
    doc: &mut FormDocument,
    undo: &mut UndoStack,
    state: &mut UiState,
    available_update_tag: Option<&str>,
    compare_active: bool,
    compare_density: Option<(f64, f64, f64)>,
    actions: &mut Vec<AppAction>,
) {
    if !state.toolbars.standard {
        return;
    }
    let can_undo = !compare_active && undo.can_undo();
    let can_redo = !compare_active && undo.can_redo();
    let elem = doc.elements.get(state.selected_elem);
    let mirrored = elem.map(|e| e.mirrored).unwrap_or(true);
    let in_markers = state.table_mode.is_markers();

    Frame::NONE
        .fill(card_bg())
        .inner_margin(Margin {
            left: 8,
            right: 8,
            top: 5,
            bottom: 5,
        })
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);

                // ── Icon-Only File actions + Always-on-Top Pin ───────────────────
                if studio_icon_only_btn(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::NewFile),
                    "Yeni Kalıp (Ctrl+N)",
                    false,
                    true,
                ) {
                    actions.push(AppAction::NewFile);
                }
                if studio_icon_only_btn(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::OpenFile),
                    "Kalıp Aç (.shp / .shv) (Ctrl+O)",
                    false,
                    true,
                ) {
                    actions.push(AppAction::OpenShp);
                }
                if studio_icon_only_btn(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::SaveFile),
                    "Kalıbı Kaydet (Ctrl+S)",
                    false,
                    !compare_active,
                ) {
                    actions.push(AppAction::Save);
                }
                if studio_icon_only_btn(
                    ui,
                    ChipIcon::Glyph(if state.always_on_top {
                        StudioGlyph::PinActive
                    } else {
                        StudioGlyph::Pin
                    }),
                    "Her Zaman Üstte (Pencereyi sabitle)",
                    state.always_on_top,
                    true,
                ) {
                    state.always_on_top = !state.always_on_top;
                    actions.push(AppAction::ToggleAlwaysOnTop);
                }

                tb_sep(ui);

                // ── Undo / Redo ──────────────────────────────────────────────────
                if studio_icon_chip(ui, ChipIcon::Glyph(StudioGlyph::Undo), "Geri Al", "Geri Al (Ctrl+Z)", false, can_undo) {
                    actions.push(AppAction::Undo);
                }
                if studio_icon_chip(ui, ChipIcon::Glyph(StudioGlyph::Redo), "İleri Al", "İleri Al (Ctrl+Y)", false, can_redo) {
                    actions.push(AppAction::Redo);
                }

                tb_sep(ui);

                // ── 1 cm İlmek Yoğunluğu (mandatory direct toolbar input) ────────
                let (cur_dx, cur_dy, cur_base_mm) = if compare_active {
                    compare_density.unwrap_or((
                        doc.header.density_x,
                        doc.header.density_y,
                        doc.header.density_base_mm,
                    ))
                } else {
                    (
                        doc.header.density_x,
                        doc.header.density_y,
                        doc.header.density_base_mm,
                    )
                };
                let factor = (cur_base_mm / 10.0).max(0.1);
                let mut new_dx: Option<f64> = None;
                let mut new_dy: Option<f64> = None;

                ui.label(
                    egui::RichText::new("1 cm Yoğunluk:")
                        .font(bold_font(11.0))
                        .color(colors::TEXT_SECONDARY),
                );

                toolbar_micro_icon(ui, IconKind::HorizontalArrow, 14.0);
                if let Some(txt) = win32_numeric_text_edit(
                    ui,
                    "tb_density_x_1cm",
                    format!("{:.2}", cur_dx / factor),
                    48.0,
                    true,
                ) {
                    if let Ok(v) = txt.trim().replace(',', ".").parse::<f64>() {
                        if v >= 0.0 && v.is_finite() {
                            let stored = if v <= 0.0 {
                                0.0
                            } else {
                                (v * factor).clamp(1.0, 500.0)
                            };
                            if (stored - cur_dx).abs() > 1e-6 {
                                new_dx = Some(stored);
                            }
                        }
                    }
                }

                toolbar_micro_icon(ui, IconKind::VerticalArrow, 14.0);
                if let Some(txt) = win32_numeric_text_edit(
                    ui,
                    "tb_density_y_1cm",
                    format!("{:.2}", cur_dy / factor),
                    48.0,
                    true,
                ) {
                    if let Ok(v) = txt.trim().replace(',', ".").parse::<f64>() {
                        if v >= 0.0 && v.is_finite() {
                            let stored = if v <= 0.0 {
                                0.0
                            } else {
                                (v * factor).clamp(1.0, 500.0)
                            };
                            if (stored - cur_dy).abs() > 1e-6 {
                                new_dy = Some(stored);
                            }
                        }
                    }
                }

                if new_dx.is_some() || new_dy.is_some() {
                    actions.push(AppAction::SetDensity {
                        density_x: new_dx,
                        density_y: new_dy,
                    });
                }

                tb_sep(ui);

                // ── Mode & View toggles ──────────────────────────────────────────
                if studio_icon_chip(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::Mirror),
                    "Aynalama",
                    "Sağ tarafı otomatik aynala",
                    mirrored,
                    !compare_active,
                ) {
                    actions.push(AppAction::MirrorToggled(!mirrored));
                }

                if studio_icon_chip(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::Columns),
                    "Detaylar",
                    "Basamak, Faktör, Arta kalan ve Grup sütunlarını göster/gizle",
                    state.show_detail_columns,
                    !compare_active,
                ) {
                    state.show_detail_columns = !state.show_detail_columns;
                }

                if studio_icon_chip(
                    ui,
                    ChipIcon::Bitmap(IconKind::LeftMarkers),
                    "İşaretler",
                    "Çizgiler / İşaretler görünümü arasında geçiş yap (F7/F9)",
                    in_markers,
                    !compare_active,
                ) {
                    flush_active_grid_edit(doc, undo, state);
                    if in_markers {
                        state.table_mode = match state.active_table_side {
                            LineSide::Left => TableMode::LeftLines,
                            LineSide::Right if !mirrored => TableMode::RightLines,
                            LineSide::Right => TableMode::LeftLines,
                        };
                    } else {
                        state.table_mode = match state.active_table_side {
                            LineSide::Left => TableMode::LeftMarkers,
                            LineSide::Right if !mirrored => TableMode::RightMarkers,
                            LineSide::Right => TableMode::LeftMarkers,
                        };
                    }
                    let target_side = state.table_mode.side();
                    let len = doc
                        .elements
                        .get(state.selected_elem)
                        .map(|el| {
                            if state.table_mode.is_markers() {
                                match target_side {
                                    LineSide::Left => el.left_points.len(),
                                    LineSide::Right => el.right_points.len(),
                                }
                            } else {
                                el.lines(target_side).len()
                            }
                        })
                        .unwrap_or(0);
                    if len > 0 {
                        state.select_single_row(0);
                    } else {
                        state.selected_rows.clear();
                        state.focused_cell = None;
                    }
                }

                if studio_icon_chip(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::Columns),
                    "Karşılaştır",
                    "Birden fazla kalıbı hayalet katmanlarla üst üste karşılaştır",
                    compare_active,
                    true,
                ) {
                    actions.push(AppAction::ToggleCompareMode);
                }

                if studio_icon_chip(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::Settings),
                    "Ayarlar",
                    "Genel kesim verileri, varsayılan yoğunluk ve şablon ayarları",
                    state.settings_popover_open,
                    true,
                ) {
                    state.settings_popover_open = !state.settings_popover_open;
                }

                if studio_icon_chip(
                    ui,
                    ChipIcon::Glyph(StudioGlyph::Info),
                    "Hakkında",
                    "Uygulama hakkında, sürüm ve güncellemeler",
                    state.about_open,
                    true,
                ) {
                    actions.push(AppAction::ShowAbout);
                }

                if let Some(tag) = available_update_tag {
                    if studio_flashing_update_alert(ui, tag) {
                        actions.push(AppAction::ShowAbout);
                    }
                }
            });
        });

    // Crisp 1px bottom border under toolbar strip
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.top()),
            egui::pos2(rect.right(), rect.top()),
        ],
        Stroke::new(1.0_f32, colors::BORDER_MID),
    );
}

#[derive(Clone, Copy)]
enum ChipIcon {
    Bitmap(IconKind),
    Glyph(StudioGlyph),
}

fn toolbar_micro_icon(ui: &mut Ui, kind: IconKind, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon(ui.painter(), rect, kind, true);
}

fn studio_icon_only_btn(
    ui: &mut Ui,
    icon: ChipIcon,
    tooltip: &str,
    active: bool,
    enabled: bool,
) -> bool {
    let size = vec2(26.0, 24.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);

    let (fill, border) = if !enabled {
        (colors::INPUT_DISABLED_BG, colors::BORDER_LIGHT)
    } else if active {
        (colors::WIN_BLUE_FILL, colors::WIN_BLUE)
    } else if resp.hovered() {
        (colors::WIN_BLUE_HOVER, colors::WIN_BLUE)
    } else {
        (card_bg(), colors::BORDER_MID)
    };
    let glyph_col = if !enabled {
        colors::TEXT_DISABLED
    } else if active {
        colors::WIN_BLUE
    } else {
        colors::TEXT_BLACK
    };

    let painter = ui.painter();
    painter.rect_filled(rect, ui_radius(4), fill);
    painter.rect_stroke(
        rect,
        ui_radius(4),
        Stroke::new(if active { 1.5_f32 } else { 1.0_f32 }, border),
        egui::StrokeKind::Inside,
    );

    let ic_rect = Rect::from_center_size(rect.center(), vec2(16.0, 16.0));
    match icon {
        ChipIcon::Bitmap(ic) => paint_icon(painter, ic_rect, ic, enabled),
        ChipIcon::Glyph(gl) => paint_studio_glyph(painter, ic_rect, gl, glyph_col),
    }

    let clicked = enabled && resp.clicked();
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip);
    }
    clicked
}

fn studio_icon_chip(
    ui: &mut Ui,
    icon: ChipIcon,
    label: &str,
    tooltip: &str,
    active: bool,
    enabled: bool,
) -> bool {
    let text_col = if !enabled {
        colors::TEXT_DISABLED
    } else if active {
        colors::WIN_BLUE
    } else {
        colors::TEXT_BLACK
    };
    let font = if active { bold_font(11.0) } else { regular_font(11.0) };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, text_col);
    let w = (18.0 + galley.size().x + 14.0).max(32.0);
    let h = 24.0;

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);

    let (fill, border) = if !enabled {
        (colors::INPUT_DISABLED_BG, colors::BORDER_LIGHT)
    } else if active {
        (colors::WIN_BLUE_FILL, colors::WIN_BLUE)
    } else if resp.hovered() {
        (colors::WIN_BLUE_HOVER, colors::WIN_BLUE)
    } else {
        (card_bg(), colors::BORDER_MID)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, ui_radius(4), fill);
    painter.rect_stroke(
        rect,
        ui_radius(4),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );

    let text_x = match icon {
        ChipIcon::Bitmap(ic) => {
            let ic_rect = Rect::from_min_size(
                egui::pos2(rect.left() + 6.0, rect.center().y - 7.0),
                vec2(14.0, 14.0),
            );
            paint_icon(painter, ic_rect, ic, enabled);
            ic_rect.right() + 4.0
        }
        ChipIcon::Glyph(gl) => {
            let ic_rect = Rect::from_min_size(
                egui::pos2(rect.left() + 6.0, rect.center().y - 7.0),
                vec2(14.0, 14.0),
            );
            paint_studio_glyph(painter, ic_rect, gl, text_col);
            ic_rect.right() + 4.0
        }
    };
    painter.galley(
        egui::pos2(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        text_col,
    );

    let clicked = enabled && resp.clicked();
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip);
    }
    clicked
}

fn studio_flashing_update_alert(ui: &mut Ui, tag: &str) -> bool {
    // Request periodic repaint ONLY while this update alert is visible (~2 Hz pulse).
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(250));
    let t = ui.input(|i| i.time);
    let pulse = ((t * std::f64::consts::TAU * 2.0).sin() * 0.5 + 0.5) as f32;

    let label = format!("Yeni sürüm çıktı ({tag})");
    let text_col = Color32::from_rgb(0x99, 0x1B, 0x1B);
    let galley = ui
        .painter()
        .layout_no_wrap(label, bold_font(11.0), text_col);
    let arrow_w = 13.0;
    let size = vec2(arrow_w + galley.size().x + 18.0, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    let fill = if resp.hovered() {
        Color32::from_rgb(0xFE, 0xCA, 0xCA)
    } else {
        Color32::from_rgb(0xFE, 0xE2, 0xE2)
    };
    let border_alpha = if resp.hovered() {
        255
    } else {
        (90.0 + pulse * 165.0).round() as u8
    };
    let border = Color32::from_rgba_unmultiplied(0xDC, 0x26, 0x26, border_alpha);

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(4), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(2.0_f32, border),
        egui::StrokeKind::Inside,
    );
    let arrow_rect = Rect::from_min_size(
        egui::pos2(rect.left() + 6.0, rect.center().y - 5.5),
        vec2(11.0, 11.0),
    );
    paint_studio_glyph(
        painter,
        arrow_rect,
        StudioGlyph::UpdateAlert,
        Color32::from_rgb(0xDC, 0x26, 0x26),
    );
    painter.galley(
        egui::pos2(
            arrow_rect.right() + 4.0,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        text_col,
    );
    let clicked = resp.clicked();
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text("Yeni sürüm mevcut — güncelleme detayları ve indirme için tıklayın");
    clicked
}

fn tb_sep(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(6.0, 22.0), Sense::hover());
    let x = rect.center().x;
    ui.painter().line_segment(
        [egui::pos2(x, rect.top() + 3.0), egui::pos2(x, rect.bottom() - 3.0)],
        Stroke::new(1.0_f32, colors::BORDER_MID),
    );
}

fn menu_item(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    let btn = egui::Button::new(label).shortcut_text(shortcut);
    ui.add_enabled(enabled, btn).clicked()
}

fn menu_radio_item(
    ui: &mut Ui,
    label: &str,
    shortcut: &str,
    selected: bool,
    enabled: bool,
) -> bool {
    let prefix = if selected { "● " } else { "   " };
    let text = format!("{prefix}{label}");
    let btn = egui::Button::new(egui::RichText::new(text).font(regular_font(11.5)))
        .shortcut_text(shortcut);
    ui.add_enabled(enabled, btn).clicked()
}

/// Draw a small mini shape preview thumbnail inside `rect` (used by Left Panel element strip & Top Panel).
pub fn paint_shape_thumbnail(
    painter: &egui::Painter,
    rect: Rect,
    polylines_mm: &[(&[stoll_kalip_editoru::math::Vec2], Color32, f32)],
    bounds: (f64, f64, f64, f64),
    draw_center_axis: bool,
    selected_border: Option<Color32>,
) {
    painter.rect_filled(rect, CornerRadius::ZERO, colors::CANVAS_BLUE);

    let (min_x, max_x, min_y, max_y) = bounds;
    let span_x = (max_x - min_x).abs().max(1.0);
    let span_y = (max_y - min_y).abs().max(1.0);
    let pad = 6.0;
    let inner = rect.shrink(pad);
    if inner.width() <= 2.0 || inner.height() <= 2.0 {
        return;
    }

    let scale = (inner.width() as f64 / span_x).min(inner.height() as f64 / span_y);
    let cx_world = 0.5 * (min_x + max_x);
    let cy_world = 0.5 * (min_y + max_y);
    let to_screen = |x: f64, y: f64| -> egui::Pos2 {
        let sx = inner.center().x + ((x - cx_world) * scale) as f32;
        let sy = inner.center().y - ((y - cy_world) * scale) as f32;
        egui::pos2(sx, sy)
    };

    // White dash-dot center axis (X = 0)
    if draw_center_axis {
        let x0 = to_screen(0.0, 0.0).x.clamp(rect.left() + 2.0, rect.right() - 2.0);
        let mut y = rect.top() + 3.0;
        let mut long = true;
        while y < rect.bottom() - 3.0 {
            let seg = if long { 6.0 } else { 2.0 };
            let y_end = (y + seg).min(rect.bottom() - 3.0);
            painter.line_segment(
                [egui::pos2(x0, y), egui::pos2(x0, y_end)],
                Stroke::new(1.0_f32, colors::AXIS_WHITE),
            );
            y = y_end + 3.0;
            long = !long;
        }
    }

    // Draw polylines
    for &(pts, color, width) in polylines_mm {
        if pts.len() >= 2 {
            let screen_pts: Vec<egui::Pos2> = pts.iter().map(|p| to_screen(p.x, p.y)).collect();
            painter.add(egui::Shape::line(screen_pts, Stroke::new(width, color)));
        }
    }

    // Frame border
    let border_col = selected_border.unwrap_or(colors::BORDER_3D_LO);
    let border_w: f32 = if selected_border.is_some() { 1.5 } else { 1.0 };
    painter.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(border_w, border_col),
        egui::StrokeKind::Inside,
    );
}
