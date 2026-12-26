use crate::block::{BlockMedium, GridCell, WedgeHeading};
use crate::brick_arena::{BrickCell, BrickStructure, BrickVolume};
use crate::frame::SurfaceFrame;
use super::super::sight_ray::SurfaceSightRay;

/// Focused cockpit helm inspector distinguishing rocket consoles (`FlightConsole`/`PhosphorConsole`) from car wheels (`SteeringWheel`).
pub(in crate::relief) struct ClusterHelm<'a> {
    grid: &'a BrickStructure,
}

impl<'a> ClusterHelm<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(in crate::relief) const fn new(grid: &'a BrickStructure) -> Self {
        Self { grid }
    }

    fn helm_medium(&self) -> Option<BlockMedium> {
        let (mut console, mut phos, mut wheel) = (false, false, false);
        self.grid.bricks().inner().visit_occupied_cells(|_, cell| match cell {
            BrickCell::RawAtom(a) => match a.medium() {
                BlockMedium::FlightConsole => console = true,
                BlockMedium::SteeringWheel => wheel = true,
                _ => {}
            },
            BrickCell::ModuleAnchor(s) if s.medium() == BlockMedium::PhosphorConsole => phos = true,
            _ => {}
        });
        if console {
            Some(BlockMedium::FlightConsole)
        } else if phos {
            Some(BlockMedium::PhosphorConsole)
        } else if wheel {
            Some(BlockMedium::SteeringWheel)
        } else {
            None
        }
    }

    pub(in crate::relief) fn unit(&self) -> Option<(i32, i32, f32, WedgeHeading)> {
        let target_med = self.helm_medium()?;
        let datum = self.grid.datum();
        let mut found = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            let (cu, cv) = coord.planar();
            let floor = coord.floor_elev(datum);
            match cell {
                BrickCell::RawAtom(a) if a.medium() == target_med => {
                    found = Some((cu, cv, floor, a.heading()));
                }
                BrickCell::ModuleAnchor(s) if s.medium() == target_med => {
                    found = Some((cu, cv, floor, WedgeHeading::from_code(s.turn().code())));
                }
                _ => {}
            }
        });
        found
    }

    pub(super) fn targets_helm(
        &self,
        u: i32,
        v: i32,
        layer_elev: f32,
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> bool {
        struct ClusterHelmDeck<'a> {
            helm: &'a ClusterHelm<'a>,
            cell: (i32, i32),
            layer_elev: f32,
            frame: &'a SurfaceFrame,
        }
        impl crate::relief::helm_probe::HelmDeck for ClusterHelmDeck<'_> {
            fn helm_medium(&self) -> Option<BlockMedium> {
                self.helm.helm_medium()
            }
            fn direct_medium(&self) -> Option<BlockMedium> {
                super::super::molded_structure::MoldedStructure::medium_at(
                    self.helm.grid,
                    self.cell.0,
                    self.cell.1,
                    self.layer_elev,
                )
            }
            fn flatscreen_hit(&self, ray: SurfaceSightRay) -> bool {
                self.helm.on_console_wall(self.cell.0, self.cell.1, self.layer_elev)
                    || (1..=36).any(|step| {
                        let sample = ray.sample_point((step as f32) * 0.06);
                        let (su, sv) = self.frame.decompose(sample);
                        let (cu, cv) = GridCell::at_planar(su, sv).feed_coordinates(|gu, gv| (gu, gv));
                        self.helm.on_console_wall(cu, cv, self.frame.elevation_of(sample))
                    })
            }
            fn ray_touches_medium(&self, ray: SurfaceSightRay, medium: BlockMedium) -> bool {
                let datum = self.helm.grid.datum();
                (1..=36).any(|step| {
                    let sample = ray.sample_point((step as f32) * 0.06);
                    let (su, sv) = self.frame.decompose(sample);
                    let (cu, cv) = GridCell::at_planar(su, sv).feed_coordinates(|gu, gv| (gu, gv));
                    let ray_elev = self.frame.elevation_of(sample);
                    self.helm.grid.bricks().inner().any_in_column(cu, cv, |coord, cell| {
                        let med = match cell {
                            BrickCell::Empty => None,
                            BrickCell::RawAtom(a) => Some(a.medium()),
                            BrickCell::ModuleAnchor(s) => Some(s.medium()),
                            BrickCell::ModuleProxy(_) => self.helm.grid.bricks().resolve_module(coord).map(|(_, s)| s.medium()),
                        };
                        let floor = coord.floor_elev(datum);
                        let ceil = coord.ceiling_elev(datum);
                        med == Some(medium) && ray_elev >= floor - 0.15 && ray_elev <= ceil + 1.15
                    })
                })
            }
        }
        let deck = crate::relief::helm_probe::DoorwayGuardedDeck::new(ClusterHelmDeck {
            helm: self,
            cell: (u, v),
            layer_elev,
            frame,
        });
        crate::relief::helm_probe::HelmProbe::new(deck).targets_helm(ray)
    }

    pub(super) fn on_console_wall(&self, cu: i32, cv: i32, elev: f32) -> bool {
        if self.helm_medium() != Some(BlockMedium::FlightConsole) {
            return false;
        }
        let Some((eu, ev, efloor, ehead)) = self.unit() else {
            return false;
        };
        let aligned = match ehead {
            WedgeHeading::East | WedgeHeading::West => cu == eu && (cv - ev).abs() <= 1,
            WedgeHeading::North | WedgeHeading::South => cv == ev && (cu - eu).abs() <= 1,
        };
        aligned && elev >= efloor - 0.15 && elev <= efloor + 1.55
    }

    pub(super) fn dedicated_couch(&self) -> Option<(i32, i32, f32)> {
        let datum = self.grid.datum();
        let mut seat = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            if let BrickCell::RawAtom(a) = cell {
                let (cu, cv) = coord.planar();
                let fl = coord.floor_elev(datum);
                if a.medium() == BlockMedium::CrashCouch {
                    seat = Some((cu, cv, fl));
                } else if seat.is_none() && a.medium() == BlockMedium::CrewBerth {
                    seat = Some((cu, cv, fl));
                }
            }
        });
        seat
    }

    pub(super) fn spacefaring(&self) -> bool {
        matches!(self.helm_medium(), Some(BlockMedium::FlightConsole | BlockMedium::PhosphorConsole))
    }

    pub(super) fn drivable(&self) -> bool {
        let (mut wheel, mut steering, mut console, mut nozzle) = (false, false, false, false);
        self.grid.bricks().inner().visit_occupied_cells(|_, cell| {
            let med = match cell {
                BrickCell::RawAtom(a) => Some(a.medium()),
                BrickCell::ModuleAnchor(s) => Some(s.medium()),
                _ => None,
            };
            match med {
                Some(BlockMedium::CarWheel) => wheel = true,
                Some(BlockMedium::SteeringWheel) => steering = true,
                Some(BlockMedium::FlightConsole | BlockMedium::PhosphorConsole) => console = true,
                Some(BlockMedium::RocketNozzle | BlockMedium::FusionTorch | BlockMedium::PropulsionBell) => nozzle = true,
                _ => {}
            }
        });
        if console { nozzle } else { steering && wheel }
    }
}

