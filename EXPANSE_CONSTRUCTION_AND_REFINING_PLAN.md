# Expanse Construction, Refining & Hull-Repair Plan

## Zielbild & Design-Leitsatz

> **Null Star-Trek-Magie, aber auch null Factorio-Grind.**

Das Bau-, Schmelz-, Beschichtungs- und Reparatursystem wird vollständig auf authentische **Hard-Sci-Fi- / *The Expanse*-Technik** ausgerichtet:

1. **Zwei-Klassen-Bauen statt leuchtendem 3D-Hologramm-Zauber:**
   - **Natur- & einfache Baustoffe** (`TurfEarth`, `Sand`, `QuarriedStone`, `RawTimber`, `PlanedPlanks`) werden **direkt in der Hand gehalten** und mit einem Klick mechanisch gesetzt (ohne Sci-Fi-Laser).
   - **Konstruktions- & Raumfahrtblöcke** (`AlloyHull`, `TitaniumHull`, `CarbonSilicate`, Cockpit-Teile, Luken, Maschinen) werden in zwei Schritten gebaut: zuerst wird das **offene Metall-Skelett (Spantengerippe)** gesetzt, danach mit dem **Schweißgerät** blitzschnell vervollständigt.
2. **Ein System für Bau *und* Schaden/EVA-Reparatur:**
   - Beschädigte Raumschiff- oder Basisblöcke verschwinden nicht ins Nichts, sondern fallen auf ihr **Metall-Skelett** zurück (Form/Wedge bleibt erhalten) und werden mit `MagBoots` + Schweißgerät direkt im Feld oder Vakuum repariert – frisch geschweißt in blankem Metall (`SurfaceCoat::Bare`, *Rocinante*-Flicken-Look), bereit zur Neulackierung.
3. **4 klare Werft-Stationen (Erde & All nutzen dieselbe ISO-Hardware):**
   - `ArcFurnace` (Lichtbogen- & Vakuumschmelze) → raffiniert Roherze zu Raumfahrt-Feedstock.
   - `AssemblyBench` (Machine Shop / stationärer Metall-3D-Drucker & CNC) → fertigt Präzisionsbaugruppen & Multi-Tool-Aufsätze.
   - `ChromaSynth` (Hull Coat Unit) → synthetisiert 5 vakuumfeste Basis-Beschichtungskartuschen aus ungeschmolzenen Mineralien.
   - `SuitFoundry` → fertigt EVA-Anzug-Hardware (`MagBoots`, `EvaJetpack`, `GCompressionVest`).
4. **Pure-OOP- & Engine-Leitplanken (`AGENTS.md`):**
   - Polymorphe Zustandstypen statt `Option<T>` für halbgeborene Objektzustände.
   - Maximal 4 private Felder pro Objekt, keine Getter/Setter, keine `-er`/`-or`-Namen, kein `is_`-Präfix, keine generischen Decorator-Türme (`<= 3` intern), Dateien `<= 300` Zeilen, Fail-Fast.

---

## Checkliste

### Phase 1 — `ArcFurnace` (Lichtbogen- & Vakuumschmelze) & `ChromaSynth`-Feinschliff

#### 1.1 `ArcFurnace` interaktiv machen
- [x] Pure-OOP-Overlay `ArcFurnaceOverlay` in `crates/client/src/menu/arc_furnace/` anlegen (`mod.rs`, `catalog.rs`, `panel.rs`, `pulse.rs`, `rect.rs`, `state.rs`, `tests.rs`), analog zu `crates/client/src/menu/chroma_synth/`.
- [x] `ArcFurnaceOverlay` im `OverlayDeck` in `crates/client/src/launch.rs` registrieren und beim Klick mit leerer Hand auf `BlockMedium::ArcFurnace` öffnen.
- [x] Live-Umgebungsdruck-Erkennung im Ofen-UI anzeigen:
  - Erde / Atmosphäre: `CHAMBER: 1.00 ATM // TERRESTRIAL ALLOYS READY - VACUUM TITANIUM LOCKED`
  - Mond / Orbit / Vakuum: `VACUUM LOCK: 0.00 ATM // SPACE TITANIUM UNLOCKED`
