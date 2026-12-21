# Space & Spacecraft Architecture Roadmap

> Stand: `v0.207.0` (2026-12-21)  
> Kontext: Tiefenanalyse nach dem Deep-Space-Cockpit-, EVA- und Orbital-Flotten-Audit (`crates/world`, `crates/sanctuary`, `crates/client`, `crates/engine`).

---

## Status: Bereits behobene echte Bugs (erledigt in `v0.207.0`)

- [x] **Cockpit-Horizont-Konflikt im gekippten Deep-Space-Schiff** (`EmbodiedAvatar::step_motion` richtet sich an Bord konsequent an `active_deck_up` statt am Sonnenvektor aus).
- [x] **Außenwand/Bulkhead fälschlich als Passagiersitz** (`VehiclePart::passenger_seat_slot` akzeptiert nur echte Sitze/Kojen).
- [x] **Kollisionsfugen (`0,04 m`) & Dach-Teleport** (`VehiclePart::solid_at`, `HullCabinWalls` mit Diagonal-/Torso-Probes & Sub-Stepping, `HullDeckFloor` Step-Up-Cap `<= 0,65 m`).
- [x] **Im Vakuum wie auf dem Planeten laufen** (`ZeroGFlight` delegiert nur bei landbarer Kruste an `SurfaceFlight`, `PedestrianStride` überspringt Schacht-/Krusten-Confinement im Vakuum, `HelmedCraft::orbital_at` erkennt Vakuum fail-fast).
- [x] **High-G-Schwerfälligkeit & Sprungphysik** (`HighGBurden` skaliert Deck-Gehen über `1 G` progressiv bis Stillstand bei `>= 4,5 G`, blockiert Sprünge ab `>= 2,0 G`, drückt Avatar ab `>= 2,5 G` in die Hocke).
- [x] **Echtes `0 g`-Schweben ohne Triebwerksschub** (`MagBootGrip::Disengaged` als Default, `Space` hoch / `Shift` runter in `BallisticFloat`).
- [x] **Interaktionen auf orbitalen Schiffen** (`OrbitalFleetWorld` delegiert `aimed_surface_face`, `aimed_surface_medium`, `aimed_surface_coat`, `coat_surface`, `apply_signal_at`, `plan_molded_block`, `capture_vehicle_blueprint` an `self.fleet`).
- [x] **`0,88 m`-Bau-/Abbau-Versatz bei Landebeinen** (`HullSurvey` / `HullMason` berücksichtigen `wheel_ground_lift()`).
- [x] **Ungesteuerte Schiffe fielen durch Planeten** (`OrbitalTouchdown` bremst freie `GridBody`s an Krusten und in Gas-/Atmosphärenhüllen ab).
- [x] **6-DOF-Geschwindigkeit & Frame-Wechsel-Persistenz** (`OrbitalFleetWorld::reconcile_cosmic_frame` übergibt `vel_shift`; `ChronicledPlanet` + `FleetReplayWorld` + `SettledFactStream` persistieren bewegte Schiffe als `WorldFact::GridBodyState`).
- [x] **EVA-Außenhüllen-Kollision** (`OrbitalFleetWorld::opaque_at` prüft `HullVolume::local_solid`, `EvaHullGuard` stoppt Vakuum-EVA an geschlossenen Bordwänden und lässt offene Luken durch).
- [x] **Langzeit-Scherungsdrift in `VehicleAxes::rotated`** (Gram-Schmidt-Reorthogonalisierung pro Rotation).

---

## Noch offene Punkte (Checkliste)

