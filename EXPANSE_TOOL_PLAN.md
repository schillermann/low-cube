# Expanse Tool- & Bausystem – Umsetzungsplan

Architektur- und Umsetzungsplan für das modulare *The Expanse*-Werkzeug-, Gerüstbau- und Upgrade-System (Singleplayer & `sanctuary`-Multiplayer, Pure OOP, 100 % abwärtskompatibel mit bestehenden `chronicle.wal`-Saves).

## Design-Prinzipien
- **Rohmaterialien (Hand):** Unverarbeitete Materialien (`TurfEarth`, `Sand`, `QuarriedStone`, `RawTimber`, `CrustRock`) werden direkt mit EVA-Handschuhen gesetzt.
- **Raffinierte Materialien (Gerüst → Montage-Tool):** Verarbeitete Materialien (`PlanedPlanks`, `AlloyHull`, `TitaniumHull`, `CarbonSilicate`, Maschinen, Schotts) setzen zuerst ein leichtes offenes Gerüst (`HullIntegrity::Frame`) und werden mit **einem** kombinierten Montage-/Schweiß-Tool (`WeldTorch`) ausgebaut – materialabhängig per mechanischem Bolzen-/Niet-Treiber (Holz) oder Lichtbogen (Metall/Titan).
- **Sichtbare Industrie-Upgrades (Mk.I → Mk.II → Mk.III):** Upgrades sind physisch herstellbare Module im `SatchelManifest` (wie `CarbideBore` / `PlasmaCutter` für `CoreDrill`), synchronisieren sich automatisch im Multiplayer ohne Wire-Breaking-Changes und verändern Tempo, Kühlung und 3D-Tool-Optik.
- **Thermik statt Haltbarkeits-Frust:** Lokale Hitze-Simulation (0 Extra-Traffic im Multiplayer) – Werkzeuge zerbrechen nicht, sondern überhitzen bei Dauerlast und profitieren spürbar von Mk.II/Mk.III-Kühlung.

---

## Checkliste

### Phase 1 – Rohmaterial vs. raffinierter Gerüstbau
- [x] `BlockMedium::hand_placed()` in `crates/voxel_prism/src/medium/mod.rs` auf reine Rohmaterialien begrenzt (`PlanedPlanks` aus `hand_placed()` entfernt, damit Holzbretter als `Frame`-Gerüst starten).
- [x] `BlockMedium::timber_framed()` Predicate in `crates/voxel_prism/src/medium/mod.rs` ergänzt.
- [x] Materialabhängiges Ausbau-Feedback in `WeldDeck` (`crates/client/src/tool_belt/weld_action.rs`): Bolzen-/Niet-Sound (`MagClampClonk`) bei `PlanedPlanks`, Lichtbogen (`WeldArcCrackle`) bei Metall/Titan/Maschinen.
- [x] Bestehende Tests in `voxel_prism`, `world` und `client` geprüft + neuen Test für `PlanedPlanks` (`Frame` → `WeldTorch`) ergänzt.

### Phase 2 – Expanse Tool-Upgrades für `WeldTorch` (Mk.I → Mk.II → Mk.III)
- [x] Neue Upgrade-Relikte `ArcCapacitor` (Code `70`, Rezept `58`) und `PlasmaManifold` (Code `71`, Rezept `59`) in `world` (`SurfaceFind`, `RelicCatalog`, `RecipeLedger`, `RELIC_SLOT_COUNT = 72`) registriert.
- [x] `HeldRelic::ArcCapacitor` und `HeldRelic::PlasmaManifold` in `client` (`attire/relic/mod.rs`, `codes.rs`, `tokens.rs`, `lexicon/`, `burden/slot.rs`) angebunden.
- [x] Polymorphen `TorchGrade` (`BelterMk1`, `UnnMk2`, `McrnMk3`) in `crates/client/src/attire/relic/torch_grade.rs` implementiert (`speed_factor`, `cooling_factor`, `accent_tint`, `from_manifest`).
- [x] `ArcCapacitor` (UNN Cyan) und `PlasmaManifold` (MCRN Crimson) als eigenständige 3D-Upgrade-Module in `crates/client/src/attire/relic/tools/mod.rs` skulptiert (ohne künstliche Kopplung an `DrillBit`).
- [x] `WeldDeck` (`crates/client/src/tool_belt/weld_action.rs`) mit `TorchGrade` gekoppelt (Ausbauzeit skaliert mit `1.0×` / `1.6×` / `2.5×`).

### Phase 3 – Lokales Thermik-System (Hitze & Abkühlung)
- [x] Pure-OOP `ToolThermal` Value-Object in `crates/client/src/tool_belt/thermal.rs` (`2` Felder, 0 Netzwerk-Traffic) mit Hitzeaufbau (`warmed`), Upgrade-skalierter Abkühlung (`cooled`) und Überhitzungs-Sperre (`overheated()`).
- [x] `ToolThermal` in `WeldDeck` über genau einen zentralen Kühlpfad integriert inkl. klarer Visor-Warnung (`FeedstockNotice::Overheated`) beim Überhitzen.
- [x] Atomic Unit-Tests für Hitzeaufbau, Mk.I/Mk.II/Mk.III-Kühlung und Überhitzungs-Reset ergänzt.

### Phase 4 – Crafting-Katalog (`AssemblyBench`) & End-to-End-Verifikation
- [x] `TOOLS_SHOP` in `crates/client/src/menu/assembly_bench/catalog.rs` um `ArcCapacitor` (Mk.II, Rezept `58`) und `PlasmaManifold` (Mk.III, Rezept `59`) erweitert (Präzisions-Tools & Upgrades bleiben sauber an der `AssemblyBench`-Werkbank statt im Feld-Glass-Slate).
- [x] Gezielte Test-Suites in `voxel_prism` (`6/6`), `world::survivor` (`3/3`), `client::tool_belt` (`24/24`), `client::menu::assembly_bench` (`2/2`) und `client::holo_slate` (`6/6`) bestanden.
- [x] Zeilenlimit (`< 300` Zeilen) und Pure-OOP-Regeln auf allen 17 geänderten/neuen Dateien verifiziert.
