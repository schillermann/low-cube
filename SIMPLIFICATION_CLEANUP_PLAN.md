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

### Phase 2 — `VehicleAxes` abschaffen: `CraftPose` direkt auf `Quat` umstellen (inkl. Wire-/Save-Format)
**Risiko:** Niedrig | **Aufwand:** Klein–Mittel | **Effekt:** Scherung & Basis-Drift mathematisch unmöglich, ganze Klasse + 20 Bytes pro Pose gespart

- [ ] **`VehicleAxes` (`crates/world/src/relief/vehicle_assembly/axes.rs`) komplett auflösen statt als 1-Feld-Getter-Wrapper weiterzuleben:**
  - `CraftPose` hält direkt `orientation: Quat` statt `axes: VehicleAxes` (`4` Felder bleiben: `origin`, `orientation`, `heading`, `wheel_motion` — oder nur `3` Felder, falls `heading` redundant entfällt).
  - Kein nach außen geleaktes `tangent()`/`bitangent()`-Achsengefrickel: `CraftPose` bietet direkt Tell-Don't-Ask-Operationen (`world_point_at`, `local_point_of`, `rotated`, `interpolated`, `model_matrix`).
  - `rotated(rot)` wird zum Einzeiler: `(rot * self.orientation).normalize()`.
  - `interpolated(target, alpha)` wird zum Einzeiler: `self.orientation.slerp(target.orientation, alpha)`.
  - Gram-Schmidt-Orthonormalisierung (`orthonormalized`) wird komplett überflüssig und gelöscht!
- [ ] **Wire- & Save-Format direkt auf `Quat` (16 Bytes statt 36 Bytes) umstellen:**
  - `inscribe` / `decode` schreiben/lesen direkt die 4 `f32`-Komponenten `(x, y, z, w)` und normalisieren beim Laden — keine 36-Byte-Altlast mehr.
- [ ] **`CraftPose::heading` prüfen und falls redundant streichen:**
  - Wo Fahrtrichtung = `orientation * Vec3::Z` (oder `Vec3::X`) ist, kein viertes redundantes Richtungsfeld mehr mitschleppen.

**Abnahme Phase 2:** `VehicleAxes`-Datei gelöscht; `pose.local_point_of(pose.world_point_at(p))` ist für jede Rotation & nach 100.000 Drehungen `< 1e-6`; 0 Gram-Schmidt-Workarounds mehr im Code; alle `world`- & `client`-Tests grün.

---

### Phase 3 — Schmale lokale `VesselPhysics`-Schnittstelle statt `&dyn PlanetaryWorld` & `local ↔ world`-Ping-Pong
**Risiko:** Niedrig | **Aufwand:** Mittel | **Effekt:** Tell-Don't-Ask-Deck-Decorators ohne Koordinaten-Roundtrips

- [ ] **`VesselDeck` in 2 kleine, kohäsive Sub-Traits aufteilen (max. ~6–8 Methoden pro Trait):**
  - `VesselPhysics` (Deck-Frame, lokale Deck- & Kapsel-Auflösung, Hüllengeschwindigkeit, Docking).
  - `VesselShowcase` (Passagiersitz, `present_vessels`, Blueprint/Mount-Planung).
- [ ] **Deck-Decorators gegen das schmale `&dyn VesselPhysics` statt gegen den ganzen `&dyn PlanetaryWorld` codieren:**
  - `HullDeckFloor` und `HullCabinWalls` kennen nur noch `&dyn VesselPhysics` (und keine Welt-Terrain-/Portal-/Klima-Methoden mehr).
  - Schiffslokale Operationen direkt auf dem Zielschiff ohne `local → world → local`-Umwege:
    - Boden-Auflösung arbeitet direkt lokal (`settle_deck_floor(craft, local_pos, player_height, mag_latched) -> Option<f32>` statt `world_point_at -> constrain_on_craft -> local_point_of`).
    - Kapsel-Auflösung arbeitet direkt lokal (`resolve_craft_capsule_local(craft, a_local, b_local, radius) -> Vec3`), sodass `HullCabinWalls` pro Tick `0` Welt-Transformationen ausführt und keine Rundungsfehler aus Weltkoordinaten (`-1942, +2141, -543`) einschleppen kann.