### A. Bezugssysteme & Simulation-Kern (`world`)
- [ ] **Einheitlicher Parent-Child-Bezugssystem-Baum**: `Sonnensystem -> Himmelskörper -> GridBody (Station/Schiff) -> Angedocktes Schiff -> Crew -> Kamera` als eine durchgängige Hierarchie statt 4 getrennter Insellösungen (`TranslatedWorld`, `OrbitalFleetWorld`, `BodyMooring::DockedPort`, `DeckFooting`).
- [ ] **Gespaltenes Raumschiff-Eigentum beseitigen (`HelmedCraft`-`swap_remove` abschaffen)**: Beim Einsteigen ans Steuer bleibt der `GridBody` dauerhaft in der Welt; der Pilot sendet nur `PilotOrder` per `CraftIdentity`.
- [ ] **Eine einzige 6-DOF-Physik-Engine statt zwei**: `RocketDrive::advance` (Client) und `BodyMotion::step_six_dof` + `OrbitalTouchdown` (`world`) zu einer gemeinsamen, deterministischen 6-DOF-Dekorator-Kette zusammenführen.
- [ ] **Single Source of Truth für Schiffsvoxel**: `BrickStructure` (`Brick8`-Arena) als alleinige Datenquelle für Masse, Trägheit, Kollision, Raycast, Rendering und Bauen statt manueller Synchronisation zwischen `BrickStructure` und `CraftBlueprint` (`Vec<VehiclePart>`).
- [ ] **Fail-Fast statt stiller Fallbacks in `PlanetaryWorld`**:
  - [ ] `constrain_to_surface` darf im Vakuum nicht still `position` zurückliefern (stattdessen explizites `SurfaceContact` / polymorphes `GroundSupport`).
  - [ ] `HeliosphereWorld` (`NearBody::enact`) darf im tiefen All nicht still auf `self.earth` zurückfallen.
  - [ ] `PlanetaryWorld` (65+ Methoden) weiter in klar getrennte kleine Verträge entkoppeln.
- [ ] **`CosmicFrame` pro `GridBody` + durchgehendes `i64` `CosmicPos`**:
  - [ ] Jedes orbitale Schiff speichert seinen eigenen `CosmicFrame` / `CosmicPos` im WAL (auch in Deep Space ohne aktiven Planeten-Frame).
  - [ ] `CraftPose`, `AvatarBody` und `CameraAnchor` rechnen in `i64` (`0,1 mm`-Ticks) bis unmittelbar vor der GPU-Matrix-Erzeugung (keine `f32`-Abrundung bei `CameraAnchor::from_eye_f32`).
- [ ] **Versteckte Interior-Mutability auflösen**: `RefCell<VicinityCache>` mit 2-Slot-Limit in `HeliosphereWorld` durch explizite aktive Vicinity-Verwaltung ohne `&self`-Mutation ablösen.
- [ ] **Bewegte Luken-Animation auf fahrenden Schiffen**: `HatchMotion` speichert aktuell `target: Vec3` in Weltkoordinaten statt `(CraftIdentity, local_cell)` — wenn ein Schiff während der 0,6-s-Öffnungsanimation schnell fliegt, verfehlen die Folgestufen das Schiff.

### B. `0 g`-Lokomotion, Mag-Boots & EVA-Feeling (`client`)
- [ ] **Explizites polymorphes `LocomotionRegime`**: `CrustStride` | `ShipDeck` | `VacuumEva` | `Helmed` als ein geschlossenes Zustandsobjekt, das Position, Geschwindigkeit, Horizont-Quaternion, Schrittanimation und Kamera gemeinsam besitzt (statt 4 entkoppelter Objekte `BodySpan`, `DeckFooting`, `AvatarSight`, `ZeroGFlight`).
- [ ] **Echtes 3D-Blickrichtungs-Schweben in `0 g`**: In `BallisticFloat` `WASD` entlang der vollen 3D-Blickrichtung (inkl. Pitch) statt nur flach auf der Deck-Ebene projiziert, plus optionales 6-DOF-Rollen (`Q`/`E`) ohne starres `±1,54 rad` Pitch-Clamp im All.
- [ ] **Optionaler manueller Mag-Boot-Toggle (z. B. `B` oder `M`)**: Bewusstes Ein-/Ausschalten von Magnetstiefeln auf metallischen Decks im `0 g`-Betrieb (wie in *The Expanse*), inkl. klarem HUD-Indikator und gedämpftem Magnet-Klack-Audio.
- [ ] **Trägheits-Handrails / Wand-Abstoßen in `0 g`**: Sanftes Abstoßen von Cockpit-Wänden statt reinem unsichtbarem Schub im Innenraum, und realistisches Mitschwingen bei schneller Schiffsrotation (Coriolis-/Euler-Kräfte im Cockpit-Inneren).

