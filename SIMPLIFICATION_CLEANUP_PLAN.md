# Simplification & Cleanup Plan („Keep It Simple“ + Pure OOP)

Dieser Plan räumt die strukturellen Grundprobleme rund um **Raumschiff-Koordinaten, Deck-/EVA-Bewegung, Kollision, Mag-Boots und `VesselDeck`-Schnittstellen** schrittweise auf — ohne Funktionsverlust, ohne Big-Bang-Rewrite und mit klarem Fokus auf **weniger Code, weniger Zustandsduplizierung, weniger Fehlerquellen**.

---

## Leitprinzipien

1. **Weniger Code ist das Ziel:** Jeder Schritt muss netto Komplexität und Duplikate *abbauen*, nicht neue Abstraktionsschichten draufstapeln.
2. **Eine Wahrheit pro Konzept (Single Source of Truth):**
   - Rotation = 1 normiertes `Quat` (keine 3 scherbaren Achsen + redundanter `heading`-Vektor).
   - Kollision = 1 kontinuierlicher Capsule-vs-AABB-Kern (`HullCapsule` + `CapsuleSweep`).
   - Mag-Boots = 1 Zustandsmodell statt innen vs. außen getrennt.
3. **Pure OOP ohne generische Decorator-Türme (`AGENTS.md`):**
   - Max. `4` private Felder pro Typ, max. `300` Zeilen pro `.rs`-Datei, Tell-Don't-Ask (keine Getter/Setter).
   - Decorator-Pattern gezielt nutzen, aber generische Schachtelung strikt `<= 3` Ebenen hinter benannten Domain-Envelopes halten; grobe Subsystem-Grenzen über `dyn Trait`, Hot-Loops monomorph.
4. **Keine Altlasten mitführen (Clean Cut):**
   - Keine Kompatibilitäts-Wrapper, keine doppelten Legacy-Methoden (`evaluate` neben `evaluate_with_clearance`, `resolve_deck_pose` neben `resolve_deck_dynamics`), keine alten 36-Byte-Wire-Formate für 3 lose Achsen.
   - Wenn eine saubere Repräsentation besser ist (`Quat` statt 9 Floats), wird sie **überall** umgestellt — ohne Rücksicht auf alte Spielstände (`worlds/` kann bei Formatwechsel frisch erstellt werden).
5. **Kleine, einzeln auslieferbare Phasen:** Jede Phase ist eigenständig grün (`cargo check --workspace` + Tests) und baut netto Komplexität ab.

---

## Ausgangslage (Fakten aus dem Codebase-Audit)

| Bereich | Konkretes Problem | Betroffene Dateien |
|---|---|---|
| **1. Orientierung & Basis-Drift** | `VehicleAxes` speichert 9 Floats (`tangent`, `bitangent`, `normal`) + redundantes `heading` in `CraftPose`. Jeder Rechenschritt oder Save-Load kann Nicht-Orthogonalität einschleppen (`world_2`-Drift-Bug). | `crates/world/src/relief/vehicle_assembly/axes.rs`, `crates/world/src/relief/craft_entity/pose.rs` |
| **2. `local ↔ world`-Ping-Pong** | `HullDeckFloor` und `HullCabinWalls` rechnen schiffslokale Koordinaten in Weltkoordinaten um, nur damit `world` sie intern wieder lokal macht und als Weltkoordinaten zurückgibt. | `crates/client/src/avatar/deck/kinematics.rs`, `crates/client/src/avatar/deck/cabin_walls.rs`, `crates/client/src/avatar/deck/mod.rs` |
| **3. Doppelte Mag-Boot- & EVA-Welt** | Innen: `ShipDeckFrame` + `MagBootGrip` (`Disengaged`/`Capturing`/`Latched`). Außen: `ZeroGFlight` + `MagBootLatch` (`Disengaged`/`Armed`/`Latched`). Sound, Status, Anzug und Mitnahme existieren doppelt. | `crates/client/src/avatar/deck/`, `crates/client/src/zero_g_flight.rs`, `crates/client/src/eva_hull/survey.rs`, `crates/world/src/grid_body/forces.rs` |
| **4. Überladener `VesselDeck`-Trait + totes Forwarding** | `VesselDeck` hat 20 Methoden; z. B. `craft_local_solid` hat 0 Produktions-Aufrufer (nur 1 Test), wird aber durch 6 Wrapper-Klassen durchgeschleift. `resolve_deck_pose` ist ein reduziertes Duplikat von `resolve_deck_dynamics`. | `crates/world/src/contracts.rs`, `crates/sanctuary/src/{hosted_planet,remote_planet/facets,sim_kernel/facets}.rs`, `crates/world/src/celestial/orbital_fleet/traits.rs` |
| **5. Architektur-Guard-Altschuld** | `architecture_tests::test_workspace_architecture_guard_enforces_line_and_field_limits` schlägt fehl wegen gesplittetem `impl CraftBlueprint` in `blueprint/digest.rs`. | `crates/world/src/relief/craft_entity/blueprint/{mod,digest}.rs` |