/// `SurfacePerch` decorator routing clicks on a crane-mounted cockpit flatscreen wall onto the craft's `CrashCouch` (`3` fields).
pub(crate) struct CockpitSeatPerch<'a, P> {
    origin: P,
    grid: &'a BrickStructure,
    frame: &'a SurfaceFrame,
}

impl<'a, P> CockpitSeatPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, grid: &'a BrickStructure, frame: &'a SurfaceFrame) -> Self {
        Self { origin, grid, frame }
    }
}

impl<P: super::super::SurfacePerch> super::super::SurfacePerch for CockpitSeatPerch<'_, P> {
    fn resolve(
        &self,
        u: i32,
        v: i32,
        layer_elev: f32,
        eye_uv: (f32, f32),
    ) -> Option<super::super::VehicleAssembly> {
        let helm = ClusterHelm::new(self.grid);
        let hits_control = helm.on_console_wall(u, v, layer_elev)
            || super::super::molded_structure::MoldedStructure::medium_at(self.grid, u, v, layer_elev)
                .is_some_and(|m| matches!(m, BlockMedium::FlightConsole | BlockMedium::PhosphorConsole));
        if hits_control {
            if let (Some((su, sv, sfloor)), Some((eu, ev, _, eh))) = (helm.dedicated_couch(), helm.unit()) {
                let heading = if (eu, ev) != (su, sv) {
                    (self.frame.tangent() * ((eu - su) as f32) + self.frame.bitangent() * ((ev - sv) as f32))
                        .normalize_or_zero()
                } else {
                    eh.forward_vector(self.frame)
                };
                return Some(super::super::PerchSite::new((su, sv), sfloor, self.frame).facing_direction(heading));
            }
        }
        self.origin.resolve(u, v, layer_elev, eye_uv)
    }
}