### C. Multiplayer, Co-op & WAL-Persistenz (`sanctuary`)
- [ ] **Echte Co-op-Synchronisation von Live-Hüllenänderungen & Luken auf orbitalen Schiffen**: `BrickDelta` / `GridBodyState`-Deltas für Umbauten, Lackierungen und Luken-Zustände auf fliegenden Schiffen im Multiplayer-Stream ausrollen.
- [ ] **Pre-existing Test-Drift in `fleet_wal_persistence` klären**: In `orphaned_helm_claim_in_wal_preserves_crane_craft_on_reboot` und `uncommitted_helm_claim_is_not_persisted_across_crash` liefert `rig_craft_parts` aktuell `342` statt `dart.part_count() == 344` (2 überlappende/multi-block Teile beim Crane-Snapshot-Roundtrip).

---

## Was ich tun würde, wenn ich komplett freie Hand hätte

Wenn ich die Architektur ohne Rücksicht auf Altlasten einmal sauber durchziehen dürfte, würde ich **kein Big-Bang-Rewrite** machen, sondern das Fundament in **5 klaren, streng objektorientierten Etappen** (jeder Schritt kompilierbar, testbar, `<= 300` Zeilen pro Datei, strikt Pure OOP) auf eine einzige physikalische Wahrheit umbauen:

### Zielbild: Eine Hierarchie, eine Physik, ein Voxel-Modell
```text
SolarSystem (i64 CosmicPos)
 └─ ReferenceFrame (Body | BeltAsteroid | DeepSpace)
     └─ SpatialBody (Planet | Station | Spacecraft)  <-- EIN BrickStructure-Volumen
         ├─ ChildBody (Docked Spacecraft)            <-- lokaler Transform relativ zum Parent
         └─ CrewMember (Seated | Deck | Eva)         <-- EIN polymorphes LocomotionRegime
             └─ CameraRig                            <-- Kamera-relativer f32-Offset erst am Ende
```

### Etappe 1 — Raumschiff bleibt immer in der Welt (Größter Hebel)
1. **`HelmedCraft` verliert `VehicleAssembly`-Besitz**: Beim Einsteigen ans Steuer wird das Schiff **nicht** mehr per `swap_remove` aus `OrbitalFleetWorld` entfernt. `HelmedCraft` hält nur `CraftIdentity` + `CockpitControls` und sendet pro Tick eine unveränderliche `PilotOrder` an die Welt.
2. **Eine vereinheitlichte 6-DOF-Physik-Pipeline in `world`**: `GravitationStep -> PropulsionStep -> AtmosphericEntryStep -> CrustTouchdownStep` läuft identisch für gesteuerte **und** ungesteuerte Schiffe.
3. **Sofortiger Gewinn**: Kein Zustandssprung mehr beim Aufstehen/Hinsetzen, kein doppelter Physik-Code, kein Co-op-Ghost-Ship, und `HatchMotion` arbeitet in schiffslokalen Koordinaten `(CraftIdentity, CellCoord)` — Luken öffnen sich auch bei `200 km/s` fehlerfrei.

