use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, ControlAction};
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};

/// Polymorphic visibility and two-phase lift state of the handheld Controls glass tablet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ControlsSlate {
    Stowed(TabletPresentation),
    Raised(TabletPresentation),
}

impl ControlsSlate {
    pub const fn stowed() -> Self {
        Self::Stowed(TabletPresentation::stowed())
    }

    pub const fn open(self) -> bool {
        matches!(self, Self::Raised(_))
    }

    pub const fn presentation(self) -> TabletPresentation {
        match self {
            Self::Stowed(p) | Self::Raised(p) => p,
        }
    }

    pub const fn visible(self) -> bool {
        self.presentation().tablet_visible(self.open())
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::Stowed(p) => Self::Raised(p),
            Self::Raised(p) => Self::Stowed(p),
        }
    }

    pub const fn closed(self) -> Self {
        match self {
            Self::Stowed(p) | Self::Raised(p) => Self::Stowed(p),
        }
    }

    pub const fn snapped_stowed(self) -> Self {
        match self {
            Self::Stowed(_) => Self::Stowed(TabletPresentation::stowed()),
            Self::Raised(p) => Self::Raised(p),
        }
    }

    pub fn step(self, dt: f32) -> Self {
        match self {
            Self::Stowed(p) => Self::Stowed(p.step_toward(false, dt)),
            Self::Raised(p) => Self::Raised(p.step_toward(true, dt)),
        }
    }
}

/// Polymorphic gameplay context selecting which shortcut rows appear on the Controls glass tablet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateContext {
    Pedestrian,
    Wheeled,
    Spacecraft,
}

impl SlateContext {
    pub const fn for_berth(driving: bool, spacecraft_guidance: bool) -> Self {
        if !driving {
            Self::Pedestrian
        } else if spacecraft_guidance {
            Self::Spacecraft
        } else {
            Self::Wheeled
        }
    }

