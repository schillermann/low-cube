pub(super) struct RecipeLedger {
    recipe_idx: u8,
}

impl RecipeLedger {
    pub(super) const fn new(recipe_idx: u8) -> Self {
        Self { recipe_idx }
    }

    pub(super) const fn vacuum_smelt(self) -> bool {
        self.recipe_idx == 103
    }

    pub(super) const fn spec(self) -> Option<(u8, u32, [(u8, u32); 2])> {
        match self.recipe_idx {
            0 => Some((6, 4, [(5, 1), (0, 0)])),
            1 => Some((8, 1, [(6, 2), (1, 1)])),
            2 => Some((21, 1, [(16, 1), (1, 1)])),
            4 => Some((15, 1, [(17, 1), (16, 1)])),
            5 => Some((13, 4, [(17, 1), (6, 1)])),
            6 => Some((9, 1, [(16, 1), (6, 1)])),
            7 => Some((14, 1, [(16, 2), (18, 1)])),
            8 => Some((10, 1, [(17, 2), (16, 2)])),
            9 => Some((11, 1, [(18, 2), (16, 2)])),
            10 => Some((19, 2, [(17, 3), (18, 1)])),
            11 => Some((22, 1, [(18, 2), (17, 3)])),
            12 => Some((20, 2, [(16, 2), (18, 1)])),
            13 => Some((24, 4, [(29, 2), (17, 1)])),
            14 => Some((25, 4, [(18, 1), (1, 2)])),
            15 => Some((27, 1, [(17, 2), (16, 1)])),
            16 => Some((28, 1, [(18, 2), (16, 1)])),
            17 => Some((2, 1, [(29, 1), (16, 1)])),
            18 => Some((3, 1, [(16, 2), (18, 1)])),
            19 => Some((30, 1, [(17, 3), (16, 2)])),
            20 => Some((31, 1, [(17, 2), (16, 2)])),
            21 => Some((32, 1, [(24, 1), (16, 2)])),
            22 => Some((33, 1, [(24, 2), (16, 1)])),
            24 => Some((35, 1, [(18, 2), (16, 2)])),
            25 => Some((36, 1, [(24, 2), (17, 2)])),
            26 => Some((37, 1, [(24, 1), (6, 2)])),
            27 => Some((38, 1, [(24, 1), (18, 1)])),
            28 => Some((39, 1, [(24, 1), (17, 1)])),
            29 => Some((40, 1, [(16, 2), (25, 1)])),
            30 => Some((41, 1, [(4, 4), (0, 0)])),
            31 => Some((42, 1, [(17, 2), (16, 2)])),
            32 => Some((43, 1, [(16, 1), (4, 2)])),
            33 => Some((44, 1, [(24, 2), (18, 1)])),
            34 => Some((45, 2, [(24, 2), (17, 1)])),
            35 => Some((46, 1, [(24, 2), (16, 1)])),
            36 => Some((47, 1, [(24, 1), (17, 1)])),
            37 => Some((48, 16, [(4, 2), (0, 0)])),
            38 => Some((49, 16, [(1, 2), (0, 0)])),
            39 => Some((50, 16, [(17, 1), (4, 1)])),
            40 => Some((51, 16, [(16, 1), (17, 1)])),
            41 => Some((52, 16, [(18, 1), (4, 1)])),
            42 => Some((53, 16, [(16, 1), (1, 1)])),
            43 => Some((54, 16, [(16, 1), (5, 1)])),
            44 => Some((55, 16, [(17, 1), (1, 1)])),
            45 => Some((58, 1, [(4, 4), (0, 0)])),
            46 => Some((59, 1, [(24, 1), (17, 1)])),
            47 => Some((60, 1, [(24, 2), (16, 2)])),
            48 => Some((61, 1, [(17, 2), (16, 2)])),
            49 => Some((62, 1, [(24, 2), (18, 2)])),
            50 => Some((63, 1, [(24, 2), (25, 2)])),
            51 => Some((34, 4, [(17, 2), (16, 1)])),
            52 => Some((64, 2, [(16, 1), (17, 1)])),
            103 => Some((29, 2, [(7, 1), (17, 1)])),
            _ => None,
        }
    }

