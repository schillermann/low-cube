pub const FIRMAMENT_LUT_WGSL: &str = include_str!("firmament_lut.wgsl");
pub const FREE_QUAD_WGSL: &str = include_str!("free_quad.wgsl");
pub const MODULE_INSTANCE_WGSL: &str = include_str!("module_instance.wgsl");
pub const MONITOR_BLIT_WGSL: &str = include_str!("monitor_blit.wgsl");
pub const PACKED_QUAD_WGSL: &str = include_str!("packed_quad.wgsl");
pub const RADIANCE_OPTICS_WGSL: &str = include_str!("radiance_optics.wgsl");

/// Focused contract assembling a complete WGSL shader source via composable Yegor decorators.
pub trait WgslProgram {
    fn assemble(&self) -> String;
}

/// Core embedded WGSL shader module (`1` private field).
#[derive(Clone, Copy, Debug)]
pub struct EmbeddedWgsl {
    source: &'static str,
}

impl EmbeddedWgsl {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(source: &'static str) -> Self {
        Self { source }
    }
}

impl WgslProgram for EmbeddedWgsl {
    fn assemble(&self) -> String {
        self.source.to_owned()
    }
}

/// Yegor `WgslProgram` decorator prepending shared radiance, shadow, and AgX optics to a stage shader (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct RadianceOpticsWgsl<P> {
    origin: P,
    optics: &'static str,
}

impl<P> RadianceOpticsWgsl<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, optics: &'static str) -> Self {
        Self { origin, optics }
    }

    pub const fn solar(origin: P) -> Self {
        Self::new(origin, RADIANCE_OPTICS_WGSL)
    }
}

impl<P: WgslProgram> WgslProgram for RadianceOpticsWgsl<P> {
    fn assemble(&self) -> String {
        let body = self.origin.assemble();
        let mut combined = String::with_capacity(self.optics.len() + body.len() + 1);
        combined.push_str(self.optics);
        combined.push('\n');
        combined.push_str(&body);
        combined
    }
}

#[cfg(test)]
mod tests;
