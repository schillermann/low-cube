# Display-, Vollbild-, HUD- & Typografie-Audit

Umfassende Analyse aller strukturellen Grundprobleme und konkreten Bugs rund um Fenstergröße, Vollbild, DPI-Skalierung, Ultrawide (`3440 × 1440`), Menüs, Raketen-HUD, SDF-Schriftrendering und Swapchain-Stabilität.

---

## Status-Überblick

### Bereits umgesetzt
- **Borderless-Vollbildmodus** mit `F11`, `Alt + Enter`, `ESC → SETTINGS → DISPLAY: WINDOWED / FULLSCREEN`, Persistenz in `display.toml` (`DisplayMode`, `FileDisplay`) und CLI-Flags (`--fullscreen` / `--windowed`) in `crates/client/src/surface/display_mode.rs` & `crates/client/src/session/mod.rs`.
- **Ultrawide-Proportionen für 2D-Menüs** über `AspectCanvas` (`crates/client/src/menu/widget.rs`), inkl. synchronisierter Cursor-Rückprojektion in `EscapeMenu`.
- **Ultrawide-Korrektur** für `ShortcutDockHud`, `ProximityChatModal`, `SolarChartModal` (Klicks, Panning, Titel) und `CargoPodModal` (Klicks).

### Offene Grundprobleme & Bugs (14 Punkte)

| # | Kategorie | Kurzbeschreibung | Schweregrad |
|---|-----------|------------------|-------------|
| 1 | Typografie | 40 % horizontale Quetschung im gesamten Raketen-HUD (`PixelStamp` × `ux`) | **Hoch** |
| 2 | Typografie / Shader | SDF-Aliasing-Kollaps unter ~12 px (keine Mipmaps, Spread `0.06`, harter `aa`-Clamp, kein HUD-Halo) | **Hoch** |
| 3 | Rendering | Alpha-Blending von UI/SDF-Schriften im Gamma-Raum (Non-sRGB Swapchain) | **Mittel** |
| 4 | Architektur / DPI | Kein `ViewportMetrics` (`width_px`, `height_px`, `scale_factor`) & keine Mindest-Schriftgröße | **Hoch** |
| 5 | Performance | `TrueTypeSdfAtlas` parst die komplette TTF-Datei **5× pro Buchstabe und Frame** | **Hoch** |
| 6 | Swapchain / Fenster | Swapchain- vs. Depth-Desync bei `Outdated`/`Lost`, Minimieren (`0 × 0`) & fehlendes `ScaleFactorChanged` | **Hoch (Crash-Risiko)** |
| 7 | Fenster / Vollbild | Fehlendes `WindowEvent::Focused(false)` bei Alt+Tab → hängende Tasten (`W`, `Alt`, Schub) | **Hoch** |
| 8 | Menü-Layout | Harter Überlauf im `KEYBINDINGS`-Menü (27 Aktionen in 19-Slot-Layout → Buttons fallen aus dem Bild) | **Hoch** |
| 9 | Menü-Layout | Kein Text-Clipping / Auto-Fit in Buttons (`ScreenBounds::emit_button`) und Chat | **Mittel** |
| 10 | Typografie / Encoding | Nur ASCII `32..=126` → `ä ö ü ß Ä Ö Ü ° •` werden stillschweigend unsichtbar verschluckt | **Mittel** |
| 11 | HUD-Layout | Überlappungen & feste Box-Clamps im HUD (`Avionics` vs. `[H]elp`, `FlipBurn` vs. `Beacon`, 2. Kamerareihe, 4:3) | **Mittel** |
| 12 | Polaroid / Log-Sheet | `SquareScreenTarget` löscht `glow` → SDF-Text auf Polaroids & Flight-Log-Sheets rendert als **Vollrechtecke**, plus festes `9/16` | **Hoch (Defekt)** |
| 13 | Gameplay-Overlays | Fußgänger-Fadenkreuz (`ScreenPoint::emit_crosshair`) & High-G-/Blackout-Vignette auf 21:9 oval/gestreckt | **Niedrig** |
| 14 | Screenshots | Unkomprimierte `level 0`-PNGs (~20 MB pro 3440×1440-Screenshot) & 4:3-gequetschtes Polaroid-Mosaik | **Niedrig** |

---

## Detaillierte Analyse aller 14 Punkte

### 1. Typografie & SDF-Rendering