- [x] Schmelz-Rezepte in der `ArcFurnace` bündeln (`crates/world/src/survivor/catalog/recipes.rs` & `crates/client/src/holo_slate/catalog.rs`):
  - [x] `AlloyHull` (`2× IronOre + 1× CopperOre -> 4× AlloyHull`) aus dem Glass Slate in die `ArcFurnace` verschieben.
  - [x] `CarbonSilicate` (`2× QuarriedStone + 1× CrustBlock -> 4× CarbonSilicate`, ohne `GoldOre`!) in die `ArcFurnace` verschieben.
  - [x] `TitaniumBillet` (`1× CrustBlock + 1× IronOre -> 2× TitaniumBillet`, streng `vacuum_smelt_recipe`) aus dem Glass Slate in die `ArcFurnace` verschieben.
- [x] `ArcFurnace` selbst bleibt als Einstiegsmaschine im Glass Slate (`C` → `MACHINES`) aus Roherz (`2× IronOre + 2× CopperOre`) baubar (kein Henne-Ei-Problem).
- [x] Physisches Schmelz-Feedback: kurzer 1–2 s Lichtbogen-Stoß (weiß-blauer Glüh-Impuls am Tiegel + elektrisches Lichtbogen-Brummen & Abkühl-Zischen in `crates/acoustics`).

#### 1.2 `ChromaSynth` auf *Expanse*-Standard bringen
- [x] `ChromaSynth`-Baukosten (`Rezept #53`) auf geschmolzenes Erd-Metall umstellen (`2× AlloyHull + 2× CopperOre`), sobald die `ArcFurnace` aktiv ist.
- [x] Pigment-Chemie bereinigen (`crates/client/src/menu/chroma_synth/catalog.rs` & `crates/world/src/survivor/catalog/recipes.rs`):
  - [x] `HazardYellow`: `GoldOre` entfernen → `1× IronOre + 1× QuarriedStone` (Ocker-Oxid).
  - [x] `Charcoal` (`Matte Black`): `1× CrustBlock + 1× ExcavatedEarth` (Basalt-/Kohlenstoff-Pigment statt `2× Erde`).
  - [x] `SignalRed` (`IronOre + Earth`), `HullBlue` (`CopperOre + Stone`) und `CeramicWhite` (`2× Stone`) beibehalten.
- [x] Optik von `crates/world/src/block/chroma_synth.rs` ent-neonifizieren:
  - [x] Aktiven `glow = 0.72` von den 5 Pigment-Sichtgläsern entfernen (matte, satte Pigmentfüllung + ISO-Farbband).
  - [x] Stattdessen kleine, scharfe Status-LEDs (Druck / Bereit) neben den Zylindern platzieren.
  - [x] Titel/Wording im Tablet auf `HULL COAT UNIT // CS-05` / Keramik-Polymer-Beschichtung vereinheitlichen.
- [x] Unit- & Integrationstests für `ArcFurnaceOverlay` (Atmosphäre sperrt `TitaniumBillet`, Vakuum schaltet es frei) und aktualisierte `ChromaSynth`-Rezepte ergänzen.

---

### Phase 2 — Zwei-Klassen-Bauen: Naturblöcke per Hand vs. Konstruktions-Skelett & Schweißen

#### 2.1 Datenmodell für Skelett / Bau- & Schadenszustand
- [x] Polymorphen Block-Strukturzustand in `crates/voxel_prism` definieren (z. B. `HullIntegrity`: `Frame`, `Damaged`, `Intact`), kompakt und abwärtskompatibel im Block-Stamp / `BrickDelta` / `WorldFact` / `CraftBlueprint` kodiert (ohne bestehende `SurfaceCoat`- und `WedgeHeading`-Bits zu brechen).
- [x] Material-Klassifikation direkt am `BlockMedium` kapseln (deklarative Methode ohne `is_`-Präfix, z. B. `BlockMedium::hand_placed()` vs. `BlockMedium::weld_assembled()`):
  - `hand_placed()`: `TurfEarth`, `Sand`, `QuarriedStone`, `RawTimber`, `PlanedPlanks`, `CrustRock` (direkt per Hand setzen).
  - `weld_assembled()`: `AlloyHull`, `TitaniumHull`, `CarbonSilicate`, Cockpit-/Raumschiff-Hardware, Türen, Maschinen.
- [x] WAL-Chronicle (`WorldFact`) und P2P-Replikation (`crates/sanctuary`) um Skelett-Setzen und Schweiß-Fortschritt erweitern (`WorldFact::FrameWelded` / `WorldFact::HullDamaged`).

