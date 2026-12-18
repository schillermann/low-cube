# High-G Burn & Physiologische G-Belastung (The Expanse) – Umsetzungs-Checklist

## 1. Bereits umgesetzt
- [x] **Rumpfbreiter Epstein-Schub (`MCRN DART`)**: `WIDE_FUSION_TORCH_THRUST = 5_600.0` für die rumpfbreite `HalfSlab`-Epstein-Düse in [`impulse/mod.rs`](crates/world/src/relief/vehicle_assembly/impulse/mod.rs) und [`propulsion.rs`](crates/world/src/relief/vehicle_assembly/part/propulsion.rs) (11,0 G bei 100 %, 16,5 G bei 150 % Overdrive).
- [x] **Kumulative, tödliche High-G-Belastung**: `burden` + nichtlineare Dosis-Kurve + Erholung + `collapsed()` in [`high_g.rs`](crates/client/src/posture/high_g.rs) und Übergang zu `AvatarPosture::perish()` in [`posture/mod.rs`](crates/client/src/posture/mod.rs).
- [x] **Mortalitäts-Trigger beim G-LOC**: Sofortiger Blackout-Start in [`mortal_motor.rs`](crates/client/src/avatar/mortal_motor.rs) sowie Parken des Schiffs über `AvatarCondition::park_craft` vor dem Erde-Respawn.
- [x] **Atomare Unit-Tests**: Tests für `HighGStrain`-Erholung, tödlichen Overdrive-Kollaps, `CrashCouch + Juice`-Schutz und `MCRN DART` 11 G / 16,5 G in [`high_g.rs`](crates/client/src/posture/high_g.rs) und [`readiness.rs`](crates/world/src/relief/craft_entity/blueprint/readiness.rs).

---

## 2. Kritische Live-Gameplay-Bugs (Priorität 1)
- [x] **Tunnelblick & Todes-Blackout in Raketen rendern**: In [`helm_optics.rs`](crates/client/src/avatar/helm_optics.rs) (`emit_flight_layers` & `EngineIgnition::Offline`) wird `posture.emit_reticle_at(...)` bei allen Raketen komplett übersprungen. Physiologisches Overlay (High-G-Tunnelblick + `VitalStrain`-Blackout) vom Fadenkreuz trennen und **als oberste Schicht über allen HUD-/Avionik-/Shortcut-Overlays** in [`console.rs`](crates/client/src/avatar/berth/console.rs) zeichnen, damit HUD-Linien nicht durch den Blackout leuchten.
- [x] **High-G-FOV-Verengung im Raketenflug aktivieren**: In [`embodied/mod.rs`](crates/client/src/avatar/embodied/mod.rs) (`step_motion` im `step_driving`-Zweig) `self.sight_line.advance_lens(...)` aufrufen, damit `posture.cardiac_fov()` während des Flugs (Cockpit & Nose-Cam) wirkt und danach sauber zurückblendet.
- [x] **Dead-Man-Switch beim Piloten-Tod**: Vor dem Parken des Schiffs in [`mortal_motor.rs`](crates/client/src/avatar/mortal_motor.rs) / [`helmed.rs`](crates/client/src/drive/helmed.rs) den Schub auf `0` schneiden (`proper_accel = Vec3::ZERO`), damit die verlassene Rakete nach dem Tod nicht endlos mit 16,5 G davonrast.
- [x] **Crash-Couch-Juice-Paradoxon auflösen**: In [`overdrive.rs`](crates/client/src/drive/rocket/overdrive.rs) wird *The Juice* derzeit nur bei Overdrive (`> 100 %`) injiziert – dadurch tötet **100 % Normalschub (11,0 G)** ohne Juice in ~8,5 s, während **110 % Overdrive (12,1 G)** mit Juice (`13,5 G` Limit) völlig sicher ist. Juice-Injektion an die reale G-Last (`proper_g > COUCH_BASE_G`) oder konsistent an die Belastungsgrenze koppeln.

---

