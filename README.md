# Rust Bootcamp - Part 1 und Part 2

Dieses Repository enthält zwei Rust-Projekte:

- `rust-bootcamp-part1/`: Übungen zu Rust-Grundlagen, Ownership, Traits, Fehlern,
  Iteratoren und Zufallszahlen.
- `part2/`: Ein kleines Tetris-Spiel als Rust-/WASM-Anwendung mit Canvas und
  mobilen Bedienelementen.

## Voraussetzungen

- Rust und Cargo
- Rust-WASM-Ziel:

```powershell
rustup target add wasm32-unknown-unknown
```

- Für die lokale Entwicklung und den hostbaren Build:

```powershell
cargo install trunk
```

## Part 1

In Part 1 sind unter anderem implementiert:

- Grundfunktionen und Ownership-Beispiele
- `Point` mit Distanzberechnung und `Display`
- `Shape` mit Kreis, Rechteck und Dreieck
- Flächenberechnung für Dreiecke mit der Shoelace-Formel
- Generische Funktionen wie `furthest_from_origin` und `min_by_key`
- Zufallswürfe mit `rand`

Tests ausführen:

```powershell
cd rust-bootcamp-part1
cargo test
```

Strictes Clippy-Prüfen:

```powershell
cargo clippy -- -D warnings
```

## Part 2

Part 2 enthält einen vollständigen Tetris-Core sowie einen WASM-Webclient.

Zusätzliche Funktionen:

- Tetromino-Rotation mit einfachen Wall-Kicks
- Ghost Piece für die vorhergesehene Ablageposition
- Soundeffekt beim Ablegen
- Bildschirmtasten für Mobilgeräte
- Wischsteuerung auf dem Canvas
- Keyboard-Steuerung
- Hostbares Release-Paket

### App im Entwicklungsmodus starten

```powershell
cd part2
trunk serve web_client/index.html --open
```

Die Anwendung ist danach normalerweise unter `http://127.0.0.1:8080` erreichbar.

### Hostbares Paket erstellen

```powershell
cd part2
trunk build --release=true web_client/index.html --dist dist
```

Die Dateien in `part2/dist/` können auf einen beliebigen Webserver kopiert werden.

Für eine lokale Vorschau des erzeugten Pakets:

```powershell
cd part2/dist
python -m http.server 8080
```

Danach `http://localhost:8080` im Browser öffnen.

### Tests und Prüfungen

Core-Tests ausführen:

```powershell
cd part2
cargo test -p game_core
```

WASM-Client prüfen:

```powershell
cd part2
cargo check -p web_client --target wasm32-unknown-unknown
```

Strenges Clippy-Prüfen für den gesamten Workspace:

```powershell
cd part2
cargo clippy --workspace --all-targets -- -D warnings
```

## Steuerung

- Pfeil links/rechts: bewegen
- Pfeil hoch: rotieren
- Pfeil runter: schneller fallen lassen
- Leertaste: hart fallen lassen
- `P`: Pause
- `R`: nach Game Over neu laden

Auf Mobilgeräten stehen zusätzlich Bildschirmtasten zur Verfügung. Die Canvas-
Fläche unterstützt Wischgesten: links/rechts für Bewegung, hoch zum Drehen und
runter für den Soft Drop.

---

Diese README wurde von Copilot erstellt.