#### 2.2 Naturblöcke direkt in der Hand halten & mechanisch setzen
- [x] Erste-Person-Handdarstellung für `hand_placed()`-Blöcke wieder aktivieren (Block physisch in der linken/aktiven Hand sichtbar).
- [x] Beim Zielen auf die Welt nur schlichte, nüchterne Kanten-Ausrichtlinien (Amber/Rot, Baulaser-Stil) statt blauem Sci-Fi-Hologramm anzeigen.
- [x] 1-Klick platziert den fertigen Block direkt mit passendem Material-Sound (Holz-Klopfen, Stein-Setzen, dumpfes Erd-Aufsetzen in `crates/acoustics`) – komplett ohne Laserstrahl.

#### 2.3 Konstruktions-Skelett (`Frame`) setzen & mit dem Schweißgerät vervollständigen
- [x] Skelett-Mesh-Generator in `crates/world/src/block/` erstellen (dünne, offene Gunmetal-Winkelträger + gelbe Montage-Clips, passend zur jeweiligen `MoldArchetype`-Geometrie: `FullCube`, `HullPlate`, `RampWedge`, `VerticalChamfer`, `FinPlate` usw., sowie `2×2×3`-Maschinen-Grundrahmen).
- [x] Platzieren eines `weld_assembled()`-Blocks setzt zunächst das **offene Metall-Skelett (`HullIntegrity::Frame`)** – reversibel abbaubar ohne Materialverlust.
- [x] Zwei-Hand-Bau-Flow über `AvatarGear` / `EvaAttire` etablieren:
  - **Linke Hand:** Bauteil / Skelett-Rahmen (Klick setzt das Skelett bzw. bei Naturblöcken den fertigen Block).
  - **Rechte Hand:** Eigenständiges ***The Expanse*-Schweißgerät (`WeldTorch`)** (kein Multi-Tool-Aufsatz!) mit klobigem Gunmetal-Griff, Doppel-Elektrodenbacken, Keramik-Schutzschild, Energiezelle & weiß-orangem Lichtbogen – Klick/Halten schweißt das anvisierte Skelett flüssig fertig.
- [x] Schnelles, befriedigendes Schweiß-Timing:
  - Hüllenblöcke: `0,25–0,40 s` (gedrückt halten und flüssig über mehrere Skelette ziehen).
  - Schwere `2×2×3`-Maschinen (`ArcFurnace`, `ChromaSynth`, `SuitFoundry`, `AssemblyBench`): `1,5–2,0 s` mechanisches Schließen & Verbolzen.
- [x] Materialverbrauch (z. B. `AlloyHull`, `TitaniumHull`, `CarbonSilicate`) erfolgt beim Verschweißen (`Frame` → `Intact`); ohne Material meldet das Visier klar das fehlende Feedstock (Fail-Fast).
- [x] Visuelles & akustisches Schweiß-Feedback:
  - `RisingBuildProjection` (`crates/client/src/multi_tool/build_projection.rs`) von kaltem Sci-Fi-Hologramm auf **heiß glühende orange-weiße Schweißnaht + Lichtbogen-Funken** umstellen.
  - Lichtbogen-Knistern + metallisches Mag-Clamp-*Klonk* in `crates/acoustics`.
- [x] Luftdichtheit / Kollision: Ein offenes `Frame` ist optisch durchsichtig und gilt nicht als luftdichte Hülle, blockiert aber bereits die exakte Einbauposition (saubere Vorplanung ganzer Räume & Raketen).

---

### Phase 3 — Einheitliches Hüllen-Schadens- & EVA-Reparatursystem

- [x] Schadens-Übergänge auf Raumschiffen (`VehicleAssembly`) und stationären Blöcken an dasselbe `HullIntegrity`-Modell anbinden:
  - `Intact` → `Damaged` (verbeulte/angesengte Platte mit sichtbarem Spantengerippe darunter).
  - `Damaged` → `Frame` (Beplankung weggerissen, nacktes Metall-Skelett bleibt mit exakter `MoldArchetype` & Ausrichtung stehen).
- [x] Erste realistische Schadensquellen integrieren (schrittweise aktivierbar):
  - [x] Zu harte Landungen / Kollisionen über Aufprall-Geschwindigkeitsschwelle beschädigen zuerst betroffene untere/äußere Blöcke.
  - [x] Atmosphären-Wiedereintritt / Überhitzung außerhalb des `CarbonSilicate`-Hitzeschilds erzeugt Hüllenschaden.
