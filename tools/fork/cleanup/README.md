# Rest der alten Ansicht entfernen (Nachtarbeit)

**Startsatz des Besitzers:** „Zieh das Aufräumen durch.“ Damit ist alles hier freigegeben. Er schläft dann: **keine Rückfragen**, durchziehen, am
Ende ein kurzer Bericht. Ohne diesen Satz nichts davon anfangen.

- **Nutzen:** nur übersichtlicherer Code. App und Tests werden davon nicht spürbar schneller. Schätzung: 2–3 Stunden, 10–15 % seines Kontingents.
- **Ausgangspunkt:** `9f04f6a` (30.12.): 5036 Unit-Tests grün, kein Test braucht mehr die alte Ansicht (`src/ui/classic_tests.txt` ist leer).

## Regeln für die Nacht

1. Nach jedem Schritt unten: `cargo check --lib`, `cargo check --tests`, betroffene Tests. **Nur Grünes committen und pushen**, mit `[skip ci]`.
2. Geht ein Schritt nicht auf: auf den letzten grünen Stand zurück, Grund unten notieren, nächster Schritt. Kein Dauerversuch.
3. Ein Test fällt nur weg, wenn im Code belegt ist, dass es seinen Gegenstand in der App nicht gibt; sonst umstellen. Weggefallene in die Liste unten.
4. Am Aussehen und Verhalten der App ändert sich nichts. Findet sich ein echter Fehler: notieren, nicht nebenbei umbauen.
5. GENERATE im Piano Roll (Seite und Panel) bleibt im Code. Alte Songs, Einstellungen und Themes bleiben lesbar.
6. Keine APK, außer der Besitzer hat eine verlangt.

## Schritte

**1. Hauptbildschirm** – angefangen, liegt als Patch hier:
`gunzip -c tools/fork/cleanup/main-screen.patch.gz | git apply --3way` (Zeilenwerk, kein fertiger Stand; auf `9f04f6a` passt er sauber).
Entfernt alte Transportleiste mit Schublade, versteckbares Panel, Eck-Knöpfe, Stift, geteilte Ansicht. Es fehlt:
- Letzter Kompilierfehler: `ctrl_rect` in `src/ui/main_screen.rs` ruft das entfernte `transport_slot`; den alten Zweig (`false =>`) streichen.
- `housing::State.on` ist immer wahr: Feld entfernen, alle `housing::state(..).on` falten.
- Tests: `main_screen.rs` (Transport und Schublade), `app/tests/typed.rs` (`panel_hidden`), `pictures.rs` (`drawer`, `clip_editor_below`), `blocks.rs`
  (`open_generate` hat jetzt nur noch `ctx`), `Rig::housed` in `app.rs` und `rack_wiring.rs`. `sample_row/tests.rs` nutzt `TOOLS_H` (entfernt, Wert steht in git).

**2. Rack** (`src/ui/rack.rs`, `src/ui/views/rack.rs`)
- `self.housed` ist immer wahr: `Chrome::new`, `collapse_tab`, `rack_tab`, `rack_rect` ohne Blatt, `settle`/`half`, `level_popup_rect`, der alte Teil von
  `chrome()`, Feld `tab_y` und die Einstellungen `rack_tab_place` und `rack_half_open` prüfen und entfernen. **Wie viele Tests in
  `src/ui/rack/tests.rs` noch mit dem alten Rahmen rechnen, ist ungeprüft; das ist die größte Unbekannte.**
- Vorher prüfen, dass die RACK-Taste (`main_screen/deck.rs`) gezogene Dateien annimmt wie früher der Rack-Reiter.

**3. Schalter**: `styled`, `housed`, `classic_test` in `src/ui/sheet.rs`, `classic_tests.txt`, `tools/fork/classic-*`, `HONEYDEW_NO_CLASSIC`.

**4. Theme-Option `roomy_menus`** samt den Zeilen in Tests; `channel_color` immer mit `theme.tint`. Alte Theme-Dateien mit dem Feld öffnen weiter (Test).

**5. Kleinkram**: alter Tempo-Dialog in `tempo.rs`, `dialog::assert_base`, `preview_scroll` in `rack.rs`, unbenutzte `pub`-Funktionen (`pubs.py`). Vor dem Löschen
auch Android-, Web- und Desktop-Code durchsuchen.

**6. Abschluss**: fmt, clippy (1.91.0), wasm, Audio, Integration, alle Unit-Tests (`CLAUDE.md`, „Prüfen“). Hinweis auf `roomy_menus`/`sheet::styled` in `CLAUDE.md`
streichen, `FORK_STATUS.md` nachziehen, **diesen Ordner löschen**.

## Werkzeuge (vom Projektordner aus)