#### 1.1 40 % horizontale Schriftquetschung im gesamten Raketen-HUD
- **Fundstellen**:
  - `crates/client/src/menu/glyph.rs` (`ADVANCE_SCALE = 6.2`, `GLYPH_WIDTH_SCALE = 6.51`, `GLYPH_HEIGHT_SCALE = 7.4`)
  - `crates/client/src/menu/orrery_hud/hud_pen.rs` (`emit_caption`)
  - `crates/client/src/menu/orrery_hud/avionics_panel.rs`, `compass_ring.rs`, `prograde_drift.rs`, `target_tag.rs`, `curved_arc.rs`, `burn_magnet.rs`, `lateral_slip.rs`, `touchdown_ghost.rs`, `wire_stage.rs`, `overlays.rs`, `caution.rs`
  - `crates/client/src/menu/viewfinder/mod.rs` (`emit_active_camera_badge`)
- **Ursache**:
  - Jede Glyphe in `TrueTypeSdfAtlas` ist quadratisch (`128 × 128`, `1.05 em × 1.05 em`).
  - Für ein unverzerrtes `1:1`-Pixelverhältnis (`quad_w_px == quad_h_px`) muss gelten:
    $$\text{cell\_w} = \text{cell\_h} \cdot \frac{7.40}{6.51} \cdot \text{ux} \approx 1.137 \cdot \text{cell\_h} \cdot \text{ux}$$
  - Während `SlabInk` (`crates/client/src/holo_slate/handheld.rs`, `cell_w == cell_h`) und `PixelStamp::caption` (bei 16:9 `0.0052 × 1.778 / 0.0086`) nahezu `1:1` treffen, übergeben alle HUD-Overlays ein schon vorkomprimiertes Verhältnis (`~0.67`, z. B. `(0.0036, 0.0054)`) und multiplizieren es **nochmals** mit `ux = 1 / aspect`.
  - Resultat: Seitenverhältnis **`0.59` bis `0.63`** (ca. 40 % zu schmal).
- **Auswirkung**:
  - *Rajdhani SemiBold* ist ohnehin schmal (`~0.50 em`). Bei `1280 × 720` schrumpft ein HUD-Zeichen auf ca. **4,2 × 8–9 px** (Striche von `M`, `8`, `B` verschmelzen). Erst bei `3440 × 1440` (`~8,5 × 17 px`) wird der Text lesbar, bleibt aber zu schmal.
- **Lösung**:
  - Eine metrische `1:1`-Fabrikmethode auf `PixelStamp` (z. B. `PixelStamp::metric(height_ndc, inv_aspect, color)`) einführen und `HudPen` / HUD-Panels darauf umstellen (inkl. Prüfung der Boxbreiten in `AvionicsPanelOverlay` und `ViewfinderHud`).

#### 1.2 SDF-Aliasing-Kollaps bei kleinen Größen + fehlender Kontrast-Halo im HUD
- **Fundstellen**:
  - `crates/engine/src/glyph_atlas/mod.rs` (`SDF_SPREAD = 0.06`, `CELL_DIM = 128`)
  - `crates/engine/src/wgpu_backend/targets.rs` (`font_tex`: `mip_level_count: 1`)
  - `crates/engine/src/wgsl/free_quad.wgsl` (Zeilen 83–124)
  - `crates/client/src/menu/glyph.rs` (`HaloInkTarget`)
- **Ursache**:
  1. `font_tex` hat keine Mipmaps (`mip_level_count: 1`). Bei 720p überspringt jeder Bildschirmpixel ~15 Atlas-Texel, sodass die 4-Tap-RGSS-Abtastung (`±0.375 * dx_uv`) über ganze Strichbreiten springt.
  2. `SDF_SPREAD = 0.06` verteilt den gesamten Distanzgradienten auf `±3 %` Zellbreite (`±3.8` Texel). Bei kleinen Texten läuft `aa = clamp(duv * (0.32 / 0.06), 0.003, 0.14)` sofort in den `0.14`-Clamp.
  3. `duv = max(length(dx_uv * ...), length(dy_uv * ...))` übernimmt die durch Punkt 1.1 überhöhte horizontale Ableitung auch für vertikale Kanten.
  4. Das Raketen-HUD nutzt `HaloInkTarget` nicht – leuchtend grüne 9-px-Schrift steht ohne dunklen Rand direkt über hellem Himmel/Planeten.