    pub const fn banner_title(self) -> &'static str {
        match self {
            Self::Spacecraft => "ORBITAL FLIGHT CONTROLS",
            Self::Wheeled => "SURFACE VEHICLE CONTROLS",
            Self::Pedestrian => "EVA FIELD CONTROLS",
        }
    }

    pub const fn subtitle_banner(self) -> &'static str {
        match self {
            Self::Spacecraft => "ORBITAL FLIGHT // HUD VECTORS & KEYBINDINGS",
            Self::Wheeled | Self::Pedestrian => "EVA HAND TERMINAL // LIVE KEYBINDINGS",
        }
    }

    /// Tells the context to paint its lower viewport band (HUD vector legend for spacecraft, banner title otherwise).
    pub fn emit_viewport_footer(self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        match self {
            Self::Spacecraft => {
                let entries = [
                    ("AIM: COURSE LEAD", Vec3::new(1.00, 0.88, 0.20)),
                    ("BRAKE: RETRO STOP", Vec3::new(1.00, 0.44, 0.16)),
                    ("(O) VEL: PROGRADE", Vec3::new(0.24, 0.96, 0.44)),
                    ("(X) RETRO: BACK DRIFT", Vec3::new(1.00, 0.56, 0.18)),
                ];
                for (idx, (label, col)) in entries.into_iter().enumerate() {
                    let x = if idx % 2 == 0 { -0.278 } else { -0.018 };
                    let y = if idx < 2 { -0.064 } else { -0.082 };
                    DaylightInk::new(SlabInk::meta(col)).left(label, x, y, slate, target);
                }
            }
            Self::Wheeled | Self::Pedestrian => {
                DaylightInk::new(SlabInk::heading(Vec3::new(0.24, 0.94, 1.0)))
                    .center(self.banner_title(), -0.031, -0.072, slate, target);
            }
        }
    }

    pub const fn telemetry_tag(self) -> &'static str {
        match self {
            Self::Spacecraft => "SHIP",
            Self::Wheeled => "ROVER",
            Self::Pedestrian => "EVA",
        }
    }

    pub fn quick_summary(self, bindings: &ActionBindings) -> String {
        let b = bindings;
        match self {
            Self::Pedestrian => format!(
                "{}:MODS  {}:BAG  {}:MAP  {}:LAMP",
                b.label_for(ControlAction::GlassSlate),
                b.label_for(ControlAction::Satchel),
                b.label_for(ControlAction::SystemMap),
                b.label_for(ControlAction::HelmetLamp),
            ),
            Self::Wheeled => format!(
                "{}:DRIVE  {}:BRAKE  {}:CAM",
                b.label_for(ControlAction::MoveForward),
                b.label_for(ControlAction::Jump),
                b.label_for(ControlAction::MoldRight),
            ),
            Self::Spacecraft => format!(
                "{}:THRUST  {}:GUIDE  {}:FLIP  {}:MAP",
                b.label_for(ControlAction::Jump),
                b.label_for(ControlAction::FlightGuidance),
                b.label_for(ControlAction::RetroFlip),
                b.label_for(ControlAction::SystemMap),
            ),
        }
    }

    pub fn shortcut_rows(self, bindings: &ActionBindings) -> Vec<(&'static str, String)> {
        let b = bindings;
        match self {
            Self::Spacecraft => vec![
                ("ENGINE ON/OFF", b.label_for(ControlAction::EnginePower).to_string()),
                ("CRANE DOCK", b.label_for(ControlAction::CraneDock).to_string()),
                ("MAIN THRUST", b.label_for(ControlAction::Jump).to_string()),
                ("PITCH", format!("{} / {}", b.label_for(ControlAction::MoveForward), b.label_for(ControlAction::MoveBackward))),
                ("YAW", format!("{} / {}", b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveRight))),
                ("ROLL", format!("{} + {}/{}", b.label_for(ControlAction::RcsTranslate), b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveRight))),
                ("RCS STRAFE", format!("{} / {}", b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveRight))),
                ("FLIGHT COMP.", b.label_for(ControlAction::FlightGuidance).to_string()),
                ("LANDING GEAR", b.label_for(ControlAction::LandingGear).to_string()),
                ("FLIP + BURN", b.label_for(ControlAction::RetroFlip).to_string()),
                ("3D SYSTEM MAP", b.label_for(ControlAction::SystemMap).to_string()),
                ("CAMERA", format!("{} / {}", b.label_for(ControlAction::MoldLeft), b.label_for(ControlAction::MoldRight))),
            ],
            Self::Wheeled => vec![
                ("DRIVE / REV", format!("{} / {}", b.label_for(ControlAction::MoveForward), b.label_for(ControlAction::MoveBackward))),
                ("STEER", format!("{} / {}", b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveRight))),
                ("BRAKE", b.label_for(ControlAction::Jump).to_string()),
                ("CAMERA", format!("{} / {}", b.label_for(ControlAction::MoldLeft), b.label_for(ControlAction::MoldRight))),
            ],
            Self::Pedestrian => vec![
                ("MOVE", format!("{}{}{}{}", b.label_for(ControlAction::MoveForward), b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveBackward), b.label_for(ControlAction::MoveRight))),
                ("JUMP / SNEAK", format!("{} / {}", b.label_for(ControlAction::Jump), b.label_for(ControlAction::Sneak))),
                ("SPRINT", format!("{} + {}", b.label_for(ControlAction::Sprint), b.label_for(ControlAction::MoveForward))),
                ("BAG / LAMP", format!("{} / {}", b.label_for(ControlAction::Satchel), b.label_for(ControlAction::HelmetLamp))),
                ("GLASS SLATE", b.label_for(ControlAction::GlassSlate).to_string()),
                ("MULTI-TOOL", b.label_for(ControlAction::MultiTool).to_string()),
                ("TOOL MODE", b.label_for(ControlAction::ToolMode).to_string()),
                ("CYCLE NOZZLE", b.label_for(ControlAction::NozzleCycle).to_string()),
                ("TURN BLOCK", b.label_for(ControlAction::MoldForm).to_string()),
                ("CYCLE SHAPE", format!("{} / {}", b.label_for(ControlAction::MoldLeft), b.label_for(ControlAction::MoldRight))),
                ("SYSTEM MAP", b.label_for(ControlAction::SystemMap).to_string()),
                ("SIT / BOOTS", format!("{} / {}", b.label_for(ControlAction::Sit), b.label_for(ControlAction::MagBoots))),
                ("EVA ROLL", format!("{} + {}/{}", b.label_for(ControlAction::RcsTranslate), b.label_for(ControlAction::MoveLeft), b.label_for(ControlAction::MoveRight))),
            ],
        }
    }
}