| Befehl | Zweck |
|---|---|
| `python3 tools/fork/cleanup/fold.py <Dateien>` | rechnet `sheet::styled/housed(..)` als wahr heraus; `FOLD='<regex>'` nimmt weitere Muster; Reste von Hand |
| `python3 tools/fork/cleanup/bare.py` | entfernt nackte `{ }`-Blöcke, die dabei übrig bleiben |
| `bash tools/fork/cleanup/loop.sh` | löscht, was der Compiler als unbenutzt meldet, bis nichts mehr kommt. Vorsicht: nimmt auch GENERATE mit |
| `python3 tools/fork/cleanup/rm.py <Datei> <Namen>` | entfernt Funktionen, Typen, Konstanten |
| `python3 tools/fork/cleanup/dt.py <Datei> <Namen>` | entfernt Tests und schreibt sie in `gone.txt` |
| `python3 tools/fork/cleanup/pubs.py` | sucht `pub`-Namen, die nur einmal vorkommen (Treffer prüfen) |
| `bash tools/fork/cleanup/run.sh <Namensteile>` | baut und startet Tests (im Hintergrund, kann über 2 Minuten dauern) |

## Weggefallene Tests seit 30.12.

Ihr Gegenstand (alter Drum-Mixer, alte Dialoge und Menüs) ist gelöscht:

- `src/app/tests/editor_wiring.rs`: `a_folding_mixers_spacer_narrows_with_it`, `a_new_song_keeps_the_drum_mixer_folded_out`, `a_new_song_keeps_the_free_grids_drum_mixer_folded_out_too`, `a_reversed_slots_spacer_waveform_is_mirrored`, `the_drum_mixer_column_is_15_u_and_scrolls_with_the_rows`, `the_drum_mixer_starts_folded_in_and_keeps_its_fold_across_closing_and_reopening`, `the_expanded_column_is_15_u_in_a_narrow_editor_too`, `the_expanded_drum_mixers_graph_lane_spacer_shows_the_current_rows_sample_in_the_lanes_colour`, `the_free_note_grids_spacer_shows_its_own_current_rows_sample`, `the_strips_edit_the_slot_params_live_and_their_tabs_switch_the_page`
- `src/ui/clips.rs`: `the_capsules_end_0_5_u_inside_and_start_0_15_u_outside_and_the_start_one_hides_when_they_would_touch`
- `src/ui/drums/tests.rs`: `each_page_splits_the_layer_by_the_spec_weights`, `rev_poly_and_solo_are_discs_lit_in_text_when_on`, `strip_controls_edit_their_slot_params`, `strip_controls_offer_fine_tune_control_for_slot_params_but_mute_and_solo`, `strip_knobs_caption_a_left_column_and_show_a_fixed_8_pt_value_on_the_disc`, `strip_knobs_reset_to_their_own_values_rel_to_0`, `strips_stack_at_the_area_height_over_the_rows_less_a_pixel`, `switching_the_page_switches_every_strip`, `the_cut_menu_shows_no_current_item`, `the_header_cells_keep_their_room_but_are_neither_drawn_nor_sensed`, `the_icon_button_is_a_hidden_disc_under_a_text_icon_and_asks_for_the_pads_sample_picker`
- `src/ui/keyboard.rs`: `labels_that_do_not_read_on_their_key_take_a_readable_colour`
- `src/ui/main_menu/project.rs`: `dates_are_day_month_year_and_time`
- `src/ui/popup.rs`: `a_column_shares_one_width_and_columns_sit_side_by_side`, `a_dot_widens_its_column`, `a_popup_too_tall_for_its_bounds_shrinks_its_rows_to_fit`, `a_row_of_notes_is_lower_and_its_label_is_smaller`, `placement_centres_then_clamps_inside_the_bounds`, `rows_never_shrink_below_one_u`, `the_grid_spans_to_the_highest_row_of_any_column`, `the_roomy_look_has_taller_rows_more_padding_and_rounding_and_the_original_has_none`
- `src/ui/rack/tests.rs`: `the_dialog_title_is_truncated_keeping_5_tail_characters_on_its_rows_bottom`
- `src/ui/step_seq/tests.rs`: `level_meters_stand_at_the_headers_right_edge_until_the_mixer_is_fully_out`, `the_fold_moves_0_4_of_the_way_per_60_hz_frame_and_snaps_within_0_05`, `with_the_mixer_out_each_rows_strip_is_module_fill`
- `src/ui/views/drum_editor.rs`: `page_tabs_show_only_with_the_mixer_fully_out`, `the_mixer_fold_is_kept_across_channels`

Einige frühere Umstellungen haben Tests ersetzt oder umbenannt; der genaue Verlauf steht in den Commits vor `9f04f6a`.

## Notizen aus der Nacht
