pub const COCKPIT_SCREEN_WGSL: &str = include_str!("cockpit_screen.wgsl");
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

/// Read-only Naga IR probe checking whether a struct member uses `@interpolate(flat)` (`2` private fields).
struct FlatLocationMember<'a> {
    module: &'a wgpu::naga::Module,
    name: &'a str,
}

impl<'a> FlatLocationMember<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(module: &'a wgpu::naga::Module, name: &'a str) -> Self {
        Self { module, name }
    }

    fn flat(&self) -> bool {
        self.module.types.iter().any(|(_, ty)| match &ty.inner {
            wgpu::naga::TypeInner::Struct { members, .. } => members.iter().any(|m| {
                m.name.as_deref() == Some(self.name)
                    && matches!(
                        m.binding,
                        Some(wgpu::naga::Binding::Location {
                            interpolation: Some(wgpu::naga::Interpolation::Flat),
                            ..
                        })
                    )
            }),
            _ => false,
        })
    }
}

/// Fail-fast `WgslProgram` decorator verifying that the shader's `glow` and `holo` discriminants use `@interpolate(flat)` (`1` private field).
#[derive(Clone, Copy, Debug)]
pub struct FlatGlowWgsl<P> {
    origin: P,
}

impl<P> FlatGlowWgsl<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P) -> Self {
        Self { origin }
    }
}

impl<P: WgslProgram> WgslProgram for FlatGlowWgsl<P> {
    fn assemble(&self) -> String {
        let source = self.origin.assemble();
        let module = wgpu::naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|e| panic!("FlatGlowWgsl parse failed: {}", e.emit_to_string(&source)));
        assert!(
            FlatLocationMember::new(&module, "glow").flat()
                && FlatLocationMember::new(&module, "holo").flat(),
            "free-quad shader must pass per-quad glow and holo discriminants with @interpolate(flat) to prevent perspective ULP drift"
        );
        source
    }
}

#[cfg(test)]
mod tests;