- [x] EVA-Reparatur mit dem Schweißgerät:
  - [x] Im Vakuum (mit `MagBoots` außen auf der Rakete) oder am Boden schweißt das eigenständige **`WeldTorch`** jeden `Damaged`- oder `Frame`-Block wieder auf `Intact` hoch (verbraucht anteilig Reparatur-Feedstock).
  - [x] Reparierte Blöcke verlieren ihre vorherige Lackschicht und starten als **blankes Metall (`SurfaceCoat::Bare`)** – sichtbare *Rocinante*-Reparaturflicken, bis sie mit der `COAT NOZZLE` neu beschichtet werden.
- [x] Offene `Frame`-Lücken auf der Raketenhülle im Cockpit-Status / Triptych als `HULL BREACH` / beschädigte Sektion anzeigen.
- [x] Headless-Regressionstest: Rakete erleidet Block-Schaden → Block wechselt auf `Frame` (behält `MoldArchetype`) → Avatar repariert im EVA-Modus mit `WeldTorch` → Block ist wieder `Intact` & `SurfaceCoat::Bare`.

---

### Phase 4 — Stationärer „Machine Shop“ (`AssemblyBench`) & Werft-Kran (`CantileverRig`)

#### 4.1 `AssemblyBench` als stationärer 3D-Metalldrucker & CNC (`MACHINE SHOP // FAB-01`)
- [x] `AssemblyBenchOverlay` in `crates/client/src/menu/assembly_bench/` erstellen und im `OverlayDeck` (`crates/client/src/launch.rs`) registrieren.
- [x] Komplexe Präzisions-Baugruppen aus dem Glass Slate in den stationären `Machine Shop` verschieben:
  - [x] Antriebe & Mechanik: `RocketNozzle`, `FusionTorch`, `LandingLeg`, `CockpitHatch`, `DockingRing`, `AirlockChamber`.
  - [x] Avionik & Optik: `FlightConsole`, `PhosphorConsole`, `RocketCamera`, `ArmoredViewport`, `WallDisplay`, `LaserBeacon`, `BlackBoxPod`.
  - [x] Werkzeuge & Aufsätze: eigenständiges `WeldTorch` (Expanse-Schweißgerät), `CarbideBore`, `PlasmaCutter`, `PigmentNozzle`.
- [x] Alle Machine-Shop-Rezepte nutzen geschmolzenes Feedstock (`AlloyHull` / `TitaniumBillet` / `CarbonSilicate`) + Elektronik (`GoldOre` / `CopperOre`) statt rohem Stein/Erz.
- [x] Glass Slate (`C`) auf seine echte *Expanse*-Hand-Terminal-Rolle fokussieren:
  - Grundblöcke (Holz, Stein, Erde), `CantileverRig` (Kran), Einstiegs-`ArcFurnace`, Skelett-Baupläne für Strukturblöcke (`AlloyHull`, `TitaniumHull`, `CarbonSilicate`) sowie Montage vorgefertigter Module aus dem Inventar.

#### 4.2 Werft-Kran (`CantileverRig`) als echte Tycho-Dock-Baustation
- [x] Blueprint-Bau am Kran (`EARTH STARTER`, `UNN VANGUARD`, `UNN ASCENT POD`, `MCRN DART`) auf Werft-Logik umstellen:
  - [x] Option 1: Kran hängt zunächst das komplette **Metall-Skelett** des Blueprints auf → Spieler schweißt Sektionen von Hand **oder** startet am Kran-Terminal den automatischen **Kran-Schweißarm** (zieht Layer für Layer von unten nach oben mit sichtbarem Lichtbogen hoch).
  - [x] Strikte Materialprüfung gegen Spieler-Inventar / nahe `CargoPod` **ohne Ausnahme** (kein Sandbox-Bypass – Kran und Kran-Blueprints erfordern immer echte Ressourcen).
- [x] Kran + `ChromaSynth`-Kopplung:
  - [x] Wenn eine `ChromaSynth` in Werft-Reichweite neben dem `CantileverRig` steht, bietet ihr Tablet ein **Ganzrumpf-Livery-Menü** (*Bare Alloy*, *UNN Ceramic*, *MCRN Stealth*, *Belter Hazard*) für die gedockte Rakete.
  - [x] Berechnet den exakten `ml`-Verbrauch der 5 Basis-Kartuschen und sprüht die Grundierung in einem vertikalen Sweep über die gedockte Hülle (Details & Ausbesserungen bleiben bei der `COAT NOZZLE`).

---

### Phase 5 — Diegetik, Akustik & Qualitäts-Abschluss