**Abnahme Phase 3:** `HullCabinWalls` und `HullDeckFloor` hängen nur an `&dyn VesselPhysics` (nicht `PlanetaryWorld`) und enthalten `0` `world_point_at`/`local_point_of`-Aufrufe im Hot-Loop; alle Deck- & Confinement-Tests grün.

---

### Phase 4 — Einheitliches, verhaltensbasiertes Mag-Boot-Modell (innen + außen, ohne externes `match`)
**Risiko:** Mittel | **Aufwand:** Mittel | **Effekt:** Kein Auseinanderdriften mehr zwischen Cockpit- und EVA-Mag-Boots, kein verteiltes `switch/case`

- [ ] **Ein einziges verhaltensbasiertes `MagBootLock` statt `MagBootGrip` + `MagBootLatch`:**
  - Keine öffentlichen Enum-Varianten, die von `MagBootDeck` und `ZeroGFlight` extern auseinandergematcht werden („Tell, Don't Ask“).
  - Stattdessen kapselt `MagBootLock` (`Copy`, monomorph im Hot-Loop) das Verhalten selbst:
    - Übergänge (`toggle`, `engage_over_surface`, `release_on_kick`) lösen an **einem einzigen Ort** den Sound (`MagBootClack::engage`/`release`) und den HUD-Status (`SuitBootsState`) aus — keine doppelte `flight.mag_boots_latched() || berth.deck_mag_latched()`-Veroderung mehr.
    - Bewegung wird direkt über das Objekt angewendet (`step_cabin(state, stride, dt)` / `step_exterior(pos, vel, surface_vel, stride, dt)`), sodass `MagBootDeck` (weiterhin Decorator über `DeckMotion`) und `ZeroGFlight` nur delegieren statt Varianten zu prüfen.
- [ ] **Außen-Mag-Boot-Anzug angleichen:**
  - Außen in `ZeroGFlight` nutzt dasselbe weiche `1 g`-Magnet-Heranziehen statt hartem Teleport-Sprung (`standoff_target`).
- [ ] **Sauberer Übergang an der Luftschleusen-Schwelle:**
  - Beim Durchfliegen der offenen Tür bleibt `MagBootLock` konsistent erhalten, ohne Geschwindigkeits- oder Status-Sprünge beim Wechsel `ZeroGFlight ↔ ShipDeckFrame`.

**Abnahme Phase 4:** Nur noch 1 Mag-Boot-Typ im gesamten Workspace, 0 externe `match`-Blöcke auf Boot-Zustände; alle `world_2`-Szenarien (außen an Hülle, durch offene Schleuse, schwebend im Cockpit, Einrasten auf Boden) grün.

---

### Phase 5 — `AvatarSight` von EVA-Kollision entkoppeln (`ClearHorizon` statt `EvaAttitudeGuard`)
**Risiko:** Niedrig | **Aufwand:** Klein | **Effekt:** Klarere Zuständigkeiten und deklarative Benennung

- [ ] **`reorient_airlock_clear` & `step_eva_collar_attitude` aus `AvatarSight` auslagern:**
  - `AvatarSight` (`280` Zeilen) kümmert sich aktuell um Kamera-Projektion, Lens-FOV, Fahrzeug-Lenkung **und** EVA-Kollisions-geprüfte Hüllen-Ausrichtung.
  - Die kollisionsgeprüfte Ausrichtung in ein deklaratives, kollaborierendes Fachobjekt **`ClearHorizon`** (kein prozeduraler „Guard“-/„Manager“-Name!, `<= 3` Felder) in `crates/client/src/eva_hull/` ziehen — `AvatarSight` kennt dann `eva_hull` überhaupt nicht mehr.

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