---

## Phasenplan (priorisiert nach Nutzen / Risiko)

### Phase 1 — Quick Wins: Architektur-Guard & totes `VesselDeck`-Forwarding entfernen ✅
**Risiko:** Sehr niedrig | **Aufwand:** Klein | **Effekt:** Sofort weniger Boilerplate & grüner Architektur-Guard

- [x] **Split-`impl` in `blueprint/digest.rs` bereinigen (`visit_sole_parts` direkt in `blueprint/mod.rs`):**
  - Ziel: `cargo test -p client -- architecture_tests` ist wieder **100 % grün**.
- [x] **`craft_local_solid` aus `VesselDeck` entfernen:**
  - Entfernt 6 Weiterleitungen in `contracts.rs`, `fleet.rs`, `orbital_fleet/traits.rs`, `hosted_planet.rs`, `remote_planet/facets.rs`, `sim_kernel/facets.rs`.
- [x] **`resolve_deck_pose` komplett entfernen (kein Alias, kein Default-Wrapper):**
  - Alle Aufrufer nutzen direkt `resolve_deck_dynamics` — nur noch ein einziger Weg pro Trait.
- [x] **`MagBootGrip::evaluate` entfernen:**
  - Doppelte Alt-Methode neben `evaluate_with_clearance` gestrichen (wird in Phase 4 vollständig durch ein verhaltensbasiertes Mag-Boot-Objekt ersetzt).

**Abnahme Phase 1:** `architecture_tests` grün, `cargo check --workspace` ohne Warnings, netto weniger Zeilen.

---

### Phase 2 — `VehicleAxes` abschaffen: `CraftPose` direkt auf `Quat` umstellen (inkl. Wire-/Save-Format) ✅
**Risiko:** Niedrig | **Aufwand:** Klein–Mittel | **Effekt:** Scherung & Basis-Drift mathematisch unmöglich, ganze Klasse + 20 Bytes pro Pose gespart

- [x] **`VehicleAxes` (`crates/world/src/relief/vehicle_assembly/axes.rs`) komplett gelöscht:**
  - `CraftPose` hält direkt `orientation: Quat` (`4` Felder); `rotated` und `interpolated` nutzen direkt `Quat`-Multiplikation bzw. `slerp`; Gram-Schmidt-Workaround komplett entfallen.
- [x] **Wire- & Save-Format direkt auf `Quat` (`CraftPose::WIRE_BYTES = 48` Bytes statt `68` Bytes) umgestellt:**
  - `CraftPose`, `DrivenCraft`, `GridBodyState` und `chronicle/codec.rs` nutzen die benannten Konstanten ohne Magic Numbers.
- [x] **`CraftPose::heading` geprüft:** Bleibt gezielt als unabhängige Fahrtrichtung für Bodenfahrzeuge/Lenkung, während alle 3D-Raumschiff-Transformationen rein über `orientation: Quat` laufen.

**Abnahme Phase 2:** `VehicleAxes`-Datei gelöscht; `pose.local_point_of(pose.world_point_at(p))` ist für jede Rotation & nach 100.000 Drehungen `< 1e-6`; 0 Gram-Schmidt-Workarounds mehr im Code; alle `world`- & `client`-Tests grün.