- **Lösung**:
  - `SDF_SPREAD` vergrößern (z. B. `0.12`–`0.16`) und/oder Mipmap-Kette für den SDF-Atlas erzeugen; `duv` geometrisch mitteln (`sqrt(dx² + dy²) * 0.707`) statt `max`; `HaloInkTarget` mit dezenter Kontur für das Raketen-HUD aktivieren.

#### 1.3 Gamma-Raum-Blending bei dünnen UI-/HUD-Schriften
- **Fundstellen**:
  - `crates/engine/src/wgpu_backend/mod.rs` (Zeile 80: `!f.is_srgb()`)
  - `crates/engine/src/wgpu_backend/pipelines.rs` (Zeilen 123–134: `alpha_blend`)
- **Ursache**:
  - Die Swapchain nutzt ein Non-sRGB-Format (`Bgra8Unorm`), während der 3D-Pass manuell am Ende per `pow(lin, 1/2.2)` encodiert. Das `OverlayHud` mischt `SrcAlpha / OneMinusSrcAlpha` direkt im Gamma-Raum.
  - Antialiasierte Kanten heller Schrift auf dunklem Weltraum-Hintergrund werden dadurch optisch zu dunkel/dünn.
- **Lösung**:
  - Entweder SDF-Alpha für helle Schrift leicht gamma-kompensieren (`pow(fill_a, 0.80)`) oder langfristig auf eine echte sRGB-Swapchain (mit korrektem Linear-Transfer für UI/3D) umstellen.

#### 1.4 Fehlende Umlaute & Sonderzeichen (`ä ö ü ß Ä Ö Ü ° •`)
- **Fundstellen**:
  - `crates/engine/src/glyph_atlas/mod.rs` (`FIRST_ASCII = 32`, `LAST_ASCII = 126` → nur 95 von 128 Slots belegt)
  - `crates/client/src/menu/portal/beacon.rs` (Zeile 82: `•` wird verschluckt)
  - `crates/client/src/menu/tests/chat_tests.rs` (Zeile 73: `"Glück auf!"` verliert `ü`)
  - `crates/client/src/menu/orrery_hud/compass_ring.rs` (Zeile 89: fehlendes `°`)
- **Ursache**:
  - `normalized_ascii` filtert alles außerhalb `32..=126` heraus (`slot_of` liefert `None`, `advance_of` rückt trotzdem `0.50 em` vor → sichtbare Lücke).
  - Der `16 × 8`-Atlas hat **33 ungenutzte Slots (`95..127`)** bei identischem VRAM-Verbrauch (`2 MB`).
- **Lösung**:
  - Slots `95..127` fest mit benötigten Latin-1-/HUD-Zeichen belegen (`ä ö ü ß Ä Ö Ü ° • × ± — … €` usw.), geprüft über `Rajdhani SemiBold`.

#### 1.5 Performance-Engpass: 5× `Face::parse` pro Buchstabe und Frame
- **Fundstellen**:
  - `crates/engine/src/glyph_atlas/mod.rs` (`parsed_face()` in `slot_of`, `advance_of`, `kerning_between`)
  - `crates/client/src/menu/glyph.rs` (`measure_width` + `emit_on_frame`)
- **Ursache**:
  - Jeder einzelne Aufruf von `slot_of`, `advance_of` und `kerning_between` parst die eingebettete TTF-Binärdatei komplett neu. Pro Zeichen entstehen 5 vollständige `ttf_parser::Face::parse`-Durchläufe in jedem Frame (ca. 1.000–3.000 Parses/Frame bei offenen Menüs oder HUD).
- **Lösung**:
  - Einmalige `OnceLock`-Metriktabelle (Slot-Mapping, `[f32; 128]`-Advances, `[[f32; 128]; 128]`-Kerning) in `TrueTypeSdfAtlas` → `O(1)`-Array-Lookup ohne Font-Parsing zur Laufzeit.

---

### 2. Fenster, Vollbild, DPI & Swapchain

#### 2.1 Kein `ViewportMetrics` (`width_px`, `height_px`, `scale_factor`) & keine Mindest-Schriftgröße
- **Fundstellen**:
  - `crates/client/src/surface/mod.rs` & `crates/client/src/menu/mod.rs` (`draw_layer(..., aspect: f32)`)
  - `crates/client/src/host_env.rs` (`LogicalSize::new(1280.0, 720.0)`)
