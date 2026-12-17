# Nose-Cam HUD & Triebwerks-Telemetrie – Konzept & Arbeitsplan

Referenz-Mockup: [`nose_cam_hud_variants.jpg`](./nose_cam_hud_variants.jpg) (**Variante 3: Triebwerks-Telemetrie & Schubbalken**)

---

## 1. Zielbild & Grundprinzip

**Oberstes UX-Prinzip: Kein Astronauten-Studium nötig!**
Jeder Spieler soll die Anzeigen in unter 1 Sekunde intuitiv verstehen – wie im Auto oder einem zugänglichen Sci-Fi-Cockpit, **ohne Raumfahrt-Jargon** (kein `PROGRADE`/`RETROGRADE`-Vorwissen, kein `PRESS NOM`, kein `Δv`-Raten). Klare Formen, Ampel-Farben (Grün = passt, Gelb = vorbereiten, Orange/Rot = handeln) und direkte Handlungs-Hinweise stehen über Fachbegriffen.

Das aktuelle Raketen-Widget unten links in der Nose Cam enthält einen großen grünen `STEER`-Pfeil, der den Spieler visuell ablenkt und in der Nose Cam keinen praktischen Nutzen hat. Stattdessen soll das Nose-Cam-HUD drei konkrete Fragen des Spielers **auf einen Blick** beantworten:

1. **Triebwerke & Schub:** Welche Düsen feuern gerade – und gebe ich **100 % Vollgas**?
2. **Geschwindigkeit:** Wie schnell fliege ich gerade (immer am selben Platz, klar lesbar)?
3. **Kurs & Bremsen:** **Wohin** muss ich lenken, um das Ziel (z. B. den Mond) zu treffen – und **wann muss ich umdrehen & bremsen**?

---

## 2. Ist-Zustand im Codebase

Bereits vorhandene Bausteine in `crates/client/src/menu/orrery_hud/` und `crates/world/src/relief/`:

- **Raketen-Schema unten links:**
  - `crates/client/src/menu/orrery_hud/wire_ship.rs` (`WireframeShipCard`, `ThrusterStationsLayer`, `ExhaustPlumesLayer`, `SteerVectorLayer`)
  - `crates/client/src/menu/orrery_hud/holo_hull.rs` (`AttitudeSpine`, `HoloHullLayer`, `FrontAttitudeArc`)
  - `crates/client/src/menu/orrery_hud/wire_stage.rs` (`SchematicStage`, `emit_jet`, `emit_steer_cue`)
  - `crates/world/src/relief/craft_entity/blueprint/wireframe.rs` (`HullWireframe`, `SteerCue`)
- **Nose-Cam Flugführung:**
  - `crates/client/src/menu/orrery_hud/hull_channels.rs` (`NoseFlightHud`, `ShipOpticHud`)
  - `crates/client/src/menu/orrery_hud/prograde_drift.rs` (`ProgradeDriftOverlay` – Prograde/Retrograde + `M/S`-Label am Drift-Marker)
  - `crates/client/src/menu/orrery_hud/burn_magnet.rs` (`BurnMagnetOverlay` – Newtonscher `BURN`-Diamant + Tether)
  - `crates/client/src/menu/orrery_hud/course_alignment.rs` (`CourseAlignmentOverlay` – `ON COURSE` / `OFF COURSE` mit Gradzahl)
  - `crates/client/src/menu/orrery_hud/standoff.rs` (`BoresightTape` – Distanz- & Annäherungsraten-Tape rechts neben dem Fadenkreuz)

---

## 3. Konzept im Detail

### A. Raketen-Schema & Triebwerks-Telemetrie (unten links – Variante 3)

1. **`STEER`-Pfeil entfernen:**
   - `SteerVectorLayer` und `emit_steer_cue` komplett entfernen.
   - Rumpf-Hologramm (`HoloHullLayer`) und Achsen/Äquator-Ring abdunkeln bzw. reduzieren, damit aktive Düsen und Abgasstrahlen klar im Vordergrund stehen.
