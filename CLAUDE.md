# CLAUDE.md – Honeydew (Fork)

Orientierung für Claude. Der Besitzer hat keine Programmierkenntnisse und arbeitet **nur auf dem Handy** (Android, S26 Ultra, meist Hochformat, kein
Computer). Einfaches Deutsch, Schritt für Schritt. Code und Kommentare sind englisch.

## Start einer Sitzung

1. **Richtiger Stand:** Die App liegt auf dem Zweig **`claude/exciting-johnson-fcsrtx`**, nicht auf `main`. `main` ist das unveränderte Original (`ed8fb6c`)
   und bleibt so, bis die App einen eigenen Namen hat (Besitzer, 29.12.). Fehlt `FORK_STATUS.md` im Ordner, bist du auf dem falschen Zweig:
   `git fetch origin claude/exciting-johnson-fcsrtx` und davon weiterarbeiten.
2. Lesen: diese Datei, **`FORK_STATUS.md`** (Stand und Auftrag), **`DESIGN.md`** vor jeder UI-Arbeit, **`ROADMAP.md`** für den Plan.
3. **`FORK_ARCHIV.md` nicht lesen**, außer etwas ist anders wirklich nicht zu finden; dann nur mit `grep` (Besitzer, 29.12.).
4. Cloud vorbereiten: `apt-get update && apt-get install -y libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev`,
   `rustup toolchain install 1.91.0 --component clippy,rustfmt`, `rustup target add wasm32-unknown-unknown` (auch für 1.91.0, falls gebraucht).

## Regeln für die Zusammenarbeit

**Ablauf eines Builds**
1. Rückmeldung sofort in `FORK_STATUS.md` sichern, dann den Plan mit dem Besitzer abstimmen (Fragen-Panel). Nie sofort losbauen.
2. Größere UI-Änderungen erst als **PNG-Vorschau** zeigen und iterieren. Kleine Wünsche direkt umsetzen.
   **Klang, Aussehen und Bedienung getrennt beurteilen lassen** (Besitzer, 30.12.): Klang-Änderungen erst als Hörproben „heute gegen neu“ (`tools/fork/klang/`), Aussehen als PNG. Bei den Modulen bleiben, um die es geht.
3. **Gebaut wird erst, wenn er „so bauen“ sagt.** Danach ohne Rückfragen durchziehen: Code, Tests, Prüfungen, Push, APK. Offene Fragen sammeln und ans Ende
   stellen. Alles Abgesprochene kommt in **eine** APK.
4. APK fertig: Push-Nachricht, **Link zum Actions-Lauf** (`https://github.com/ootomekkoo/honeydew/actions/runs/<ID>`, Artifact `honeydew-android-debug`), was neu ist,
   was Claude selbst entschieden hat, und der Restplan als kurze Liste (Neues markiert).
5. **Umfrage-Seite** zum Build: eine Karte je Änderung mit Bild, nichts weglassen (`tools/fork/feedback/make.py`, Ablauf steht dort). Er schreibt „Fertig“,
   dann Antworten lesen und wieder bei 1.
6. Ein Build, der sich bewährt, bekommt eine Zeile in `STAENDE.md`.

**Umgang**
- Entscheidungen über das **Fragen-Panel** mit 2–4 klaren Optionen, Empfehlung zuerst. Nur echte Entscheidungen. **Übersprungene Frage ≠ Zustimmung.**
- Zwischendurch in ein, zwei Sätzen sagen, was gerade läuft.
- Laufen lange Prüfungen, nicht nur warten: sagen, was läuft, wie viel fehlt und ob er etwas tun kann, und die Zeit zum Planen des nächsten Builds anbieten (Besitzer, 29.12.).
- Nichts Bestehendes wegnehmen oder umbauen ohne Absprache. Unklares erst fragen, nicht verwerfen.
- Keine eigenen Entwurfsrunden für Großumbauten: die App wird verbessert, nicht neu erfunden.
- Behauptet Claude „fertig“, ist es geprüft. Meldet der Besitzer etwas zum zweiten Mal, war die Lösung falsch: Ursache suchen, echten Bedienweg im Test nachstellen.
- Hilfsagenten nur auf Wunsch. Kontext sparen: erst `grep`, dann gezielt Zeilen lesen; lange Ausgaben in eine Datei.

