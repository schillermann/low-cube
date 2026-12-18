# High-G Burn & Physiologische G-Belastung (The Expanse)

## Motivation

Das Design der Rakete in World 2 (`MCRN DART`) ist an die Raumschiffe aus *The Expanse* (Epstein-Drive, Crash-Couch, Hoch-G-Manöver) angelehnt. Im Gegensatz zu einem rein sicheren Schublimit soll der Pilot den Schub bewusst über die gesunde Belastungsgrenze hinaus erhöhen können:

- **Hohe G-Beschleunigungen** (z. B. 10–15+ G im Kampf- oder Notfall-Burn) sollen erreichbar sein.
- **Anhaltende Überlastung** über der Toleranzgrenze soll schrittweise zu Tunnelblick, körperlicher Erschöpfung / Gesundheitsschaden (G-LOC / Gefäßbelastung) und schließlich zum **Tod des Charakters** führen, wenn der Schub nicht rechtzeitig reduziert wird.

---

## Ist-Zustand im Code

### 1. Schub, Masse & Beschleunigungslimits
- **Triebwerk der MCRN Dart:** `crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs` verbaut 1× `BlockMedium::FusionTorch`.
- **Schubkonstante:** `FUSION_TORCH_THRUST = 360.0` in `crates/world/src/relief/vehicle_assembly/impulse/mod.rs`. Bei der Trockenmasse der MCRN Dart ergibt das leer nur ca. **1,2 G** (vgl. Test in `crates/world/src/relief/craft_entity/blueprint/readiness.rs`).
- **Schubregler:** `ThrottleLever` in `crates/client/src/drive/rocket/throttle.rs` klemmt den Schub strikt auf `[0.0..=1.0]`.
- **Hartes Beschleunigungscap:** `RigidImpulse::capped_velocity_delta` in `crates/world/src/relief/vehicle_assembly/impulse/mod.rs` begrenzt die lineare Beschleunigung fest auf:
  - `MAX_THRUST_ACCEL = 32.0 m/s²` (~3,3 G, chemische Düsen)
  - `MAX_FUSION_ACCEL = 78.5 m/s²` (~8,0 G, Standardhülle + `FusionTorch`)
  - `MAX_KEEL_FUSION_ACCEL = 108.0 m/s²` (~11,0 G, `TitaniumHull` / `CarbonSilicate` + `FusionTorch`)

### 2. Crash-Couch-Schwelle
- In `crates/client/src/drive/rocket/mod.rs` (`RocketDrive::optic_telemetry`) und `crates/client/src/drive/pilot.rs` (`high_g_onset`) liegt die Belastungsschwelle (`onset_g`) bei:
  - **4,0 G** ohne Crash-Couch
  - **8,5 G** mit eingebauter `CrashCouch`

### 3. Visuelle G-Belastung ohne Gesundheitsschaden
- `HighGStrain` in `crates/client/src/posture/high_g.rs` ist derzeit bewusst **nicht tödlich**:
  - `sustain_with_onset` erhöht `constriction` nur bis maximal `0.68` (Tunnelblick + FOV-Verengung).
  - Es gibt keinen kumulativen G-Schaden, keinen Bewusstseinsverlust (G-LOC) und keinen Übergang zu `AvatarPosture::perish()` / `VitalStrain::perish()` (`crates/client/src/posture/mod.rs`, `crates/client/src/posture/vital.rs`).

---

## Geplante Arbeitspakete

### Paket 1: Epstein-Schub & High-G-Bereich
- [ ] `FUSION_TORCH_THRUST` bzw. das Schub-zu-Gewicht-Verhältnis der `MCRN DART` prüfen und so skalieren, dass die Rakete (auch leer/teilbeladen) deutlich über `8.5 G` hinaus beschleunigen kann.
- [ ] Beschleunigungscaps (`MAX_FUSION_ACCEL`, `MAX_KEEL_FUSION_ACCEL`) in `crates/world/src/relief/vehicle_assembly/impulse/mod.rs` und `crates/world/src/relief/craft_entity/blueprint/readiness.rs` konsistent anheben (z. B. 15–20 G für Aerospace-Hüllen).
- [ ] Optional: Overdrive-/High-G-Zone im `ThrottleLever` (z. B. normaler Flugbereich bis 100 % / sichere G-Grenze, darüber bewusster „High-G Burn“ bzw. Entsperrung), damit man im normalen Start-/Reiseflug nicht versehentlich sofort überlastet.