- **Ursache**:
  - Es existieren 4 voneinander getrennte UI-Welten (16:9-NDC-Menüs, `inv_aspect`-HUDs, 3D-Perspektiv-Tablets, feste `240 × 160` / `480 × 270`-Monitore), aber kein zentrales `ViewportMetrics`-Objekt mit physischer Pixelhöhe und OS-`scale_factor`.
  - Weder Menüs noch HUD wissen, wie viele Pixel hoch das Fenster ist. Bei 720p können Schriften daher nicht auf eine lesbare Mindestgröße (z. B. `>= 13 px` Versalhöhe) angehoben werden; ein `UI SCALE`-Regler (`100 % / 125 % / 150 %`) fehlt ebenfalls.
- **Lösung**:
  - `ViewportMetrics { width_px, height_px, scale_factor, ui_scale }` als unveränderliches Value-Object durch `PlatformSurface` → `SessionModal::draw_layer` reichen; `PixelStamp` / HUD nutzen `min_cap_px` als Untergrenze und unterstützen einen persistierten `UI SCALE`-Toggle in `SETTINGS`.

#### 2.2 Swapchain- vs. Depth-Attachment-Desync & fehlendes `ScaleFactorChanged` / Minimieren
- **Fundstellen**:
  - `crates/client/src/surface/wgpu_surface.rs` (Zeilen 75–81 und 171–185)
  - `crates/client/src/session/mod.rs` (Zeilen 63–67 und 195)
- **Ursache**:
  1. Bei `get_current_texture() == Err(Outdated | Lost)` wird `self.surface.configure(..., &swap.config)` mit veralteter Größe aufgerufen, ohne `window.inner_size()` auszulesen und ohne `swap.stage.resize_targets(w, h)` nachzuziehen → drohender `wgpu`-Panic wegen abweichender `DepthAttachment`-Größe bei Vollbild-/Maximieren-Übergängen (besonders unter Wayland / DX12).
  2. Beim Minimieren (`width == 0 || height == 0`) bricht `render_frame` nicht frühzeitig ab, sondern läuft wiederholt in den Reconfigure-Zweig.
  3. `WindowEvent::ScaleFactorChanged` wird in `GameSession::handle_window_event` ignoriert.
- **Lösung**:
  - In `render_frame`: bei `size.width == 0 || size.height == 0` sofort zurückkehren; bei Abweichung `(swap.config.width, swap.config.height) != (size.width, size.height)` **vor** `get_current_texture()` sauber rekonfigurieren + `resize_targets` aufrufen; bei `Err(Outdated | Lost)` dasselbe mit aktueller `inner_size()`.
  - `WindowEvent::ScaleFactorChanged` in `GameSession` auswerten und `sync_viewport` + `mark_urgent` auslösen.

#### 2.3 Fehlendes `WindowEvent::Focused(false)` bei Alt+Tab (Stuck Keys & Cursor)
- **Fundstellen**:
  - `crates/client/src/session/mod.rs` (Zeilen 58–62)
  - `crates/client/src/session/overlay.rs` (`modifiers`, `controls.clear_triggers()`)
- **Ursache**:
  - Es wird nur `WindowEvent::Focused(true)` behandelt, nicht `WindowEvent::Focused(false)`.
  - Bei Alt+Tab aus dem Vollbild (oder Klick auf Zweitmonitor) gehen Key-Release-Events verloren: `alt_held` bleibt `true` (späteres `Enter` schaltet plötzlich Vollbild um!), Bewegungstasten (`W/A/S/D`) oder Haupttriebwerk bleiben dauerhaft gedrückt, und Cursor-Grab wird nicht aktiv gelöst.
- **Lösung**:
  - Auf `WindowEvent::Focused(false)`: `controls.clear_triggers()`, `ctrl`/`alt`-Modifier zurücksetzen, aktive Hand-Aktion lösen und Cursor freigeben.

---

### 3. UI- & HUD-Layouts

#### 3.1 Harter Überlauf im `KEYBINDINGS`-Menü (27 Aktionen im 19-Slot-Layout)
- **Fundstellen**:
  - `crates/client/src/menu/settings/mod.rs` (`ControlLayout::action_bounds`, Zeilen 62–90)
  - `crates/client/src/controls/bindings.rs` (`ControlAction::all()` mit 27 Einträgen `0..=26`)
