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
                if self.helm.helm_medium() != Some(BlockMedium::FlightConsole) {
                    return false;
                }
                let Some((eu, ev, efloor, ehead)) = self.helm.unit() else {
                    return false;
                };
                let on_screen = |cu: i32, cv: i32, elev: f32| {
                    let aligned = match ehead {
                        WedgeHeading::East | WedgeHeading::West => cu == eu && (cv - ev).abs() <= 1,
                        WedgeHeading::North | WedgeHeading::South => cv == ev && (cu - eu).abs() <= 1,
                    };
                    aligned && elev >= efloor - 0.15 && elev <= efloor + 1.55
                };
                on_screen(self.cell.0, self.cell.1, self.layer_elev)
                    || (1..=36).any(|step| {
                        let sample = ray.sample_point((step as f32) * 0.06);
                        let (su, sv) = self.frame.decompose(sample);
                        let (cu, cv) = GridCell::at_planar(su, sv).feed_coordinates(|gu, gv| (gu, gv));
                        on_screen(cu, cv, self.frame.elevation_of(sample))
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