### Paket 2: Kumulative G-Belastung, Schaden & Tod
- [ ] `HighGStrain` (oder ein neues Value-Objekt / State-Decorator im `posture`-Modul) um kumulative physiologische Belastung (`g_dose` / `vascular_strain`) erweitern:
  - Unterhalb von `onset_g`: Erholung über Zeit (Recovery-Rate).
  - Oberhalb von `onset_g`: Belastung steigt nichtlinear mit `(proper_g - onset_g)` (z. B. leicht über Grenze = lange überlebbar; stark über Grenze wie 15–20 G = schneller Kollaps).
- [ ] Mehrstufige Effekte definieren:
  1. **Warnstufe:** Tunnelblick, FOV-Verengung, HUD-G-Bogen im roten Bereich.
  2. **Kritische Stufe (G-Schaden / Pre-Blackout):** Pulsierender Herzschlag, stärkeres Abdunkeln/Rotstich, ggf. eingeschränkte Steuerreaktion.
  3. **Letale Stufe:** Auslösen von `AvatarPosture::perish()` → `VitalStrain::Perishing` → vollständiger Blackout und Tod/Respawn.
- [ ] Integration im Sitz-/Flug-Update (`crates/client/src/avatar/berth/seating.rs` und `crates/client/src/avatar/body/mod.rs`), sodass `perish()` sauber durchläuft und der Spieler/das Schiff danach in einem konsistenten Zustand landen.

### Paket 3: HUD- & Audio-Feedback
- [ ] G-Load-Bogen in `crates/client/src/menu/orrery_hud/propulsion_arcs.rs` an die neuen Maximal-G-Werte und Gefahrenzonen anpassen.
- [ ] Akustisches Warnfeedback (Herzschlag / Belastungs-Cue) an kritische G-Belastung koppeln.

### Paket 4: Tests
- [ ] Atomare Unit-Tests für `HighGStrain` / `AvatarPosture`:
  - Unterhalb `onset_g` kein Schaden, vollständige Erholung.
  - Kurzzeitiger High-G-Spike führt zu Tunnelblick, aber nicht sofort zum Tod.
  - Anhaltender High-G-Burn über `onset_g` löst `perished()` aus.
  - `CrashCouch` (8,5 G) schützt signifikant länger als einfacher Sitz (4,0 G).
- [ ] Unit-Tests für `McrnDartBlueprint` / `LaunchReadiness`:
  - Maximale Beschleunigung der `MCRN DART` überschreitet die Crash-Couch-Schwelle (`> 8.5 G`).
  - Bestehende Überladungs-Tests (`world2_heavy`) bei Bedarf an das neue Gleichgewicht anpassen.

---

## Offene Designfragen

1. **Ziel-Beschleunigung der MCRN Dart:** Wie viel Maximal-G soll die leere MCRN Dart erreichen (z. B. 12 G, 15 G oder 20 G)?
2. **Schubsteuerung:** Soll der volle High-G-Schub direkt über den normalen Schubregler (0–100 %) anliegen, oder soll es oberhalb der sicheren Grenze einen bewussten „High-G Overdrive“ (z. B. gehaltene Taste / Entsperrung) geben?
3. **„The Juice“ (Expanse-Injektion):** Soll die `CrashCouch` einfach einen fixen hohen Schutz (`8.5 G`) bieten oder später noch aktivierbares „Juice“ als eigenen Buff bekommen?
4. **Verhalten des Schiffs beim Tod des Piloten:** Soll beim Tod (`perish()`) der Schub automatisch auf `0` gehen (Dead-Man-Switch) oder weiterbrennen?

---

## Architektur-Hinweise (AGENTS.md)

- **Pure OOP / Elegant Objects:** Maximal **4 Felder** pro Struct, keine Getter/Setter („Tell, Don't Ask“), unveränderliche Zustandsübergänge, keine `is_`-Präfixe, keine `-er`/`-or`-Namen.
- **Dateigröße:** Keine Quelldatei darf **300 Zeilen** überschreiten.