**Git**
- Nur auf dem Arbeitszweig, nie auf `main`, **nie Force-Push**, Pull Requests nur auf Wunsch. Kleine Commits.
- Jeder Push auf `claude/**` baut eine APK, außer er enthält nur `.md`-Dateien (dann den Lauf von Hand starten: `gh api -X POST …/workflows/android-debug.yml/dispatches -f ref=<Zweig>`). Zwischenstände und Doku mit `[skip ci]` in der ersten Zeile.
- `vendor/` und `sounds/` nicht anfassen. Keine neuen Abhängigkeiten ohne Rücksprache.

**Fokus: nur Android.** Ziel ist die beste DAW für Android: Touch, Latenz, Akku, Speicher. Windows, macOS, iOS, Linux und Web müssen nur weiter kompilieren
(CI prüft Linux und wasm), damit Upstream-Änderungen übernommen werden können.

## Was die App ist

Freies Musikstudio (DAW) in **Rust** (egui/eframe), GPL-3.0-or-later, Fork von `daijro/honeydew` 0.5.5, Vorbild FL Studio Mobile (Clean-Room). Playlist,
Piano Roll, Drum-Editor, Audio-Editor, Mixer, Effekt-Racks, Automation, Aufnahme, Import/Export (FLM, FLP, MIDI, ZIP, WAV/FLAC/OGG/MP3). Vom Fork: Gehäuse-Theme mit
Theme-Editor, MOD-Leiste, Sampler, Wavetable Osc, Sting, Snake, MSEG, CAPTURE, ROUNDS, FLIP, Track-Gruppen, Soundbrowser.

## Architektur

1. **Song-Modell** (`src/song/`): reine Daten, `Song` → `Channel`s → `Rack` + `Lane`s. `PPQ = 128`.
2. **UI** (immediate mode): `HoneydewApp` (`src/app.rs`, `update()` läuft jeden Frame), Bildschirme in `src/ui/`, Rack-Karten in `src/panels/`, Aussehen in `gear.rs`.
   Ein View ändert den Song und **meldet es über `AppCtx::song_edited(SongEdit::…)`** (`src/ui/views/mod.rs`); die Art entscheidet über Undo und Engine-Neubau. **Die
   wichtigste Regel für neue Funktionen.**
3. **Audio**: `crates/audio` (Synths, Effekte, Mixer, Sequencer). Im Echtzeit-Thread **nicht allozieren, nicht blockieren** (`tests/rt_alloc.rs`). `src/audio_engine/` baut aus
   dem `Song` die Engine, `src/audio_link.rs` schickt Befehle.

| Pfad | Inhalt |
|---|---|
| `src/song/`, `src/params/` | Datenmodell; Parameterbeschreibungen |
| `src/panels/inst/`, `src/panels/fx/` | Karten der Instrumente und Effekte |
| `src/ui/`, `src/ui/views/`, `src/ui/widgets/` | Bildschirme, ihre Einbindung und Navigation, Bedienteile |
| `src/app/` | Tasten, MIDI, Export, Audio-Bearbeitung; `src/app/tests/` bedient die ganze App |
| `src/flm/`, `src/flp/`, `src/smf/`, `src/project_files/`, `src/zip/` | Dateiformate |
| `src/content/`, `content/recipes/`, `sounds/` | Sounds, Presets, Demos |
| `src/plugins/`, `src/midi/`, `src/recording/` | Plugins (nur Desktop), MIDI-Geräte, Aufnahme |
| `src/android*.rs`, `android/` | Android |
| `crates/audio/` | Audio-Engine |
| `crates/preview/` | Zeichnet die Testbilder; eigenes Paket, damit nur es optimiert gebaut wird |
| `tests/` | Integrationstests |
| `tools/fork/` | Unsere Hilfsskripte (Tests in Teilen, Umfrage) |
| `prototypes/` | Entwürfe von FLUX und SHARD, noch nicht gebaut |

Plattform-Schalter kommen aus `build.rs` (`desktop`, `mobile`, `plugin_host`, …). Android-Eigenes: `cfg(target_os = "android")`.

## Konventionen