2. **Sichtbare Düsen-Zündung:**
   - Kräftigere, längere Abgasfahnen für Hauptglocke (`BellAmber`), Fusionstriebwerk (`FusionBlue`) und RCS-Vernier (`VernierCyan`) mit hellem Zündkern an der Düsenmündung.
   - Aktive Düsen klar vom Ruhezustand absetzen (z. B. markante Füllung + optional kurzes Nachglühen / Cooldown-Feedback).
3. **Schub-Balken (`THRUST` 0–100 %) & `RCS`-Anzeige:**
   - Ein klarer vertikaler Balken direkt neben dem Raketen-Schema (wie eine Tacho-/Gaspedal-Anzeige):
     - Bei **100 % Schub** deutliche visuelle Bestätigung (voller Balken + leuchtende Endkappe + `MAX` / `100%`, sofort aus dem Augenwinkel erkennbar).
     - Bei `0 %` schlicht leer / `0%` (kein kryptisches `PRESS NOM` o. Ä.).
   - Kompakter zweiter Balken für Steuerdüsen (`RCS` in Cyan), der sichtbar ausschlägt, sobald seitliche Düsen arbeiten.
4. **Feste Geschwindigkeitsanzeige (`SPEED`):**
   - Permanenter, ruhig platzierter Geschwindigkeitswert direkt im Telemetrie-Block unten links (z. B. `SPEED 142 M/S` bzw. ab `1000 M/S` automatisch `1.4 KM/S`), damit man nicht nach einem wandernden Marker suchen muss.

### B. Intuitive Kurs- & Winkel-Hilfe zum Ziel (z. B. Mond)

Statt den Spieler im Kopf Vektoren verrechnen zu lassen, zeigt das HUD **einen einzigen klaren Ziel-Punkt („Nase hierhin ausrichten“)**:

1. **Direkte Lenk-Führung vom Fadenkreuz zum optimalen Kurs:**
   - Eine dezente Führungslinie bzw. ein klarer Pfeil am Kompassring zeigt immer den kürzesten Weg zum idealen Anflug-Winkel (inkl. automatischer Vorhalte-Korrektur für seitlichen Drift – der Spieler muss nicht wissen, *warum* der Punkt leicht neben dem Mond liegt, sondern nur die Nase drauflegen).
   - Liegt die ideale Richtung außerhalb des Sichtfelds, führt ein deutlicher Rand-Pfeil (Chevron + Gradzahl, z. B. `42°`) direkt in die richtige Drehrichtung.
2. **Ampel-Feedback beim Einrasten:**
   - **Weit weg vom Kurs (Gelb/Amber):** Klarer Richtungs-Pfeil zeigt, wohin man drehen muss.
   - **Im Ziel-Korridor (Grün):** Fadenkreuz & Zielpunkt rasten sichtbar grün ein (`ON TARGET`) → der Spieler weiß sofort: „Jetzt einfach Gas geben!“

### C. Verständliche Bremspunkt-Anzeige („Wann umdrehen & bremsen?“)

Die Physik dahinter bleibt exakt (reale Schiffsbeschleunigung $a_{\max} = F_{\max} / m$ aus `VehicleAssembly`), aber die **Darstellung bleibt wie ein einfacher Brems-Assistent im Auto** – ohne Begriffe wie „Retrograde“ vorauszusetzen:

- **Physikalische Grundlage (unsichtbar im Hintergrund):**
  - Annäherungsgeschwindigkeit zum Ziel $v_{\text{close}} > 0$, Restdistanz $d_{\text{rem}}$ bis Ziel-/Orbit-Abstand.
  - Bremsweg inkl. Sicherheitsreserve ($k \approx 1.20$):
    $$d_{\text{brake}} = k \cdot \frac{v_{\text{close}}^2}{2 \cdot a_{\max}}, \qquad t_{\text{brake}} = \frac{d_{\text{rem}} - d_{\text{brake}}}{v_{\text{close}}}$$