- **Ursache**:
  - Spaltenaufteilung ist noch `0..8` / `8..16` / `16..27` (**11 Einträge** in Spalte 3) bei Schrittweite `0.155`:
    - `idx = 25` (`SIT`): `y = -0.830 .. -0.725` (ragt unter den Panelrahmen `-0.81`).
    - `idx = 26` (`EPSTEIN OVERDRIVE`): `y = -0.985 .. -0.880` (kollidiert mit `RESET KEYS` / `BACK` bei `-0.95 .. -0.84` und `VersionStamp` bei `-0.976`).
- **Lösung**:
  - Gleichmäßige 3×9-Verteilung (9 Zeilen pro Spalte mit kompakterem Zeilenabstand, z. B. Schritt `0.155` → `0.150` / Höhe `0.105` → `0.095` oder 9 Slots von `y = 0.69` bis `-0.76`) – oder blätterbare Seiten / Kategorie-Tabs, sodass alle 27+ Aktionen sicher innerhalb `-0.81 .. 0.81` liegen.

#### 3.2 Kein Text-Clipping / Auto-Fit in Buttons & Chat
- **Fundstellen**:
  - `crates/client/src/menu/widget.rs` (`ScreenBounds::emit_button`, `emit_swatch`, `emit_gauge`)
  - `crates/client/src/menu/studio/layout.rs` (schmale `0.22`-Buttons)
  - `crates/client/src/menu/chat_modal.rs` (`DRAFT_CHAR_CAP = 64`)
- **Ursache**:
  - `emit_button` skaliert Text nicht herunter, wenn `measure_width(label)` die Buttonbreite (`max_x - min_x - padding`) überschreitet.
- **Lösung**:
  - `PixelStamp::fit_width(text, max_width)` einführen: misst die Textbreite und skaliert `(cell_w, cell_h)` proportional herunter, falls `total_w > max_width`. So läuft kein Button-Label jemals aus seinem Rahmen.

#### 3.3 HUD-Kollisionen & feste Clamps über Seitenverhältnisse
- **Fundstellen**:
  - `crates/client/src/menu/orrery_hud/avionics_panel.rs` (Zeile 127: `y0 = -0.920`, `.max(0.42)`) vs. `crates/client/src/menu/shortcut_dock.rs` (`y ≈ -0.976 .. -0.912`)
  - `crates/client/src/menu/orrery_hud/overlays.rs` (`FlipBurnOverlay`: `y = 0.758 .. 0.834`) vs. `crates/client/src/menu/portal/beacon.rs` (`PunchBeacon`: `y = 0.80 .. 0.96`)
  - `crates/client/src/menu/viewfinder/strip.rs` (`PreviewStripLayout`: 2. Reihe `y = 0.724 .. 0.820`) vs. `FlipBurnOverlay` / `MasterCautionOverlay` (`y = 0.590 .. 0.730`)
  - `crates/client/src/menu/orrery_hud/wire_ship.rs` (Zeile 158: `.min(-0.560)`)
- **Ursache**:
  - Unabhängige fest codierte NDC-Koordinaten ohne gemeinsame HUD-Zonen (Top-Banner-Stack, Bottom-Right-Margin für `[H]elp`, effektive Box-Skalierung bei schmalen Fenstern).
- **Lösung**:
  - `AvionicsPanelOverlay` leicht nach oben rücken (z. B. `y0 = -0.885`), Top-Banner vertikal sauber staffeln (`Beacon` > `FlipBurn` > `MasterCaution`), und in `AvionicsPanelOverlay` / `WireframeShipCard` den inneren Maßstab aus der tatsächlich geklemmten Boxbreite ableiten.

---

### 4. Polaroid, Flight-Log-Sheet & Gameplay-Overlays

#### 4.1 `SquareScreenTarget` zerstört SDF-Text auf Polaroids & Flight-Log-Sheets + festes `9/16`
- **Fundstellen**:
  - `crates/client/src/photo_plate/exposure.rs` (Zeilen 15–24, 121 und 259)
