# UNN LEO-01 Raumstation — EVA-Schwerelosigkeit & Erdorbit-Gravitation (Plan für morgen)

## Problemstellung

Wenn sich der Spieler im Raumanzug (EVA mit `eva_jetpack` + `mag_boots`) in der Nähe der neuen **UNN LEO-01 Raumstation** im niedrigen Erdorbit befindet (z. B. in `TES-WORLD` bei `[0.00, 196.00, -28.00]`, Station bei `[0.00, 192.00, 0.00]`), **fällt der Spieler nach unten Richtung Erde**, anstatt schwerelos neben der Station zu schweben.

---

## Ursache (Root Cause)

1. **Unterschied zwischen `BinaryPlanet` (`RadialWell`) und `HeliosphereWorld` (`CubicCrustPull<SphericalPull>`):**
   - In `BinaryPlanet` ([`crates/world/src/celestial/gravity.rs`](crates/world/src/celestial/gravity.rs)) fällt die Erdgravitation über `RadialWell` ab `earth_half + 96.0` (bei `earth_half = 64.0` ab `y = 160.0`) sauber auf **`0.0 m/s²`**.
   - In **`HeliosphereWorld`** (wird von echten Spielwelten wie `TES-WORLD` verwendet) nutzt die Erde jedoch echte Newtonsche `GM / r²`-Gravitation über [`CubicCrustPull<SphericalPull>`](crates/world/src/celestial/body_pull.rs#L12-L84).
   - Bei `earth_half = 64.0` und Stationshöhe `y = 192.0` (`3 × earth_half`) beträgt die reale Erdanziehung noch:
     $$g(192) = 9.81 \cdot \left(\frac{64}{192}\right)^2 \approx \mathbf{1.09\text{ m/s}^2}$$
   - Die Station selbst ([`BodyMooring::OrbitalAnchor`](crates/world/src/grid_body/motion.rs#L142)) ist im Erdsystem **stationär verankert** (sie bewegt sich nicht auf einer schnellen Kreisbahn mit $v = \sqrt{GM/r} \approx 14.5\text{ m/s}$), während der Spieler im Raumanzug (und eine langsam anfliegende Rakete) ohne Orbitalgeschwindigkeit voll von diesen `~1.09 m/s²` nach unten gezogen wird.

2. **Auswirkung auf Gameplay:**
   - Beim **EVA-Weltraumspaziergang** außerhalb der Station (oder nach Ausstieg aus `EVA AIRLOCK 01 / 02`) drückt `1.09 m/s²` den Spieler kontinuierlich Richtung Erde.
   - Beim **Anflug & Andocken** an die 10 Boarding Bridges muss eine Rakete permanent Gegenschub geben, obwohl die Station als schwereloser Null-G-Hub gedacht ist.

---

## Lösungsoptionen (morgen auswählen & umsetzen)

### Option A (Empfohlen — realistisches Spielgefühl & sofort sauber): **Lokales Null-G-Bezugssystem (Station-Bubble / Freifall-Korridor) um `OrbitalAnchor`-Stationen**
- **Idee:** Da sich eine echte Raumstation im Orbit im **freien Fall** befindet, herrscht in ihrer unmittelbaren Umgebung (z. B. innerhalb `~120 m` um die Station, weich überblendet zwischen `90 m` und `140 m`) relativ zur Station **exakte Schwerelosigkeit (`0.0g`)**.
- **Umsetzung (Pure OOP Decorator in `OrbitalFleetWorld`):**
  - In [`crates/world/src/celestial/orbital_fleet/mod.rs`](crates/world/src/celestial/orbital_fleet/mod.rs#L56-L60) (`impl<W: GravityField> GravityField for OrbitalFleetWorld<W>`):
    - `apply_pull(position, dt)` prüft, ob `position` innerhalb des Null-G-Einflussradius einer `BodyMooring::OrbitalAnchor`-Station liegt und blendet die Erdanziehung glatt auf `0.0` aus (z. B. `0.0` innerhalb `96 m`, sanfter Smoothstep bis `144 m`).
- **Vorteile:**
  - Station bleibt in attraktiver, gut sichtbarer LEO-Höhe (Erde füllt eindrucksvoll den Hintergrund, wie im Konzeptbild [unn_boarding_bridge_station.jpg](unn_boarding_bridge_station.jpg)).
  - Sowohl **EVA-Raumanzug (Jetpack)** als auch **anfliegende Raketen im RCS-Anflug** erleben rund um die Station echte **Schwerelosigkeit (`0.0g`)** – physikalisch äquivalent zum mitbewegten Freifall-Bezugssystem einer echten LEO-Station!
  - Kein Einfluss auf den restlichen Sonnensystem-Orbit oder die Landephysik auf der Erde (`y = 64` liegt weit außerhalb des Stations-Radius).

### Option B: **Höhere Umlaufbahn für `CelestialSystem::leo_station_center`**
- **Idee:** Station deutlich höher setzen (z. B. `earth_half + 512 m` oder `1024 m`).
- **Nachteil:** Bei `GM / r²` ist selbst bei `r = 576 m` noch `~0.12 m/s²` Restanziehung vorhanden (man driftet immer noch langsam auf die Erde zu), und die Station ist vom Boden aus viel kleiner/weiter weg.
- **Kombination:** Kann optional **zusätzlich** zu Option A leicht erhöht werden (z. B. `earth_half + 192 m`), falls die Erde optisch etwas kleiner/runder wirken soll.

### Option C: **Echte Kepler-Kreisbahn für die Station**
- **Idee:** Die Station bewegt sich mit echter Orbitalgeschwindigkeit $v = \sqrt{GM/r}$ um die Erde.
- **Nachteil:** Erfordert beim Start von der Erde echtes Orbital-Rendezvous (Hohmann-Transfer & Geschwindigkeit matchen), was für den ersten Versorgungsstopp nach dem Start deutlich schwerer zugänglich ist und den `BodyMooring::OrbitalAnchor` / Frame-Shift komplexer macht.

---

## Relevante Dateien für den Einstieg morgen

- **Gravitation & `OrbitalFleetWorld`:**
  - [`crates/world/src/celestial/orbital_fleet/mod.rs`](crates/world/src/celestial/orbital_fleet/mod.rs) (`impl GravityField for OrbitalFleetWorld`)
  - [`crates/world/src/celestial/mod.rs`](crates/world/src/celestial/mod.rs) (`CelestialSystem::leo_station_center`)
  - [`crates/world/src/celestial/body_pull.rs`](crates/world/src/celestial/body_pull.rs) (`CubicCrustPull<SphericalPull>`)
- **EVA-Jetpack & Null-G-Bewegung im Client:**
  - [`crates/client/src/avatar/embodied/motion.rs`](crates/client/src/avatar/embodied/motion.rs)
  - [`crates/client/src/eva_zero_g_tests.rs`](crates/client/src/eva_zero_g_tests.rs)
- **UNN LEO-01 Station & Tests:**
  - [`crates/world/src/celestial/unn_station/`](crates/world/src/celestial/unn_station/mod.rs)
  - [`crates/client/src/drive/boarding_bridge_tests.rs`](crates/client/src/drive/boarding_bridge_tests.rs)
  - [`worlds/tes_world/chronicle.wal.survivors.toml`](worlds/tes_world/chronicle.wal.survivors.toml) (Spieler `mario` steht bereits bei `[0.00, 196.00, -28.00]` mit `eva_jetpack:1` & `mag_boots:1`)

---

## Geplante Verifikation für morgen

1. Unit-Test in `world`: `world.apply_pull(station_center + Vec3::new(0.0, 4.0, -28.0), 1.0)` liefert `Vec3::ZERO` (echtes `0.0g` im Stations-Freifall-Bezugssystem), während Erd-Oberfläche (`y = earth_half`) unverändert `9.81 m/s²` behält.
2. Integrationstest in `client`: Avatar mit `EvaJetpack` schwebt 10 Sekunden lang neben UNN LEO-01 ohne Richtung Erde zu fallen und kann frei per Jetpack um die Station und durch `EVA AIRLOCK 01` fliegen.
3. Live-Check in `TES-WORLD`: Starten, außen um die Station fliegen, Boarding Bridges & EVA-Schleusen inspizieren.