---

### Phase 3 — Schmale lokale `VesselPhysics`-Schnittstelle statt `&dyn PlanetaryWorld` & `local ↔ world`-Ping-Pong ✅
**Risiko:** Niedrig | **Aufwand:** Mittel | **Effekt:** Tell-Don't-Ask-Deck-Decorators ohne Koordinaten-Roundtrips

- [x] **`VesselDeck` in 2 kleine, kohäsive Sub-Traits aufgeteilt:**
  - `VesselPhysics` (Deck-Frame, lokale Deck- & Kapsel-Auflösung `deck_floor_y` / `resolve_craft_capsule_local`, Hüllengeschwindigkeit, Docking).
  - `VesselDeck` (Passagiersitz, `present_vessels`, Blueprint/Mount-Planung).
- [x] **Deck-Decorators gegen das schmale `&dyn VesselPhysics` statt gegen `&dyn PlanetaryWorld` codiert:**
  - `HullDeckFloor` und `HullCabinWalls` hängen nur noch an `&dyn VesselPhysics` (ohne `CraftPose` und ohne Welt-Terrain-/Portal-/Klima-Methoden).
  - Schiffslokale Operationen direkt auf dem Zielschiff ohne `local → world → local`-Umwege (`deck_floor_y` & `resolve_craft_capsule_local`), und das veraltete Weltkoordinaten-Forwarding `constrain_on_craft` / `constrain_craft_by_id` wurde komplett entfernt.

**Abnahme Phase 3:** `HullCabinWalls` und `HullDeckFloor` hängen nur an `&dyn VesselPhysics` (nicht `PlanetaryWorld`) und enthalten `0` `world_point_at`/`local_point_of`-Aufrufe im Hot-Loop; alle Deck- & Confinement-Tests grün.

---

### Phase 4 — Einheitliches, verhaltensbasiertes Mag-Boot-Modell (innen + außen, ohne externes `match`) ✅
**Risiko:** Mittel | **Aufwand:** Mittel | **Effekt:** Kein Auseinanderdriften mehr zwischen Cockpit- und EVA-Mag-Boots, kein verteiltes `switch/case`

- [x] **Ein einziges verhaltensbasiertes `MagBootLock` statt `MagBootGrip` + `MagBootLatch`:**
  - `world::MagBootGrip` und `ZeroGFlight::MagBootLatch` komplett gelöscht; `MagBootLock` (`crates/client/src/eva_hull/mag_boots.rs`, `1` privates Feld, `Copy`, monomorph, `0` öffentliche Enum-Varianten) kapselt das gesamte Verhalten ohne externes `match`.
  - Übergänge (`toggle`, `disarm`, `engage_cabin`, `engage_exterior`, `release_contact`) lösen an **einem einzigen Ort** den Sound (`MagBootClack::engage`/`release`) und den HUD-Status (`SuitBootsState`) aus — `AvatarBody::mag_boots_latched()`, `CockpitBerth::deck_mag_latched()`, `DeckFooting::mag_latched` und `SuitBootsState::from_rig`/`from_flags` komplett entfernt.
  - Bewegung wird direkt über `step_cabin` / `step_exterior` angewendet, sodass `MagBootDeck` und `ZeroGFlight` nur delegieren.
- [x] **Außen-Mag-Boot-Anzug angeglichen:**
  - Außen in `ZeroGFlight` nutzt dasselbe weiche `1 g`-Magnet-Heranziehen (`9.81 m/s²`, bis `1.45 m` Reichweite) und begrenztes Standoff-Einpendeln statt hartem Teleport-Sprung.
- [x] **Sauberer Übergang an der Luftschleusen-Schwelle:**
  - `ShipDeckFrame` und `ZeroGFlight` teilen dieselbe `MagBootLock`-Instanz über `GravitationalFlight::{mag_boot_lock, sync_mag_boots}` ohne Zustands- oder Audio-Sprung beim Durchfliegen offener Türen.

**Abnahme Phase 4:** Nur noch 1 Mag-Boot-Typ im gesamten Workspace, 0 externe `match`-Blöcke auf Boot-Zustände; alle `world_2`-Szenarien (außen an Hülle, durch offene Schleuse, schwebend im Cockpit, Einrasten auf Boden) grün.