- **Ursache**:
  - `SquareScreenTarget::push_quad` erzeugt beim Skalieren **`Quad::new(...)`** statt **`Quad::glowing(..., glow)`** – damit wird der negative SDF-Glyphen-Code (`glow <= -16.0`) auf `0.0` überschrieben!
  - Jeder Buchstabe auf dem Polaroid-Overlay (`"SAVED: SCREENSHOT ..."`) und auf dem `IncidentSheet` (`FLIGHT LOG`-Bericht) wird dadurch als massives einfarbiges Rechteck statt als Schrift gerendert.
  - Zusätzlich ist `x_scale: 9.0 / 16.0` (Zeile 121) und `cell_w = cell_h * (9.0 / 16.0)` für den Selbstauslöser-Countdown (Zeile 259) fest verdrahtet → auf `3440 × 1440` um 34 % gestreckt.
- **Lösung**:
  - `quad.radiate(|glow| ...)` erhalten (`Quad::glowing(..., glow)`) und `aspect` an `emit_polaroid` / `emit_centered` übergeben (`x_scale = 1.0 / aspect`).

#### 4.2 Fußgänger-Fadenkreuz & High-G-/Blackout-Vignette ohne Seitenverhältnis-Korrektur
- **Fundstellen**:
  - `crates/client/src/menu/widget.rs` (`ScreenPoint::emit_crosshair`)
  - `crates/client/src/posture/vital.rs` (`VitalStrain::emit_vignette`)
  - `crates/client/src/posture/high_g.rs` (`HighGStrain::emit_tunnel_vision`)
- **Ursache**:
  - Zeichnen in reinem NDC ohne `aspect` → auf `3440 × 1440` ist das Fußgänger-Fadenkreuz 34 % breiter als hoch, und der High-G-/Blackout-Tunnelblick ist ein liegendes Oval statt eines Kreises (beim Oval kann bei extremen Breiten außerdem der Radius-Gradient ungleichmäßig wirken).
- **Lösung**:
  - `aspect` weiterreichen, sodass Fadenkreuz-Schenkel symmetrisch und Tunnelblick-Ringe kreisrund bleiben (mit `outer_r` groß genug, um die 21:9-Ecken sicher abzudecken).

#### 4.3 Unkomprimierte ~20-MB-Screenshots & 4:3-Polaroid-Mosaik
- **Fundstellen**:
  - `crates/client/src/photo_plate/mod.rs` (`MOSAIC_COLS = 20`, `MOSAIC_ROWS = 15`, `encode_png`)
- **Ursache**:
  - `encode_png` schreibt rohe, unkomprimierte Stored-Deflate-Blöcke (`3440 × 1440 × 4 B ≈ 19,8 MB` pro Datei).
  - `sample_mosaic` tastet ein `21:9`-Bild starr auf ein `4:3`-Raster ab.
- **Lösung**:
  - Optionales Center-Crop für das 4:3-Polaroid-Mosaik (oder dynamisches Seitenverhältnis) und bei Bedarf Deflate-Kompression für PNGs.

---

## Geprüft & unauffällig (kein Handlungsbedarf)

Folgende Bereiche wurden im Zuge der Tiefenprüfung verifiziert und funktionieren auf `3440 × 1440` und High-Refresh-Monitoren bereits korrekt:

- **3D-Kamera-FOV (`crates/client/src/lens.rs`)**: `PerspectiveLens::human_eye()` nutzt `65°` vertikales FOV (`Hor+`). Auf `3440 × 1440` ergibt das natürliche `113,1°` horizontales Sichtfeld ohne vertikales Beschneiden.
- **3D-Maussteuerung (`MouseLook`)**: Nutzt auflösungsunabhängige `DeviceEvent::MouseMotion`-Deltas.
- **Cursor-Normalisierung (`WgpuPlatformSurface::normalize_cursor`)**: Teilt physische `CursorMoved`-Koordinaten durch physische `window.inner_size()` (HiDPI-konsistent).
- **High-Refresh-Pacing (`crates/client/src/session/pulse/cadence.rs`)**: `MIN_FRAME_PERIOD = 4.167 ms` (`240 Hz`) + `PresentMode::Fifo` skaliert sauber auf 60/120/144/165/240 Hz-Monitoren (kein harter 60-FPS-Cap im Gameplay).
- **Dynamic-Quad-Stream-Kapazität (`crates/engine/src/wgpu_backend/frame_belt.rs`)**: `STREAM_FREE_CAP = 16_384` Quads pro Frame reicht selbst bei dichtesten Menüs und HUDs problemlos aus.

---

## Ziel-Architektur (Pure OOP / Elegant Objects)