    pub(super) fn parse_token(token: &str) -> Option<u8> {
        let key: String = token
            .trim()
            .chars()
            .filter(|c| !matches!(c, '_' | '-' | ' '))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        match key.as_str() {
            "stoneblock" | "quarriedstone" | "stone" => Some(1),
            "rigwrench" | "assemblytool" | "evawrench" | "wrench" | "montagewerkzeug" => Some(2),
            "suitradio" | "evaradio" | "radio" | "funkgeraet" | "transceiver" => Some(3),
            "earthblock" | "excavatedearth" | "earth" | "dirt" => Some(4),
            "woodblock" | "timberblock" | "timber" => Some(5),
            "woodplanks" | "plankblock" | "planks" => Some(6),
            "crustblock" | "crust" | "crustrock" => Some(7),
            "cranelift" | "cantilevercrane" | "crane" => Some(8),
            "steeringwheel" | "steering" => Some(9),
            "planeengine" | "aircraftengine" => Some(10),
            "flightconsole" | "console" | "steuerkonsole" => Some(11),
            "carwheel" | "wheel" => Some(13),
            "camera" | "fieldcamera" => Some(14),
            "pedalblock" | "pedalcluster" | "pedals" | "pedal" => Some(15),
            "copperore" | "copper" | "kupfer" => Some(16),
            "ironore" | "iron" | "eisen" => Some(17),
            "goldore" | "gold" | "golderz" => Some(18),
            "rocketnozzle" | "nozzle" | "thruster" | "triebwerk" | "rocket" => Some(19),
            "rocketcamera" | "hullcamera" | "spacecamera" | "raketenkamera" | "nosecamera" => Some(20),
            "blueprint" | "blueprintblock" | "vehicleblueprint" | "bauplan" => Some(21),
            "fusiontorch" | "fusiondrive" | "epstein" | "fusionsantrieb" => Some(22),
            "spawnstone" | "spawnblock" | "spawnpoint" | "arrivalstone" => Some(23),
            "titaniumhull" | "titanium" | "titaniumalloy" | "titan" | "titanhuelle" => Some(24),
            "alloyhull" | "earthhull" | "aluminumhull" | "aluminium" | "stahlhuelle" | "aluhuelle" => Some(34),
            "carbonsilicate" | "carbonlace" | "silicatelace" | "cermet" | "keramik" => Some(25),
            "vitrifiedbasalt" | "fusedbasalt" | "scorchbasalt" | "schmelzbasalt" => Some(26),
            "blackboxpod" | "blackbox" | "flightblackbox" | "flugschreiber" => Some(27),
            "laserbeacon" | "opticalbeacon" | "leuchtfeuer" | "beacon" => Some(28),
            "titaniumbillet" | "spacetitanium" | "titanrohling" | "titanbarren" => Some(29),
            "arcfurnace" | "lichtbogenschmelze" | "furnace" => Some(30),
            "assemblybench" | "fabrikator" | "bench" => Some(31),
            "electrolysisplant" | "elektrolyse" | "electrolysis" => Some(32),
            "airlockchamber" | "airlock" | "luftschleuse" => Some(33),
            "phosphorconsole" | "phosphorflugkonsole" => Some(35),
            "dockingring" | "andockring" => Some(36),
            "crewberth" | "spawnkoje" | "koje" | "berth" => Some(37),
            "propulsionbell" | "scalablethruster" | "skalierbarerthruster" => Some(38),
            "propellanttank" | "scalabletank" | "treibstofftank" => Some(39),
            "thermalfin" | "scalableradiator" | "kuehlfinne" => Some(40),
            "carbidebore" | "carbide" | "stonecutter" | "steinaufsatz" => Some(41),
            "plasmacutter" | "plasma" | "plasmabrenner" | "plasmaaufsatz" => Some(42),
            "pigmentnozzle" | "coatnozzle" | "paintnozzle" | "farbaufsatz" | "lackieraufsatz" => Some(43),
            "armoredviewport" | "viewport" | "sichtluke" | "visor" => Some(44),
            "landingleg" | "landingstrut" | "landebein" | "stuetze" => Some(45),
            "cockpithatch" | "hatch" | "einstiegsluke" | "luke" => Some(46),
            "boardingladder" | "ladder" | "leiter" | "einstiegsleiter" => Some(47),
            "blackpigment" | "schwarzfarbe" | "matteblack" => Some(48),
            "whitepigment" | "weissfarbe" | "ceramicwhite" => Some(49),
            "redpigment" | "rotfarbe" | "signalred" => Some(50),
            "orangepigment" | "orangefarbe" | "safetyorange" => Some(51),
            "cargopod" | "cargo" | "crate" | "fracht" | "frachtkiste" => Some(58),
            "cabincabinet" | "suitlocker" | "locker" | "spind" | "schrank" => Some(59),
            "suitfoundry" | "suitpress" | "evafoundry" | "anzugmaschine" => Some(60),
            "magboots" | "maglockboots" | "magnetstiefel" | "boots" => Some(61),
            "evajetpack" | "jetpack" | "mmu" | "raketenrucksack" => Some(62),
            "gvest" | "compressionvest" | "highgvest" | "gsuit" | "druckweste" => Some(63),
            "walldisplay" | "digitaldisplay" | "display" | "sign" | "schild" => Some(64),
            "yellowpigment" | "gelbfarbe" | "hazardyellow" => Some(52),
            "bluepigment" | "blaufarbe" | "cobaltblue" => Some(53),
            "greenpigment" | "gruenfarbe" | "oxidegreen" => Some(54),
            "greypigment" | "graufarbe" | "alloygrey" => Some(55),
            _ => None,
        }
    }
}