- [x] Diegetische Welt-Displays (`DigitalCanvas` aus `crates/client/src/session/display/digital_screen.rs`) auf den Frontkonsolen von `ArcFurnace`, `ChromaSynth` und `AssemblyBench` montieren (Live-Anzeige von Druck/Atmosphäre, aktivem Rezept und Status).
- [x] Akustik-Palette (`crates/acoustics`) vervollständigen:
  - [x] Holz-/Stein-/Erd-Handplatzierung (trocken, mechanisch, kein Sci-Fi-Ton).
  - [x] Schweiß-Lichtbogen (Knistern + Mag-Clamp-*Klonk* bei Fertigstellung).
  - [x] `ArcFurnace`-Lichtbogen-Schmelzstoß & `ChromaSynth`-Pneumatik-Zischen beim Kartuschen-Auswurf.
- [x] Abschluss-Verifikation nach jeder Phase:
  - [x] Gezielte Offline-Unit- & Headless-Tests (`cargo test -p voxel_prism`, `world`, `shipyard`, `sanctuary`, `client`).
  - [x] WAL- & P2P-Multiplayer-Roundtrip für `HullIntegrity` (`Frame` / `Damaged` / `Intact`) und alle neuen Maschinen-Aktionen.
  - [x] Zeilenlimit (`wc -l <= 300`) und Pure-OOP-Self-Check für alle geänderten und neuen Dateien.

---

## Technische Anker (für direkten Einstieg in der nächsten Session)

- **Abwärtskompatibles Bit-Packing für `HullIntegrity` (0 Byte Overhead):**
  - `RawAtom::stamp()` (`crates/voxel_prism/src/brick/atom.rs`) packt `stamp[1]` aktuell als `(SurfaceCoat::code() << 2) | (WedgeHeading::code() & 0x03)`.
  - Da `SurfaceCoat` nur `0..=15` (4 Bit: Bits `2..=5`) nutzt, sind **Bits `6..=7` von `stamp[1]` komplett frei**:
    - `00` = `HullIntegrity::Intact` (100 % abwärtskompatibel zu allen bestehenden `chronicle.wal`-Dateien und Blueprints)
    - `01` = `HullIntegrity::Frame` (offenes Metall-Skelett)
    - `10` = `HullIntegrity::Damaged` (beschädigte Platte mit sichtbarem Skelett)
  - `AtomFinish` (`crates/voxel_prism/src/brick/atom.rs`) hat derzeit 2 Felder (`sod`, `coat`) → mit `integrity: HullIntegrity` weiterhin `<= 4` Felder.
  - `SurfaceCoat::from_packed(packed)` (`crates/voxel_prism/src/coat.rs`) auf `(packed >> 2) & 0x0F` maskieren.
- **Bestehende Schlüsseldateien & Rezept-IDs:**
  - Rezepte: `crates/world/src/survivor/catalog/recipes.rs` (`#14` `CarbonSilicate`, `#19` `ArcFurnace`, `#20` `AssemblyBench`, `#37..=42` Pigmente, `#51` `AlloyHull`, `#53` `ChromaSynth`, `#103` `TitaniumBillet` Vakuum-Schmelze).
  - Glass-Slate-Katalog: `crates/client/src/holo_slate/catalog.rs`.
  - Overlay-Referenzmuster: `crates/client/src/menu/chroma_synth/` + Registrierung in `crates/client/src/launch.rs` (`OverlayDeck`).
  - Vakuum-Prüfung: `RelicCatalog::vacuum_smelt_recipe` (`crates/world/src/survivor/catalog/mod.rs`, genutzt in `crates/sanctuary/src/cohort/mod.rs`).
  - Bau-Projektion & Multi-Tool: `crates/client/src/multi_tool/build_projection.rs`, `crates/client/src/multi_tool/coat_action.rs`.
  - Test-Welt: `worlds/tes_world/chronicle.wal` (`EARTH STARTER` bei `(6.25, 21.25)`, `ChromaSynth` bei `(-16.25, -4.75)`).
- **Festgelegte Design-Entscheidungen:**
  1. **Eigenständiges *The Expanse*-Schweißgerät (`WeldTorch`):** Kein Multi-Tool-Aufsatz, sondern ein separates, authentisches EVA-Lichtbogen-Schweißgerät als eigenes `HeldRelic` in der Hand.
  2. **Kran & Blueprints ohne Ausnahme ressourcenpflichtig:** Sowohl der `CantileverRig`-Kran als auch sämtliche Kran-Blueprints benötigen zwingend echte Materialien (kein Sandbox-Bypass).