Statt Symptome an 25 Aufrufern einzeln zu patchen, werden alle 14 Fehlerklassen durch **fünf unveränderliche Kern-Abstraktionen und Decorators** strukturell unmöglich gemacht:

### 1. `DisplayFrame` statt nacktem `aspect: f32` (`crates/client/src/surface/viewport.rs`)
- Unveränderliches Value-Object (`4` Felder: `width_px: u32`, `height_px: u32`, `scale_factor: f32`, `ui_scale: f32`).
- Kapselt physische Auflösung, OS-DPI-Faktor und benutzerdefinierten `UI SCALE` (`100 % / 125 % / 150 %`, persistiert in `display.toml`).
- Liefert:
  - `aspect()` / `inv_aspect()` (aus physischen Dimensionen)
  - `min_ndc_height_for_cap_px(min_cap_dp: f32)` (garantiert lesbare Mindest-Buchstabenhöhe bei 720p & HiDPI)
  - `aspect_canvas()` (einzige Wahrheitsquelle für 16:9-Menü-Projektion *und* Cursor-Rückprojektion)

### 2. Typografie-Decorator-Kette mit **einem** Größenparameter (`crates/engine/src/glyph_atlas/` & `crates/client/src/menu/glyph.rs`)
- **Statische `OnceLock`-Metriktabelle (`CachedGlyphMetrics`)** in `TrueTypeSdfAtlas`:
  - 128 Slots: ASCII `32..=126` (Slots `0..94`) + 33 erweiterte Zeichen (`ä ö ü ß Ä Ö Ü ° • × ± — … € © § µ Ω Δ π` usw. in Slots `95..127`).
  - `O(1)`-Array-Lookup für `slot_of`, `advance_of`, `kerning_between` → **0 `Face::parse`-Aufrufe pro Frame**.
- **GPU-SDF-Qualität (`crates/engine/src/glyph_atlas/mod.rs`, `targets.rs`, `free_quad.wgsl`)**:
  - `SDF_SPREAD` von `0.06` → `0.14` (glatter, hochauflösender Distanzgradient ohne Clamp-Kollaps).
  - Pre-generierte Mipmap-Kette auf `glyph_sdf_atlas_2048x1024` (eliminiert Texel-Überspringen bei kleinen Größen).
  - Isotrope Ableitung `duv = sqrt(0.5 * (dx² + dy²))` + leichte Gamma-Alpha-Kompensation in `free_quad.wgsl`.
- **1:1-metrische `PixelStamp`-Fabriken & Decorators**:
  - `PixelStamp::metric(cell_h, inv_aspect, color)`: berechnet `cell_w = cell_h * (7.40 / 6.51) * inv_aspect` automatisch → **40 %-Quetschung strukturell ausgeschlossen**.
  - `PixelStamp::legible_hud(cell_h, frame, color)`: erzwingt Mindest-Pixelhöhe über `DisplayFrame` (`min_cap_dp * scale_factor * ui_scale`).
  - `PixelStamp::fitted_in(text, max_width)`: skaliert proportional herunter, sobald ein Text breiter als sein Button/Rahmen wäre.
  - `HaloInkTarget::hud(origin)`: einheitlicher dunkler Kontrast-Halo auch im Raketen-HUD.

### 3. Komponierbare Layout-Objekte (`crates/client/src/menu/layout.rs` & `settings/mod.rs`)
- **`ColumnGrid`**: teilt ein `ScreenBounds`-Panel selbstständig in gleichmäßige Spalten × Zeilen (`3 × 9` für alle 27 Keybindings, dynamisch sicher für künftige Aktionen).
- **`BannerStack`**: stapelt Top-HUD-Banner (`PunchBeacon`, `FlipBurnOverlay`, `MasterCautionOverlay`) ohne Überlappung.
- **Sichere HUD-Ecken**: `AvionicsPanelOverlay` über `[H]elp` (`y0 = -0.885`), box-geklemmte Innenskalierung in `AvionicsPanelOverlay` und `WireframeShipCard` für schmale Fenster (`4:3` / Split-Screen).

