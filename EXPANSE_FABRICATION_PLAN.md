# Expanse Fabrication & Hand-Terminal Plan

## Zielbild (*The Expanse* Hard-Sci-Fi Industrie-Kette)

Das mobile **Holo-Slate (Hand-Terminal)** und die stationären Werkstätten erhalten eine glasklare, thematisch stimmige Arbeitsteilung ohne doppelte Kategorien:

1. **Hand-Terminal (`HoloSlate`) — Feld-Fertigung & Zentraler Bauplan-Index**
   - **Feld-Basics (`EVA`)**: `WeldTorch`, `CoreDrill`, `SuitRadio`, `FieldCamera`, `VehicleBlueprint` — das Basis-Schweißwerkzeug (`WeldTorch`) ist direkt im Feld verfügbar (zwingend nötig für `Frame`-Schweißen).
   - **Struktur (`HULL`)**: `PlankBlock`, `TitaniumHull`, `CantileverCrane`.
   - **Grundmaschinen (`MACHINES`)**: `CargoPod`, `ArcFurnace`, `AssemblyBench`, `SuitFoundry`, `ChromaSynth`, `ElectrolysisPlant`, `CrewBerth` (werden als `Frame` platziert und mit der `WeldTorch` fertiggeschweißt).
   - **Kabine & Rover (`COCKPIT`)**: `SteeringWheel`, `PedalCluster`, `CarWheel`, `BoardingLadder`, `CrashCouch`, `CabinLight`, `CabinPanel`, `CabinCabinet`.
   - **Zentraler Werkstatt-Index (`SHOPS`)**: Read-Only-Bauplan-Referenz für alle stationären Maschinen-Rezepte (`ArcFurnace`, `AssemblyBench`, `SuitFoundry`) mit 3D-Vorschau, Zutaten-Check und klarem Stations-Badge (`REQ: ARC FURNACE`, `REQ: ASSEMBLY BENCH`, `REQ: SUIT FOUNDRY`). Ein Druck auf `Enter` craftet diese Teile **nicht** aus der Hosentasche.

2. **Machine Shop (`AssemblyBench`) — 4 ausgewogene Industrie-Divisionen**
   - **`DRIVES` (6)**: `AircraftEngine`, `PropulsionBell`, `PropellantTank`, `ThermalFin`, `RocketNozzle`, `FusionTorch`
   - **`AIRLOCKS` (7)**: `LandingLeg`, `CockpitHatch`, `UnnHatch`, `BelterHatch`, `CommercialHatch`, `DockingRing`, `AirlockChamber`
   - **`AVIONICS` (7)**: `FlightConsole`, `PhosphorConsole`, `RocketCamera`, `ArmoredViewport`, `WallDisplay`, `LaserBeacon`, `BlackBoxPod`
   - **`TOOLS` (6)**: `WeldTorch`, `ArcCapacitor`, `PlasmaManifold`, `CarbideBore`, `PlasmaCutter`, `CoatGun`

3. **Metallurgie (`ArcFurnace`) & EVA-Locker (`SuitFoundry`)**
   - Unverändert als physische Spezialstationen (`AlloyHull`, `CarbonSilicate`, `TitaniumBillet` im Vakuum; `MagBoots`, `EvaJetpack`, `GCompressionVest`), aber nun direkt im `SHOPS`-Tab des Hand-Terminals auffindbar.

---

## Checkliste

### Phase 1: Machine Shop (`AssemblyBench`) neu strukturieren
- [x] `ShopCategory` in `crates/client/src/menu/assembly_bench/catalog.rs` auf 4 Divisionen (`Drives`, `Airlocks`, `Avionics`, `Tools`) umbauen
- [x] `AircraftEngine`, `PropulsionBell`, `PropellantTank`, `ThermalFin` in `DRIVES_SHOP` aufnehmen
- [x] `ShopRect::tab` in `crates/client/src/menu/assembly_bench/state.rs` dynamisch für 4 Tabs layouten

### Phase 2: Hand-Terminal (`HoloSlate`) bereinigen & Werkstatt-Index einbauen
- [x] Pure-OOP Domain-Objekte `FabricationStation` und `FabricationOrder` einführen (Tell-Don't-Ask, max. 4 Felder pro Struct, Datei < 300 Zeilen)
- [x] `WeldTorch` in `EVA_ENTRIES` aufnehmen (Feld-Basiswerkzeug)
- [x] Antriebs-Rezepte aus mobilem Taschen-Crafting entfernen und 5. Tab (`SHOPS`) als zentralen Referenz-Index für `ArcFurnace`, `AssemblyBench` und `SuitFoundry` ausstatten
- [x] Mobiles Crafting für stationäre Referenz-Einträge blockieren (`!station.field_craftable()`)
- [x] `SlateProjection` (`crates/client/src/holo_slate/glass.rs`) um 8-Zeilen-Scrolling (`SlateFocus`), Stations-Tags (`[F]`/`[B]`/`[S]`) und klare Stations-Badges erweitern

### Phase 3: Verifikation, Yegor-Review & Tests
- [x] Yegor-Bugayenko-Review durchführen und alle Kritikpunkte (Tell-Don't-Ask, keine Getter/Train-Wrecks, sauberer Primärkonstruktor, kein `-er`-Name, keine zirkulären Imports) beheben
- [x] Unit-Tests in `crates/client/src/holo_slate/tests.rs` erweitern (WeldTorch im Feld craftbar, `SHOPS`-Referenz blockiert Taschen-Crafting)
- [x] Unit-Tests in `crates/client/src/menu/assembly_bench/tests.rs` auf 4 Divisionen & verschobene Antriebe aktualisieren
- [x] Alle betroffenen Tests (`holo_slate`, `assembly_bench`, `arc_furnace`, `chroma_synth`) mit `cargo test --offline` grün ausführen (15/15)
- [x] Zeilenlimit (`wc -l` < 300 Zeilen) und Pure-OOP-Regeln für alle geänderten Dateien prüfen
