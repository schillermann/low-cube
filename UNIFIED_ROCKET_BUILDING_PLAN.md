# Unified Rocket Building Plan (Einheitliches Raketen- & Schiffsbauen)

## Zielbild

Das Bauen, Umbauen und Zerlegen von Raketen/Raumschiffen soll **überall identisch funktionieren** — egal ob ein Schiff:
1. auf einem Planeten gelandet/geparkt ist (`OverhangMolds::fleet`),
2. an einem Kran (`CantileverRig`) oder Magnetflansch (`DockingRing`) hängt (`RigRegistry`), oder
3. im Orbit bzw. frei schwebend in der Luft ist (`OrbitalFleetWorld::fleet`).

### Kernprinzipien
- **Kein Kran-Zwang nach der Landung:** Da Blöcke ohnehin nicht mehr mit bloßen Händen, sondern ausschließlich mit dem **Multi-Tool** abgebaut werden, ist die historische `car_locked_at`-Sperre gegen versehentliches Zerlegen obsolet.
- **Ein einziger Rumpf-Editor (`HullMason`) für alle `GridBody`-Schiffe:** Anbauen, Skalier-Module platzieren, Multi-Tool-Zerlegen, Hologramm-Vorschau und Blaupausen-Erfassung laufen für geparkte Oberflächen-Schiffe und orbitale Schiffe über dieselbe `GridFleet` / `HullMason`-Logik.
- **Einheitlicher Start eines neuen Schiffs:** Ein neues Schiff beginnt immer an einem Start-Anker (`DockingRing` als Magnetflansch auf Planet/Orbit oder `CantileverRig` als Kran auf dem Planeten). Sobald das Schiff existiert, baut man überall direkt am Schiff weiter.
- **Kran (`CantileverRig`) bleibt nützlich, aber optional:** Weiterhin hilfreich zum Anheben unter Schwerkraft (Bau an der Unterseite: Düsen, Räder, Landebeine) und für Blaupausen-Aufbau.
- **Architekturregeln (`AGENTS.md`):** Pure OOP (max. 4 Felder pro Struct, max. 300 Zeilen pro Datei, keine `-er`/`-or`-Namen, kein `is_`-Präfix, kein Dead Code, Fail-Fast, atomare Tests).

---

## Ist-Zustand (Analyse der aktuellen Lücken)

| Fähigkeit | Am Kran (`RigRegistry`) | Am Boden geparkt (`OverhangMolds::fleet`) | Im Orbit (`OrbitalFleetWorld::fleet`) |
|---|---|---|---|
| Blöcke/Module anbauen | Ja (`MoldStack`) | **Nein** (nur Terrain/Kran) | Ja (`HullMason`) |
| Multi-Tool Abbauen (`harvest_surface`) | Ja | **Gesperrt** (`ParkedStructure::locked_at`) | Ja (`HullMason`) |
| Multi-Tool Vorprüfung (`surface_yields_to`, `loosen_surface`, `aimed_surface_medium`) | Ja | **Gesperrt** (`car_locked_at`) | **Fehlt** (delegiert nur an `origin`) |
| Cyan-Hologramm (`plan_molded_block`) | Ja | **Nein** (zeigt Terrain oder nichts) | **Fehlt** (delegiert nur an `origin`) |
| Leeres Schiff nach letztem Block entfernen | Ja | — | **Prüfen/Absichern** |
| Blaupause kopieren (`capture_vehicle_blueprint`) | Ja | Ja | **Fehlt** (delegiert nur an `origin`) |
| Lackieren / Signale / Kamera drehen | Ja | Ja | **Prüfen** (`coat_surface`, `apply_signal_at`) |

---

## Schritt-für-Schritt-Plan & Checkliste

### Phase 1: `HullMason` & `GridFleet` als einheitliche Schiffsbau-Schnittstelle vervollständigen
Dateien:
- `crates/world/src/grid_body/hull_edit.rs`
- `crates/world/src/grid_body/fleet.rs`
- `crates/world/src/relief/planned_mount.rs`