## 3. Physik- & Simulations-Korrektheit (Priorität 2)
- [x] **Decorator-Reihenfolge in `sample_loaded_impulse` korrigieren**: In [`blueprint/mod.rs`](crates/world/src/relief/craft_entity/blueprint/mod.rs) `FusionTorchStage` **vor** `VernierAttitudeStage` einordnen, damit vertikale RCS-Düsen bei aktivem Epstein-Drive sauber abschalten (konsistent mit `rcs_demands` / Wireframe).
- [x] **Echte Körper-G-Last (`proper_g`) statt Wunsch-Schub messen**: In [`rocket/mod.rs`](crates/client/src/drive/rocket/mod.rs) `proper_g` aus der **realen** nicht-gravitativen Geschwindigkeitsänderung (nach `NozzleThrustStep`-Taper, `AtmosphericEntryStep`-Reentry-Bremsung und `TouchdownStep`-Aufprall) berechnen – so wirken auch Aerobraking-G und Aufprall-G, und am Speed-Cap entstehen keine Geister-G.
- [x] **Overdrive (> 100 %) in `CraftPose` erhalten**: In [`order.rs`](crates/world/src/relief/vehicle_assembly/impulse/order.rs) `pose_motion()` nicht hart auf `[-1.0, 1.0]` klemmen, damit Außenansicht, Multiplayer und Plumes auch 101–150 % Schub korrekt abbilden.
- [x] **Passagiere & stehende Crew ebenfalls G-Belastung aussetzen**:
  - `VehiclePilot::Passenger` in [`pilot.rs`](crates/client/src/drive/pilot.rs) mit der echten Schiffs-`proper_g` versorgen statt `0.0`.
  - In [`body/mod.rs`](crates/client/src/avatar/body/mod.rs) (`step_ship_deck`) stehende Crew während eines High-G-Burns belasten statt über `step_vital_recovery(dt)` zu heilen, und [`DeckFrame::thrust_from_pose`](crates/world/src/relief/craft_entity/deck.rs) nicht auf `14.0 m/s²` (~1,4 G) klemmen.
  - Beim Aufstehen/Aussteigen in [`seating.rs`](crates/client/src/avatar/berth/seating.rs) bestehende `HighGStrain`-Belastung nicht sofort auf `0` zurücksetzen, sondern regulär ausklingen lassen.

---

## 4. Audio-, HUD- & Savegame-Feinschliff (Priorität 3)
- [x] **Pre-Blackout-Herzschlag & Belastungs-Feedback**: Akustisches Herzschlag-Warnsignal (`MonitoredPulse`) bereits in der kritischen Vor-Phase (`burden >= 0.50`) auslösen, nicht erst nach unumkehrbarem `perish()`.
- [x] **Overdrive-Akustik (101–150 %) hörbar machen**: In [`acoustics/src/deck.rs`](crates/acoustics/src/deck.rs) klemmen `ep_gain` (`.clamp(0.0, 0.66)`) und `ep_rate` (`.clamp(0.0, 1.0)`) den Epstein-Loop exakt bei 100 % – 150 % Overdrive klingt akustisch identisch zu 100 %. Headroom für Gain & Pitch-Anstieg bis `1.50` freigeben.
- [x] **Inventar-Sperre in Raketen-Kameras**: In [`embodied/optics.rs`](crates/client/src/avatar/embodied/optics.rs) wird `ControlAction::Satchel` blockiert, solange der Spieler mit einer Außenkamera der Rakete (`hull_camera_lens().is_some()`) verbunden ist. Erst nach Rückkehr ins Cockpit / Abkoppeln von der Kamera lässt sich das Inventar öffnen.
- [x] **Physik-Konstanten zentralisieren**: Duplizierte Konstanten (`MIN_CRAFT_MASS`, `MAX_THRUST_ACCEL`, `MAX_FUSION_ACCEL`, `MAX_KEEL_FUSION_ACCEL`) zwischen [`impulse/mod.rs`](crates/world/src/relief/vehicle_assembly/impulse/mod.rs) und [`readiness.rs`](crates/world/src/relief/craft_entity/blueprint/readiness.rs) auf eine einzige Quelle zusammenführen.
- [ ] **Schub-vs.-Masse-Architektur vereinheitlichen**: Evaluieren, ob `FullCube`-`FusionTorch` bzw. benutzergebaute Großschiffe über Reaktor-/Triebwerksgröße (analog `ScalableBellStage` / `GridBody`) statt über Blockform (`HalfSlab`) + harte Caps skaliert werden sollen.
- [ ] **Alt-Schiffe in Savegames (`worlds/world_2`)**: **Keine Rückwärtskompatibilität nötig** — bestehende Alt-Saves / Alt-Raketen müssen nicht migriert werden (können bei Bedarf einfach neu aus dem Blueprint gespawnt bzw. zurückgesetzt werden).
- [ ] **Veraltete `client`-Tests nachziehen**: Bestehende Fehler unabhängig von High-G bereinigen (z. B. `KeyX`-Zündung in [`solar_chart_tests.rs`](crates/client/src/solar_chart_tests.rs), Architektur-Guard in [`digest.rs`](crates/world/src/relief/craft_entity/blueprint/digest.rs)).

---

## Hinweise für die Fortsetzung
- **Keine Rückwärtskompatibilität nötig**: Savegames, Blueprint-Formate und Physik-Parameter dürfen ohne Migrations-Altlasten sauber weiterentwickelt werden.
