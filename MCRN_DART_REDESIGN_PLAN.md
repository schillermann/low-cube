# MCRN Dart — Redesign- & Umsetzungsplan (Luke, Maßstab & Crash-Couch)

> **Kontext:** Weiterarbeit an Variante **B — MCRN MARTIAN TACTICAL ASCENT DART** aus [`expanse_one_man_rocket_variants.jpg`](expanse_one_man_rocket_variants.jpg) (aktuell als Blueprint `MCRN DART` in `world_2` platziert).

---

## 1. Technische Machbarkeit in dieser Game Engine

| Feature | Möglich? | Kurzbegründung aus der Codebasis |
| :--- | :---: | :--- |
| **Taste-`B`-Bugfix (offene Luke schließen)** | **Ja** | `RawAtomShape::intercepts()` verlangt aktuell `dh > 0.0`, während eine offene `CockpitHatch` `elevation_at() == 0.0` liefert. Lösung: Kollisionsfreiheit (`constrain_support`) von Raycast-Treffer (`intercepts` auf Rahmen/Türsturz) entkoppeln. |
| **Seitlich nach innen gleitende Druckluke (Plug + Pocket Sliding Hatch)** | **Ja** | `CockpitHatchMesh` nutzt bereits das Decorator-Pattern (`HatchAssembly` in `crates/world/src/block/boarding_parts.rs`). Statt `SwungHatchLeaf` (Haustür) kann ein `PocketSlidingHatchLeaf` (erst nach innen entriegeln, dann seitlich in die Wandtasche fahren) eingebaut werden. |
| **Echter Maßstab mit Aufstehhöhe & Bewegungsfreiheit** | **Ja** | `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) ist aktuell nur 9 Layer (`4,50 m`) hoch mit `1,00 m` Cockpit-Innenhöhe. Das Blueprint lässt sich auf `~10–14 m` Höhe mit `>= 2,00 m` lichter Stehhöhe und begehbarem Cockpit skalieren. |
| **Kardanische *Expanse* Crash-Couch (horizontal/liegend unter Schub)** | **Ja** | `BodyPose` (`crates/client/src/attire/pose/mod.rs`) berechnet Hüfte, Torso-Pitch, Kopf, Arme & Beine komplett prozedural über `CockpitPosture`. `emit_driven_part` liefert dem Sitz-Mesh bereits Live-Flugdaten für eine kippbare Schale. |

| **Platzierbare Buttons / Schalter mit mechanischer Verknüpfung** | **Ja** | Eigener platzierbarer Block (`ControlButton` / Wandtaster), der mit `CockpitHatch`, `BoardingLadder` o. Ä. verknüpft wird — entkoppelt Bedienung vom direkten Anvisieren der offenen Luke. |

---

## 2. Arbeitspaket A: Platzierbare Buttons & Bedienung (löst das Taste-`B`-Problem)

### Problem im Ist-Zustand
1. Client-Eingabe `B` (`ControlAction::BoardingLadder`) in [`crates/client/src/earthworks/mod.rs`](crates/client/src/earthworks/mod.rs#L183-L186) prüft `world.aimed_surface_medium(eye, view_dir).is_some_and(BlockMedium::boarding_access)`.
2. Geöffnete `CockpitHatch` gibt in [`crates/world/src/block/timber_grain/medium_shape.rs`](crates/world/src/block/timber_grain/medium_shape.rs#L65-L68) `elevation_at() == 0.0` zurück (damit man hindurchlaufen kann).
3. [`RawAtomShape::intercepts()`](crates/world/src/brick_arena/atom_shape.rs#L128-L133) prüft `dh > 0.0` → offene Luke wird vom Sichtstrahl ignoriert.

### Neue Lösungsidee: Platzierbare Buttons / Wandtaster
- **Platzierbare Buttons**, die man frei an Wänden, im Cockpit, neben der Außenluke oder unten am Rumpf platzieren und mit einer **Luke (`CockpitHatch`)** oder **Leiter (`BoardingLadder`)** (und später weiteren mechanischen Teilen) verbinden kann.
- **Vorteil:** Man muss beim Öffnen/Schließen **nicht mehr direkt auf die Luke oder Leiter schauen** — die fragile „schaue ich gerade auf die offene Luke?“-Logik entfällt komplett, und man kann z. B. einen Außen-Taster und einen Innen-Taster an derselben Luke anbringen.
- **Offene Designfrage (später ausarbeiten):** Wie werden Buttons **visuell** mit einem mechanischen Bauteil verbunden?
  - Mögliche Ansätze zum späteren Bewerten:
    - Sichtbare/einblendbare **Verbindungslinien / Hologramm-Kabel** im Bau-/Verdrahtungsmodus,
    - Physisch verlegte **Kabelkanäle / Leitungen** entlang der Rumpfblöcke,
    - **Pairing-Werkzeug / Kanal-Farbcode** mit kurzem Aufleuchten des verbundenen Ziels beim Anvisieren des Buttons.
- *(Optional als schneller Zwischenfix, bis Buttons existieren: offenen Lukenrahmen in `intercepts()` anvisierbar machen.)*

---

## 3. Arbeitspaket B: Seitlich nach innen gleitende Druckluke (Expanse-Stil)

### Design (*Plug-Type + Pocket-Sliding Hatch*)
- **Geschlossen (verriegelt):** Massives Druckschott bündig im gepanzerten Rahmen mit umlaufender Dichtung, MCRN-Warnstreifen, Verriegelungsbolzen und Status-LED (Smaragdgrün = druckdicht).
- **Geöffnet (eingefahren):** Das Türblatt rückt zunächst **nach innen** in die Kabinenwandebene ein (`~0,08–0,10 m`) und gleitet dann **seitlich** in eine gepanzerte Wandtasche (*Pocket*) neben der Öffnung — kein Schwenken nach außen wie bei einer Haustür.
- **Lichte Durchgangshöhe:** Von `1,50 m` auf **`2,00 m`** (4 Layer à `0,50 m`) erhöhen, Breite `~0,90–1,00 m`, damit der `1,80 m` große Spieler aufrecht ein- und aussteigen kann.

### Betroffene Dateien
- [`crates/world/src/block/boarding_parts.rs`](crates/world/src/block/boarding_parts.rs): `SwungHatchLeaf` durch `PocketSlidingHatchLeaf` ersetzen; `HATCH_SPAN_HEIGHT` an aufrechte Stehhöhe anpassen.
- Optional in Phase 2: Stufenlose Gleit-Animation (erst nach innen entriegeln, dann seitlich einfahren) statt 2-Stufen-Umschaltung.

---

## 4. Arbeitspaket C: Maßstab, Aufstehhöhe & Bewegungsfreiheit der `MCRN DART`

### Referenzwerte im Spiel
- **Spieler stehend:** `1,80 m` (`UPRIGHT_STATURE_CLEARANCE` in `crates/world/src/brick_arena/atom_shape.rs`, `stature_height()` in `crates/client/src/attire/proportion.rs`).
- **Spieler geduckt:** `0,95 m` (`MIN_CROUCH_HEIGHT` in `crates/client/src/envelope/mod.rs`).
- **Schulterbreite:** `~0,65–0,68 m`.
- **Voxel-Raster:** `0,50 m × 0,50 m × 0,50 m` pro Zelle/Layer.

### Ist-Zustand vs. Ziel-Zustand
| Kennzahl | Aktuell (`mcrn_dart.rs`) | Ziel (Expanse-Maßstab) |
| :--- | :--- | :--- |
| Gesamthöhe | `4,50 m` (9 Layer) | **`11,0–14,0 m`** (22–28 Layer, passend zum `14,5 m`-Referenzbild) |
| Rumpfdurchmesser (Cockpit) | `1,50 m` (3 Zellen inkl. Wand) | **`2,50–3,00 m`** (5–6 Zellen inkl. Wand) |
| Lichte Innenfläche Cockpit | `0,50 × 0,50 m` (1 Zelle) | **mind. `1,50 × 1,50 m` bis `1,50 × 2,00 m`** (3×3 bis 3×4 freie Zellen) |
| Lichte Innenhöhe Cockpit | `1,00 m` (2 Layer — kein Aufstehen möglich) | **mind. `2,00–2,50 m`** (4–5 freie Layer — volles Aufstehen & Umdrehen) |
| Luke Durchgang | `0,88 × 1,50 m` (ragt in Decke) | **`~0,95 × 2,00 m`** (sauber innerhalb der Cockpit-Wand) |
| Einstiegsleiter | `2,0 m` Ausfahrweg | Ausfahrweg an höhere Triebwerks-/Tanksektion anpassen (`~4,0–5,5 m`) |

### Geplante Raumaufteilung im Cockpit-Deck
- **Hinterer Bereich (Luke):** Freie Steh- und Einstiegszone (`>= 1,0 m × 1,5 m`), damit der Spieler nach dem Einsteigen aufrecht stehen, sich umdrehen und die Druckluke von innen schließen kann.
- **Zentrum:** Kardanische Pilot-Crash-Couch mit ausreichend Schwenkraum nach hinten/unten für die liegende Startposition.
- **Vorderer Bereich:** Flugkonsole + gepanzertes Sichtfenster / Sensordisplay mit guter Sicht nach vorn und oben (beim Start in Rückenlage).

### Betroffene Dateien
- [`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`](crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs)
- [`crates/world/src/block/boarding_parts.rs`](crates/world/src/block/boarding_parts.rs) (Leiter-Ausfahrhöhe / Lukenhöhe)

---

## 5. Arbeitspaket D: Kardanische *Expanse* Crash-Couch (Sitz- & Liegevariante)

### Konzept (*Eyeballs-in*-Lage)
- **Am Boden / im Leerlauf / beim Einsteigen:** Sitzlehne nur leicht zurückgelehnt (`~20–25°`), sodass man bequem Platz nehmen und wieder aufstehen kann.
- **Beim Start / unter Schub / bei hohen G-Kräften:** Die kardanisch gelagerte Schale (*Gimbaled Crash Couch*) kippt automatisch auf **`~75–85°` Rückenlage** (horizontal quer zur Schubachse, Gesicht Richtung Raketennase), mit angewinkelten Beinen.
- **Physik-Synergie:** Die bestehende G-Belastung (`HighGStrain` in [`crates/client/src/posture/mod.rs`](crates/client/src/posture/mod.rs#L107-L109)) kann in der liegenden Crash-Couch-Position eine realistisch höhere G-Toleranz (z. B. 8–10 G statt 4–5 G aufrecht) gewähren.

### Technische Umsetzung
1. **Pose (`CockpitPosture` & `BodyPose`):**
   - [`crates/client/src/attire/pose/helm.rs`](crates/client/src/attire/pose/helm.rs) & [`crates/client/src/attire/pose/mod.rs`](crates/client/src/attire/pose/mod.rs): Neuen Parameter `recline: f32` (`0.0` = aufrecht/Einstieg, `1.0` = volle horizontale Start-Rückenlage) für Torso-Pitch, Hüftposition, Bein-/Kniewinkel (`theta_hip`, `theta_knee`), Armhaltung an den Seiten-Joysticks und Kopfausrichtung ergänzen.
2. **Sitz-Geometrie (`CrashCouch` / `CabinSeatMesh`):**
   - [`crates/world/src/block/cabin_seat.rs`](crates/world/src/block/cabin_seat.rs) (oder das `PilotSeat`-Modul): Kardan-Bügel + kippbare Schale über den `emit_driven_part`-Pfad mit dem aktuellen Neigungswinkel rendern.
3. **First-Person-Kamera:**
   - Kamera-Ursprung und Standard-Blickrichtung im Cockpit sauber an die zurückgelehnte Kopfposition koppeln (Blick Richtung Nasen-Visier / HUD beim Vertikalstart).

---

## 6. Empfohlene Reihenfolge beim Weiterarbeiten
1. **Arbeitspaket A** (Platzierbare Buttons + visuelle Verknüpfung mit Luke/Leiter entwerfen & umsetzen — ersetzt die direkte Blick-auf-Luke-Logik).
2. **Arbeitspaket B** (Seitlich nach innen gleitende Druckluke) — ersetzt die Haustür sauber.
3. **Arbeitspaket C** (`MCRN DART` auf echten Maßstab mit `>= 2,0 m` Stehhöhe & Bewegungsfreiheit umbauen).
4. **Arbeitspaket D** (Kardanische *Expanse* Crash-Couch + liegende Avatar-Pose + Kamera).