- [ ] **1.1 Ziel-Abfrage (Read-Only) in `HullMason` / `GridFleet` ergänzen:**
  - `aimed_medium(&self, eye: Vec3, dir: Vec3) -> Option<BlockMedium>` (trifft lokalen `BrickStructure`-Block entlang `local_ray`)
  - `aimed_face(&self, eye: Vec3, dir: Vec3) -> Option<AimedFace>` (für Multi-Tool-Zielanzeige & Strahl-Trefferpunkt)
  - `yields_to(&self, eye: Vec3, dir: Vec3, edge: MiningEdge) -> Option<bool>` (prüft `medium.yields_to(edge)`, respektiert unzerstörbare Blöcke)
  - `plan_molded_on_aimed(&self, eye: Vec3, dir: Vec3, mold: BlockMold) -> Option<PlannedMount>` (erzeugt cyanfarbenes `MountDomain::CraftRig`-Hologramm exakt an der `HullMason`-Zielzelle `(pu, pv, pw)` im `CraftPose`-Frame)
- [ ] **1.2 Selbst-Einschluss & Kollisions-Guard in `HullMason::place_molded` / `place_scaled` prüfen:**
  - Sicherstellen, dass kein Block direkt in den eigenen Avatar-Körper platziert wird (analog `PlacementTarget` auf Terrain).
- [ ] **1.3 Leeres Schiff nach letztem abgebauten Block aufräumen:**
  - In `GridFleet::harvest_on_aimed`: Wenn `body.structure().vacant()` nach `hull_mason().harvest(...)` wahr ist, das leere `GridBody` aus `self.bodies` entfernen (kein unsichtbares Geisterschiff).
- [ ] **1.4 Orbitale Blaupausen-Erfassung in `GridFleet`:**
  - `GridFleet::capture_orbital_blueprint(&self, eye: Vec3, dir: Vec3) -> Option<CraftBlueprint>` (oder Vereinheitlichung mit `capture_blueprint_at`), sodass man auch im Orbit Blaupausen von Schiffen kopieren kann.
- [ ] **1.5 Lackieren & Signale in `GridFleet`:**
  - Sicherstellen, dass `coat_on_aimed` und `signal_on_aimed` über `HullMason` / `GridFleet` sowohl für gelandete als auch orbitale Schiffe funktionieren.

---

### Phase 2: Gelandete Schiffe auf Planeten (`OverhangMolds::fleet`) entsperren & an `HullMason` anbinden
Dateien:
- `crates/world/src/relief/molded_structure/layers.rs`
- `crates/world/src/relief/overhang_molds/mod.rs`
- `crates/world/src/relief/overhang_molds/placement.rs`
- `crates/world/src/relief/overhang_molds/blueprints.rs`
- `crates/world/src/relief/face/facets.rs` (und `crates/world/src/relief/face/blueprints.rs`)
- `crates/world/src/relief/terraced.rs`

- [ ] **2.1 Historische Sperre entfernen:**
  - In `ParkedStructure::locked_at` (`layers.rs`): `self.fleet.layer_occupied_at(...)` entfernen, sodass nur noch echte unzerstörbare Strukturen (z. B. `SanctuaryStructure` / `OriginStone`) gesperrt bleiben.
  - Prüfen, ob `car_locked_at` im gesamten Workspace umbenannt/bereinigt werden kann (z. B. `sanctuary_locked_at` oder direkt `locked_at`), ohne bestehende `OriginStone`-Schutztests zu brechen.
- [ ] **2.2 Direktes Anbauen an gelandete Schiffe (`place_molded_block` & `place_scaled_module`):**
  - Vor dem Terrain-Fallback (`WorldCube`) prüfen, ob der Blickstrahl (`eye`, `direction`) ein gelandetes Schiff in `OverhangMolds::fleet` trifft.
  - Falls ja: Block/Modul über `self.fleet.place_molded_on_aimed(eye, direction, mold)` bzw. `place_scaled_on_aimed(...)` am Schiff anbauen (`CraftPose` bleibt erhalten, kein Sektor-Rebuild nötig, nur ggf. Schiff-Mesh-Revision / `Blueprint` aktualisieren — passiert in `HullMason::sync_blueprint()`).
  - Sonderfall `CantileverRig`: Wenn der Spieler einen Kran platzieren will, weiterhin auf dem Terrain platzieren (nicht am Schiff anheften).