- **3 selbsterklärende Phasen (Ampel-Logik):**
  1. **Noch Zeit (`BRAKE IN 48S` – ruhig / Cyan-Weiß):**
     - Schlichter Countdown + gut sichtbare **Brems-Linie** auf der Distanz-Skala (`BoresightTape`), auf die der eigene Positions-Pfeil zuläuft. Man *sieht* sofort, wie viel Puffer noch bleibt.
  2. **Umdrehen vorbereiten (`TURN TO BRAKE · 12S` – Gelb/Amber):**
     - Rechtzeitig vor dem Bremspunkt (z. B. ab $t_{\text{brake}} \le 15\text{ s}$) wechselt die Führungs-Markierung automatisch in die Brems-Richtung und ein Pfeil führt die Nase direkt herum – der Spieler folgt einfach dem Pfeil, ohne wissen zu müssen, was „Retrograde“ ist.
  3. **Jetzt bremsen (`BRAKE NOW` – Orange/Rot, bei Vollbremsung Grün sobald Bremsleistung reicht):**
     - Sobald $d_{\text{rem}} \le d_{\text{brake}}$: klare Aufforderung `BRAKE NOW` + Ziel-Markierung am `THRUST`-Balken, damit man sofort sieht, ob der aktuelle Schub zum rechtzeitigen Abbremsen ausreicht.
     - Falls man zu schnell ist (`TOO FAST` / `MAX BRAKE`): deutliches rotes Warnsignal, dass 100 % Gegenschub nötig sind.

---

## 4. Architektur- & Pure-OOP-Leitplanken (für die Umsetzung)

Alle Änderungen folgen den Projektregeln (`AGENTS.md`):

- **Dekorator-Komposition statt Monolith:**
  - Unten links als fokussierte `ShipGlyph`-Dekoratoren (`HoloHullLayer`, `ThrusterStationsLayer`, `ExhaustPlumesLayer`, neuer `ThrustTelemetryLayer`).
  - Bremspunkt- und Winkel-Führung als fokussierte `OpticOverlay`-Dekoratoren in `NoseFlightHud` (z. B. `BrakeCueOverlay`, Erweiterung von `CourseAlignmentOverlay` / `BurnMagnetOverlay` / `BoresightTape`).
- **Kein `Option` für uninitialisierte Zustände:** Polymorphe States (z. B. `BrakePhase::Silent | Coasting | FlipReady | Braking | Overspeed`).
- **Max. 4 Felder pro Struct, max. 300 Zeilen pro Datei, keine Getter/Setter (`transfer_*` / Tell-Don't-Ask), keine `-er`-Namen.**
- **Datenfluss:**
  - Maximale Bremsbeschleunigung $a_{\max}$ und aktuelle normierte Schubwerte (`main_throttle`, `fusion_active`, `rcs_load`, `active_nozzles / total_nozzles`) einmalig beim Telemetry-Sampling in `helm_chart.rs` / `HullWireframe` kapseln und an das HUD übergeben.

---

## 5. Umsetzungs-Checkliste (Meilensteine)

- [x] **M1 – Raketen-Schema aufräumen:** `SteerVectorLayer` & `emit_steer_cue` entfernen, Rumpf abdunkeln, Düsen-Zündung & Abgasstrahlen kontrastreicher machen.
- [x] **M2 – Schub- & Geschwindigkeits-Telemetrie (unten links):** `THRUST`-Schubbalken (inkl. klarer `100%` / `MAX`-Bestätigung), `RCS`-Indikator und feste `SPEED`-Anzeige ergänzen – ohne Fachjargon.
- [x] **M3 – Intuitive Ziel-Führung:** Klare Lenk-Führung vom Fadenkreuz zum optimalen Kurs mit Ampel-Einrasten (`ON TARGET` in Grün).
- [x] **M4 – Verständlicher Brems-Assistent (`BrakePhase`):** Berechnung aus realer Schiffsbeschleunigung $a_{\max}$, sichtbare Brems-Linie im `BoresightTape` sowie 3 selbsterklärende Phasen (`BRAKE IN ...`, `TURN TO BRAKE`, `BRAKE NOW` / `TOO FAST`).
- [x] **M5 – Atomare Unit-Tests:** Tests in `crates/client/src/drive/wireframe_hud_tests/` und `orrery_route_tests.rs` für 100 %-Schub-Balken, fehlenden `STEER`-Pfeil, Geschwindigkeitsanzeige, Kurs-Führung und Brems-Phasen.