### 4. Selbstverwaltende GPU- & Geometrie-Invarianten
- **`SwapSurface`-Sync in `WgpuPlatformSurface::render_frame`**:
  - Sofortiger Rückzug bei minimiertem Fenster (`width == 0 || height == 0`).
  - Atomare Synchronisation von `SurfaceConfiguration` und `DepthAttachment` gegen `window.inner_size()` **vor** `get_current_texture()` und bei `Outdated`/`Lost`.
  - Behandlung von `WindowEvent::ScaleFactorChanged` und `WindowEvent::Focused(false)` (löscht gehaltene Tasten, Modifier, Hand-Aktionen und löst Cursor-Grab).
- **Tell-Don't-Ask `Quad::map_vertices`** (`crates/world/src/quad.rs`):
  - Transformiert nur die 4 Eckpunkte und bewahrt `normal`, `color`, `glow` und `holo` automatisch → `SquareScreenTarget` zerstört SDF-Schriften auf Polaroids und Flight-Log-Sheets nie wieder.

### 5. Aspekt-korrekte Overlays & Polaroids
- `PolaroidPrint` & `CameraExposure` nutzen echtes `aspect` statt `9.0 / 16.0` und bewahren `glow`.
- `ScreenPoint::emit_crosshair_for_aspect`, `VitalStrain::emit_vignette_for_aspect` & `HighGStrain::emit_tunnel_vision_for_aspect` bleiben auf `3440 × 1440` symmetrisch/kreisrund.
- `PhotoPlate::sample_mosaic` nutzt zentrierten 4:3-Ausschnitt statt gestreckter Quetschung.

---

## Umsetzungsplan & Fortschritt

- [x] **Phase 1 – Stabilität, Fokus & Defekt-Fixes**: `Quad::map_vertices`, `SquareScreenTarget` SDF-Fix + `aspect`, `SwapChainState`-Sync (`0×0`, `Outdated`, `ScaleFactorChanged`), `Focused(false)` Stuck-Key-Bereinigung, `ColumnSlots` (3×9) für alle 27 Keybindings.
- [x] **Phase 2 – Typografie & SDF-Engine**: `CachedAtlas<A>`-Decorator (`OnceLock`-`GlyphMetricTable`) in `KerningAtlas<CachedAtlas<TrueTypeSdfAtlas>>` + 128-Slot-Atlas (`ä ö ü ß Ä Ö Ü ° • × ± …`), `SDF_SPREAD = 0.12` + 5-Level-Mipmap-Kette (`SdfMipChain`) + isotropes `duv` & Gamma-Lift in `free_quad.wgsl`, `TextInk`-Contract + `FittedInk<I>`/`PivotScaleTarget<'a>`-Decorators + `PixelStamp::metric` + `HaloInkTarget::hud` im Raketen-HUD.
- [x] **Phase 3 – `DisplayFrame`, DPI, Mindestgröße & HUD-Layouts**: `DisplayFrame` (`width_px`, `height_px`, `scale_factor`, `ui_scale`, `reconciled_aspect`) + `DisplayProfile` / `DisplayDeck` + `DisplayChoice`-Decorator-Kette (`ArgumentDisplay<FileDisplay<WindowedChoice>>`) + `UI SCALE: 100% / 125% / 150%` in `SETTINGS` (`display.toml`), Mindest-HUD-Schriftgröße (`12 dp` Versalhöhe) bei 720p, `FittedInk`-Button-Auto-Fit (`emit_button`/`emit_swatch`/`emit_gauge`), kollisionsfreie HUD-Abstände (`Avionics`/`[H]elp`, `Beacon`/`FlipBurn`/`MasterCaution`) & geklemmte Innenskalierung für schmale Fenster.
- [x] **Phase 4 – Feinschliff, Yegor-Review & Verifikation**: Aspekt-korrektes Fadenkreuz (`emit_crosshair_for_aspect`), runde High-G-/Blackout-Vignette (`emit_vignette_for_aspect`/`emit_tunnel_vision_for_aspect`), zentrierter 4:3-Polaroid-Mosaik-Crop, strikt gekapselter `SwapChainState` (`SurfaceGrant`, keine `pub(super)`-Felder), I/O-freier `WgpuPlatformSurface`-Konstruktor, `ModifierKeys`-Value-Object, 101/101 grüne Unit-Tests (`world` + `engine` + `client`), 0 Compiler-Warnungen & strenge `<= 300`-Zeilen- / `<= 4`-Felder-Konformität.
- [ ] **Optional (Zukunft)**: Deflate-Kompression für PNG-Screenshots (`PhotoPlate::encode_png`) bei Bedarf nachrüsten.