- [ ] **2.3 Direktes Abbauen mit Multi-Tool an gelandeten Schiffen (`harvest`, `loosen`, `surface_yields_to`, `aimed_surface_medium`):**
  - `surface_yields_to` und `aimed_surface_medium` prüfen zuerst `OverhangMolds::fleet` entlang des Strahls (`eye`, `direction`), bevor sie auf Terrain/Kran zurückfallen.
  - `loosen` unterstützt Multi-Tool-Abbau-Stufen auf gelandeten Schiffen (oder schaltet sauber bis zum `harvest` durch, ohne den Abbaufortschritt zu blockieren).
  - `harvest` ruft bei Treffer auf einem gelandeten Schiff `self.fleet.harvest_on_aimed(eye, direction)` auf und gibt das `BlockMedium` zurück ins Inventar.
- [ ] **2.4 Hologramm-Vorschau für gelandete Schiffe (`plan_molded_block`):**
  - In `FacetedReliefFace` / `OverhangMolds`: Wenn der Strahl ein gelandetes Schiff trifft, `self.fleet.plan_molded_on_aimed(eye, direction, mold)` zurückgeben, damit die cyanfarbene `CraftRig`-Vorschau exakt an der Schiffszelle erscheint.
- [ ] **2.5 Physik & Kollision nach Umbau am Boden:**
  - Nach Hinzufügen/Entfernen von Blöcken an einem gelandeten Schiff prüfen, ob `GridBody::pose` bzw. Bodenhöhe (z. B. wenn unten ein Triebwerk ergänzt wird) sauber angepasst oder stabil gehalten wird, sodass das Schiff nicht im Boden feststeckt.

---

### Phase 3: Orbitale Schiffe (`OrbitalFleetWorld`) auf denselben Stand bringen
Dateien:
- `crates/world/src/celestial/orbital_fleet/mod.rs`
- `crates/world/src/celestial/orbital_fleet/traits.rs`

- [ ] **3.1 Multi-Tool-Methoden an `self.fleet` anschließen:**
  - `surface_yields_to`: Erst `self.fleet.yields_to(eye, direction, edge)`, sonst `self.origin.surface_yields_to(...)`.
  - `aimed_surface_medium`: Erst `self.fleet.aimed_medium(eye, direction)`, sonst `self.origin.aimed_surface_medium(...)`.
  - `aimed_surface_face`: Erst `self.fleet.aimed_face(eye, direction)`, sonst `self.origin.aimed_surface_face(...)`.
  - `loosen_surface`: Bei Treffer auf `self.fleet` entsprechendes `BlockMedium` zurückgeben, damit der Multi-Tool-Abbauzyklus im Orbit exakt gleich abläuft wie auf Planeten.
- [ ] **3.2 Hologramm-Vorschau & Blaupause im Orbit:**
  - `VesselDeck::plan_molded_block`: Erst `self.fleet.plan_molded_on_aimed(eye, direction, mold)`, sonst `self.inner().plan_molded_block(...)`.
  - `VesselDeck::capture_vehicle_blueprint`: Erst `self.fleet.capture_orbital_blueprint(eye, direction)`, sonst `self.inner().capture_vehicle_blueprint(...)`.
- [ ] **3.3 Lackieren & Signale im Orbit:**
  - `coat_surface` und `apply_signal_at` erst auf `self.fleet` versuchen, sonst an `self.origin` delegieren.
- [ ] **3.4 Einheitlicher Start-Anker prüfen:**
  - `DockingRing` startet sowohl auf dem Planeten (Magnetflansch) als auch im Orbit (`spawn_orbital_flange`) ein neues Schiff. Prüfen, ob das Verhalten konsistent und intuitiv ist (inkl. Hologramm-Vorschau für den ersten Block im Orbit).

---