---

### Phase 5 — `AvatarSight` von EVA-Kollision entkoppeln (`ClearHorizon` statt `EvaAttitudeGuard`) ✅
**Risiko:** Niedrig | **Aufwand:** Klein | **Effekt:** Klarere Zuständigkeiten und deklarative Benennung

- [x] **`reorient_airlock_clear`, `align_motion_horizon` & `step_eva_collar_attitude` aus `AvatarSight` ausgelagert:**
  - Die kollisionsgeprüfte EVA-Horizont-Ausrichtung lebt nun im deklarativen Fachobjekt **`ClearHorizon`** (`crates/client/src/eva_hull/horizon.rs`, `2` private Felder, `&dyn VesselPhysics`, `90` Zeilen).
  - `EvaHullGuard` hängt ebenfalls nur noch am schmalen `&dyn VesselPhysics`.
  - `AvatarSight` (`crates/client/src/avatar/sight.rs`) hat **0 Abhängigkeiten** auf `crate::eva_hull` und ist von `280` auf **`210` Zeilen** gesunken.

**Abnahme Phase 5:** `AvatarSight` hat 0 Abhängigkeiten auf `crate::eva_hull` und sinkt auf `< 220` Zeilen; alle `eva_boarding_tests` grün.

---

## Explizite Nicht-Ziele (Was wir bewusst NICHT tun!)

Nach dem Prinzip **„Keep It Simple“** werden folgende Dinge ausdrücklich **nicht** angefasst:

1. **Kein Zusammenlegen von `ZeroGFlight` und `ShipDeckFrame` in einen Monolithen:**
   - Schiffslokale Physik (Thrust-G, Zentrifugal-Ring, Coriolis, 6-DOF-Mitnahme ohne Jitter) und freie 0-g-EVA-Navigation (Jetpack, Handholds, Planetengravitation) lösen fundamental unterschiedliche Probleme. Solange sie **denselben Kollisionskern (`HullCapsule` + `CapsuleSweep`)** und **dasselbe `MagBootLock`-Verhalten** teilen, ist die Trennung ein Vorteil, kein Nachteil.
2. **Keine tiefen generischen Decorator-Türme:**
   - Keine Typen wie `A<B<C<D<E>>>>` über Modulgrenzen. Wo Decorators gestapelt werden (`DeckMotion`), bleiben sie hinter einem benannten Domain-Envelope (`InertialBootDeck`) bei max. `3` Ebenen.
3. **Keine neuen Frameworks, Traits auf Vorrat oder abstrakten Basisklassen:**
   - Jede neue Struktur muss eine konkret existierende Duplizierung oder Fehlerklasse beseitigen.
4. **Keine Legacy-Shims oder Kompatibilitäts-Adapter:**
   - Alte Formate, doppelte Methoden und Übergangs-Wrapper werden sofort gelöscht statt „für später“ aufgehoben.

---

## Empfohlene Reihenfolge & Checkliste pro PR/Commit

1. **Phase 1** → Architektur-Guard grün (`HullFingerprint`/`HullBounds`) + totes Forwarding löschen
2. **Phase 2** → `VehicleAxes` abschaffen, `CraftPose` direkt auf `Quat` (16-Byte-Wire)
3. **Phase 3** → Schmale lokale `VesselPhysics` statt `&dyn PlanetaryWorld` + `world ↔ local`-Ping-Pong
4. **Phase 5** → `AvatarSight` von `eva_hull` entkoppeln (`ClearHorizon`)
5. **Phase 4** → `MagBootGrip` + `MagBootLatch` in verhaltensbasiertes `MagBootLock` überführen

Nach **jeder** Phase verpflichtend:
- `cargo check --workspace` (`0` Errors, `0` Warnings)
- Alle neuen/geänderten `.rs`-Dateien `<= 300` Zeilen, Structs `<= 4` Felder
- `cargo test -p client -- architecture_tests` + betroffene `world`- und `client`-Tests grün
- Diff-Check: netto weniger Komplexität als vorher.