### Etappe 2 — Ein einziges polymorphes `LocomotionRegime` im Client
1. **Zustandsmaschine als echte Objekte statt `if`-Ketten**:
   - `PlanetaryFootfall` (nur auf fester Kruste mit echter Schwerkraft)
   - `VesselInterior` (schiffslokale Koordinaten `(CraftIdentity, local_pos, local_vel)`, wahlweise `FreeZeroG`, `MagBootLatch`, `ThrustGravity` mit `HighGBurden`)
   - `VacuumEva` (echtes 6-DOF-Schweben mit freiem Rollen `Q`/`E`, 3D-Blickrichtungs-Schub, `EvaHullGuard` + Magnet-Greifen an Außenhüllen)
   - `HelmStation` (Pilot/Passagier direkt an Sitz-Transform gekoppelt)
2. **Ein Besitzer für Horizont & Kamera**: Jedes Regime liefert selbst `(world_eye, horizon_up, stride_rhythm, camera_mode)`. Kein Kampf mehr zwischen `terrain_up`, `deck_up`, `SurfaceFlight` und `ZeroGFlight`.

### Etappe 3 — `BrickStructure` als alleinige Voxel-Wahrheit
1. **`CraftBlueprint` wird reiner Bauplan/Serialisierungs-Typ**: Sobald ein Schiff existiert, lebt seine Geometrie **ausschließlich** in `GridBody::grid` (`BrickStructure` + `InertialBricks`).
2. **Kollision, Raycast, Deck-Support, Luken, Masse, Trägheit und Mesh-Baking** lesen alle aus demselben `BrickStructure` (mit einem einzigen `HullDatum` inkl. Landebeinen).
3. **Sofortiger Gewinn**: `HullMason::sync_blueprint()` verschwindet komplett; keine versetzten Raycasts, keine vergessenen `sync_blueprint()`-Aufrufe, keine divergierenden Kollisions-/Render-Hüllen, und der `342 vs 344` Crane-Snapshot-Mismatch erledigt sich mit.

### Etappe 4 — Durchgängige `i64` `CosmicPos` & echter Frame-Baum
1. Jeder `GridBody` besitzt seinen eigenen `CosmicAnchor` (`CosmicFrame` + `CosmicPos` in `0,1 mm`-Ticks).
2. Beim Rendern wird die Kamera als `CosmicPos` abgezogen (`(body_pos - camera_pos).to_f32()`) — **null** `f32`-Jitter, egal ob `10 m` über der Erde oder `40 Mio. km` im Asteroidengürtel.
3. `RefCell<VicinityCache>` wird durch einen expliziten, vorhersehbaren `ActiveSolarBodies`-Pool im Tick ersetzt (keine versteckte Mutation in `&self`, beliebig viele nahe Himmelskörper statt hartem 2-Slot-Limit).

### Etappe 5 — Expanse-Feeling im Cockpit & EVA polieren
1. **Echtes 6-DOF-EVA & `0 g`-Innenraum-Schweben**: Blickrichtungs-Schub (`WASD` fliegt wohin man schaut), freies Rollen (`Q`/`E`), optionaler `Mag-Boot`-Schalter (`B`) mit spürbarem Einrasten auf Metalldecks.
2. **Physikalische High-G-Rückmeldung vollenden**: Neben dem bereits eingebauten `HighGBurden` (langsameres Gehen, kein Springen ab `2 G`, in die Hocke gedrückt ab `2,5 G`, festgenagelt ab `4,5 G`) auch leichtes Kamera-Absacken, schwereres Kopf-Drehen bei `>= 3 G` und spürbare Seitenkräfte bei hartem Gieren/Rollen im Cockpit.
3. **Fail-Fast-Testnetz**: Für jeden Übergang (`Planet <-> Orbit <-> DeepSpace`, `Pilot <-> Deck <-> EVA <-> Andocken`, `Save <-> WAL-Reload <-> Co-op`) ein atomarer Invarianten-Test, der garantiert, dass niemand mehr durch Wände, durch Planeten oder in unsichtbare Vakuum-Böden fällt.
