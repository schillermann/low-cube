use glam::Vec3;
use crate::MeshTarget;
use super::{CouchFrame, CouchPart};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.19, 0.21, 0.24);
const TITANIUM: Vec3 = Vec3::new(0.36, 0.39, 0.43);
const GEL_DARK: Vec3 = Vec3::new(0.16, 0.17, 0.20);
const GEL_PAD: Vec3 = Vec3::new(0.24, 0.26, 0.30);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const LED_ACTIVE: Vec3 = Vec3::new(0.98, 0.56, 0.14);
const LED_STANDBY: Vec3 = Vec3::new(0.18, 0.72, 0.68);
const COPPER_LINE: Vec3 = Vec3::new(0.66, 0.42, 0.24);

/// Deck-bolted hydraulic gimbal pedestal staying anchored to the cockpit floor (`0` fields).
pub(super) struct GimbalPedestal;

impl GimbalPedestal {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl CouchPart for GimbalPedestal {
    fn emit(&self, rig: &CouchFrame, target: &mut dyn MeshTarget) {
        // Heavy deck-bolted octagonal mounting base plate
        rig.emit_prism([-0.20, -0.18, 0.00], [0.20, 0.18, 0.032], CHARCOAL, target);
        rig.emit_prism([-0.15, -0.21, 0.00], [0.15, 0.21, 0.032], CHARCOAL, target);
        rig.emit_prism([-0.16, -0.15, 0.032], [0.16, 0.15, 0.056], GUNMETAL, target);

        // Central hydraulic shock-absorber column + chrome piston
        rig.emit_prism([-0.055, -0.075, 0.056], [0.055, 0.035, 0.18], GUNMETAL, target);
        rig.emit_prism([-0.035, -0.055, 0.18], [0.035, 0.015, 0.27], TITANIUM, target);

        // Four splayed hydraulic gimbal struts meeting the pivot axle
        for sign in [-1.0_f32, 1.0_f32] {
            rig.emit_strut([sign * 0.14, 0.13, 0.04], [sign * 0.11, -0.01, 0.27], 0.018, TITANIUM, target);
            rig.emit_strut([sign * 0.14, -0.14, 0.04], [sign * 0.11, -0.03, 0.27], 0.018, GUNMETAL, target);
        }

        // Horizontal titanium gimbal pivot yoke
        rig.emit_prism([-0.15, -0.05, 0.255], [0.15, 0.01, 0.305], GUNMETAL, target);
        rig.emit_prism([-0.17, -0.035, 0.268], [0.17, -0.005, 0.292], MCRN_ORANGE, target);
    }
}

/// `CouchPart` decorator adding the tilting faceted MCRN armored titanium shell (`2` fields).
pub(super) struct ArmoredShell<P> {
    origin: P,
    cradle: CouchFrame,
}

impl<P> ArmoredShell<P> {
    pub(super) const fn new(origin: P, cradle: CouchFrame) -> Self {
        Self { origin, cradle }
    }
}

impl<P: CouchPart> CouchPart for ArmoredShell<P> {
    fn emit(&self, rig: &CouchFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(rig, target);
        let c = &self.cradle;

        // Under-seat armored cradle pan & front lip
        c.emit_prism([-0.20, -0.18, -0.02], [0.20, 0.19, 0.035], CHARCOAL, target);
        c.emit_prism([-0.18, 0.17, -0.04], [0.18, 0.21, 0.025], GUNMETAL, target);

        // Spine & lower/upper bucket back shell
        c.emit_prism([-0.19, -0.22, 0.02], [0.19, -0.15, 0.38], CHARCOAL, target);
        c.emit_prism([-0.21, -0.22, 0.38], [0.21, -0.15, 0.66], CHARCOAL, target);
        c.emit_prism([-0.15, -0.23, 0.10], [0.15, -0.21, 0.72], GUNMETAL, target);

        // Tapered faceted headrest cowling
        c.emit_prism([-0.14, -0.21, 0.66], [0.14, -0.14, 0.89], CHARCOAL, target);
        c.emit_prism([-0.11, -0.20, 0.89], [0.11, -0.14, 0.94], GUNMETAL, target);

        // MCRN tactical Mars-orange shoulder & hip trim stripes
        for sign in [-1.0_f32, 1.0_f32] {
            let (x0, x1) = if sign < 0.0 { (-0.225, -0.19) } else { (0.19, 0.225) };
            c.emit_prism([x0, -0.20, 0.44], [x1, -0.12, 0.63], MCRN_ORANGE, target);
            c.emit_prism([x0, -0.12, 0.02], [x1, 0.14, 0.085], MCRN_ORANGE, target);
        }
        c.emit_prism([-0.12, -0.22, 0.82], [0.12, -0.205, 0.865], MCRN_ORANGE, target);

        // Hinged forward footrest stirrup bar
        for sign in [-1.0_f32, 1.0_f32] {
            c.emit_strut([sign * 0.13, 0.17, -0.02], [sign * 0.13, 0.22, -0.19], 0.014, TITANIUM, target);
        }
        c.emit_prism([-0.16, 0.19, -0.21], [0.16, 0.25, -0.18], GUNMETAL, target);
    }
}

/// `CouchPart` decorator layering contoured high-G gel pads inside the armored cradle (`2` fields).
pub(super) struct GelCushions<P> {
    origin: P,
    cradle: CouchFrame,
}

impl<P> GelCushions<P> {
    pub(super) const fn new(origin: P, cradle: CouchFrame) -> Self {
        Self { origin, cradle }
    }
}

impl<P: CouchPart> CouchPart for GelCushions<P> {
    fn emit(&self, rig: &CouchFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(rig, target);
        let c = &self.cradle;

        // Split thigh & seat pan gel cushions
        c.emit_prism([-0.16, -0.14, 0.035], [0.16, 0.04, 0.088], GEL_DARK, target);
        c.emit_prism([-0.16, 0.055, 0.035], [-0.015, 0.185, 0.092], GEL_PAD, target);
        c.emit_prism([0.015, 0.055, 0.035], [0.16, 0.185, 0.092], GEL_PAD, target);

        // Segmented lumbar & thoracic gel pads
        c.emit_prism([-0.15, -0.15, 0.10], [0.15, -0.095, 0.34], GEL_PAD, target);
        c.emit_prism([-0.16, -0.15, 0.365], [0.16, -0.095, 0.62], GEL_DARK, target);
        c.emit_prism([-0.12, -0.14, 0.40], [0.12, -0.082, 0.58], GEL_PAD, target);

        // Contoured side hip & rib bolsters cradling the pilot under high-G
        for sign in [-1.0_f32, 1.0_f32] {
            let (x0, x1) = if sign < 0.0 { (-0.195, -0.145) } else { (0.145, 0.195) };
            c.emit_prism([x0, -0.15, 0.14], [x1, -0.03, 0.58], GEL_DARK, target);
        }

        // High-G headrest & neck cradle pad
        c.emit_prism([-0.115, -0.145, 0.68], [0.115, -0.085, 0.875], GEL_PAD, target);
    }
}

/// `CouchPart` decorator adding dual armrest flight sticks, glowing LEDs, and juice manifold (`3` fields).
pub(super) struct ArmrestPods<P> {
    origin: P,
    cradle: CouchFrame,
    lit: bool,
}

impl<P> ArmrestPods<P> {
    pub(super) const fn new(origin: P, cradle: CouchFrame, lit: bool) -> Self {
        Self { origin, cradle, lit }
    }
}

impl<P: CouchPart> CouchPart for ArmrestPods<P> {
    fn emit(&self, rig: &CouchFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(rig, target);
        let c = &self.cradle;
        let (led_color, glow) = if self.lit { (LED_ACTIVE, 0.85) } else { (LED_STANDBY, 0.42) };

        for sign in [-1.0_f32, 1.0_f32] {
            let (x0, x1) = if sign < 0.0 { (-0.245, -0.185) } else { (0.185, 0.245) };
            // Cantilevered armrest bracket & padded pod
            c.emit_prism([x0 + 0.01, -0.13, 0.04], [x1 - 0.01, -0.07, 0.21], GUNMETAL, target);
            c.emit_prism([x0, -0.13, 0.21], [x1, 0.16, 0.258], CHARCOAL, target);
            c.emit_prism([x0 + 0.008, -0.11, 0.258], [x1 - 0.008, 0.07, 0.272], GEL_DARK, target);

            // Glowing tactical control pad LED on armrest tip
            c.emit_glow_cap([x0 + 0.012, 0.085, 0.258], [x1 - 0.012, 0.135, 0.258], led_color, glow, target);

            // Compact side-stick / RCS thruster grip
            let cx = sign * 0.215;
            c.emit_prism([cx - 0.014, 0.115, 0.258], [cx + 0.014, 0.145, 0.335], GUNMETAL, target);
            c.emit_prism([cx - 0.018, 0.11, 0.32], [cx + 0.018, 0.15, 0.345], MCRN_ORANGE, target);
        }

        // Right-flank "juice" auto-injector manifold & braided umbilical feed
        c.emit_prism([0.20, -0.18, 0.28], [0.235, -0.12, 0.44], TITANIUM, target);
        c.emit_strut([0.218, -0.15, 0.44], [0.16, -0.16, 0.66], 0.009, COPPER_LINE, target);
    }
}