- Ausführliche `///`-Kommentare, die das *Warum* erklären; Neues bekommt Tests.
- Neue Module berühren viele Stellen (Modell, Parameter, Karte, DSP, Dateiformat): ein ähnliches suchen und alle Fundstellen nachbauen.
- **Parameter nur hinten anhängen**, sonst verschieben sich gespeicherte Songs und Automation.
- Dateiformat: **Lesen bleibt kompatibel** (alte und FL-Mobile-Songs öffnen, Unbekanntes bleibt als `Raw`), **Schreiben ist frei**. Formatänderungen mit Test für alte Dateien.
- Sichtbare Neuerungen in `RELEASE_NOTES.md`. Bewusste Kompromisse stehen in `BESONDERHEITEN.md`.
- In Commits und Dateien keine Modellnamen von Claude (außer der vorgegebenen Co-Author-Zeile), keine persönlichen Daten.

## Prüfen

```sh
tools/fork/build-tests.sh                     # cargo fmt + Unit-Tests bauen (1–3 min)
tools/fork/run-tests.sh 100 mod_sources       # einzelne Gruppen, mehrere parallel möglich
tools/fork/all-lib-tests.sh                   # alle Unit-Tests (~5 min, im Hintergrund)
cargo test --workspace --exclude honeydew     # Audio-Engine
CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p honeydew --bins --test '*'
CARGO_TARGET_DIR=target/c91 cargo +1.91.0 clippy --workspace --all-targets -- -D warnings
CARGO_TARGET_DIR=target/c91 cargo check --workspace --target wasm32-unknown-unknown
```

- Vor dem Push für eine APK: fmt, clippy (Version der CI: 1.91.0), wasm, Audio, Integration und alle Unit-Tests. Nie Tests abschalten, um grün zu werden.
- Die CI braucht etwa eine Stunde, die APK etwa 10 Minuten. Befehle im Vordergrund brechen nach knapp 2 Minuten ab: Langes in den Hintergrund.
- **Tempo:** `Cargo.toml` baut im Testprofil Bibliotheken, `crates/audio` und `crates/preview` optimiert (alle Tests 45 → 4 min, 30.12.). Der erste Bau in einer neuen Cloud dauert dafür knapp 10 min: gleich zu Beginn im Hintergrund starten. Aufwendiges Rechnen nur für Tests gehört in `crates/preview`, nicht in die App.
- Platte voll („linking with cc failed“): `target/debug/incremental` und alte Testprogramme in `target/debug/deps` löschen.
- **Bilder statt Handy:** Die Tests in `src/ui/snapshot.rs` und `src/app/tests/pictures.rs`, `blocks.rs`, `mod_bar.rs` schreiben echte Bildschirme nach `target/preview/*.png`; mit Read
  ansehen, bevor etwas als fertig gilt. Tests im Gehäuse-Theme brauchen `theme.options.roomy_menus = true` (abgefragt über `sheet::styled`).
- Klang, Wärme und Bediengefühl kann nur der Besitzer prüfen: das so sagen.

## Android-Testbuild

`.github/workflows/android-debug.yml` baut die Debug-APK ohne Sounds; sie installiert sich als „Honeydew Debug“ über die vorige (fester Wegwerf-Schlüssel
`android/debug.keystore`, nie für Releases). Alte Stände: Actions → „Android debug APK“ → Run workflow, Feld `ref`. Meldet GitHub „Actions has been disabled“, muss der
Besitzer unter `github.com/OoTomEKKoO/honeydew/actions` den grünen Knopf tippen.

## Lizenz

GPL-3.0-or-later bleibt, auch für eigenen Code; Copyright-Hinweise und `THIRD_PARTY_NOTICES.md` bleiben; wer die App weitergibt, muss den Quellcode bereitstellen. Einige
Sounds sind CC BY 3.0, das Icon („Melon“ von afitrose) verlangt Namensnennung. Neue Abhängigkeiten nur GPL-verträglich. Keine Inhalte aus FL Studio Mobile, Bitwig usw.
(Funktionen dürfen Vorbild sein, Grafik und Sounds nicht), keine Werbung mit fremden Namen. Vor einer Veröffentlichung alles noch einmal prüfen.