### Phase 4: Client-UX, Multi-Tool & Kran-Komfort
Dateien:
- `crates/client/src/multi_tool/`
- `crates/client/src/avatar/`
- `crates/client/src/session/display/stage_cues.rs`

- [ ] **4.1 Multi-Tool-Strahl & Funken/Feedback auf Schiffen testen:**
  - Sicherstellen, dass der Multi-Tool-Laser/Dismantle-Modus auf gelandeten UND orbitalen Schiffen trifft, den Abbaufortschritt anzeigt und Blöcke zuverlässig ins Inventar zurückliefert.
- [ ] **4.2 Hologramm-Rendering in `CraftPose`-Orientierung prüfen:**
  - Sicherstellen, dass `PlannedMount` auch bei beliebig rotierten (nicht achsenausgerichteten) Schiffen im Orbit oder mit freiem 360°-Yaw am Boden das Cyan-Hologramm korrekt gedreht rendert.
- [ ] **4.3 Optional (UX-Verbesserung Kran):**
  - Überlegen, ob man eine geparkte Rakete auch **stehend** (ohne vorher im Sitz sitzen zu müssen) an einen benachbarten Kran einhängen können soll, falls man sie zum Unterseiten-Bau anheben möchte.

---

### Phase 5: Multiplayer, Chronicle & Persistenz (`crates/sanctuary`)
Dateien:
- `crates/sanctuary/src/chronicled_planet.rs`
- `crates/sanctuary/src/warded_planet.rs`
- `crates/sanctuary/src/fleet_replay.rs`
- `crates/world/src/chronicle/`

- [ ] **5.1 `WorldFact`-Synchronisation prüfen:**
  - `place_molded_surface_block`, `place_scaled_surface_module` und `harvest_surface` werden bereits als `WorldFact` aufgezeichnet — verifizieren, dass Umbauten an geparkten Schiffen beim Replay (`FleetReplay` / WAL-Neustart) und bei verbundenen Gästen (`RemotePlanet`) exakt reproduziert werden.
- [ ] **5.2 Anti-Cheat / `GuestWard` prüfen:**
  - Sicherstellen, dass Reichweiten- und Block-Kredit-Prüfungen in `WardedPlanet` / `AdminBlockWard` beim Umbau gelandeter und orbitaler Schiffe korrekt greifen (keine False-Positives, keine Exploits).

---

### Phase 6: Tests & Verifikation
- [ ] **6.1 Bestehende Tests prüfen & ggf. anpassen:**
  - Prüfen, ob ältere Tests noch explizit erwarten, dass geparkte Fahrzeuge gegen `harvest_surface` gesperrt sind (`car_locked_at`), und diese an das neue Multi-Tool-Verhalten anpassen.
- [ ] **6.2 Neue atomare Unit-Tests schreiben:**
  - `crates/world`: Block & Modul direkt an gelandete Rakete anbauen (`place_molded_surface_block`, `place_scaled_surface_module`) → Teil erscheint im `CraftBlueprint` und bleibt beim erneuten Einsteigen/Abheben erhalten.
  - `crates/world`: Block von gelandeter Rakete abbauen (`harvest_surface`) → liefert `BlockMedium` zurück; letzter Block entfernt leeres Schiff sauber.
  - `crates/world`: `surface_yields_to`, `loosen_surface`, `aimed_surface_medium` und `plan_molded_block` funktionieren identisch auf gelandeter Rakete (Planet) und schwebender Rakete (Orbit).
  - `crates/world`: `OriginStone` bleibt weiterhin unzerstörbar (Regressionstest).
  - `crates/client`: Multi-Tool-Abbau & Block-Platzierung an gelandeter und orbitaler Rakete im End-to-End-Test.
  - `crates/sanctuary`: Umbau einer gelandeten Rakete überlebt WAL-Replay / Multiplayer-Sync.
- [ ] **6.3 Gesamt-Check ausführen:**
  - `cargo test --workspace` komplett grün.
  - Zeilenlimit prüfen: Alle geänderten `.rs`-Dateien `<= 300` Zeilen, max. 4 Felder pro Struct, keine Compiler-Warnungen / kein Dead Code.
