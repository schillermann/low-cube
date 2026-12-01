use super::{
    FIRMAMENT_LUT_WGSL, FREE_QUAD_WGSL, MODULE_INSTANCE_WGSL, MONITOR_BLIT_WGSL, PACKED_QUAD_WGSL,
};

struct WgslInspection<'a> {
    label: &'a str,
    source: &'a str,
}

impl<'a> WgslInspection<'a> {
    const fn new(label: &'a str, source: &'a str) -> Self {
        Self { label, source }
    }

    fn verify(&self) -> wgpu::naga::Module {
        let module = wgpu::naga::front::wgsl::parse_str(self.source)
            .unwrap_or_else(|e| panic!("WGSL parse failed in {}: {}", self.label, e.emit_to_string(self.source)));
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("WGSL validation failed in {}: {e:?}", self.label));
        module
    }

    fn verify_early_z_preserved(&self) {
        let module = self.verify();
        let writes_depth = module.types.iter().any(|(_, ty)| match &ty.inner {
            wgpu::naga::TypeInner::Struct { members, .. } => members
                .iter()
                .any(|m| m.binding == Some(wgpu::naga::Binding::BuiltIn(wgpu::naga::BuiltIn::FragDepth))),
            _ => false,
        });
        assert!(
            !writes_depth,
            "{} must use vertex Reversed-Z without BuiltIn::FragDepth to preserve Hardware Early-Z",
            self.label
        );
    }
}

#[test]
fn test_all_five_wgsl_pipelines_pass_naga_full_validation() {
    for shader in [
        WgslInspection::new("packed_quad.wgsl", PACKED_QUAD_WGSL),
        WgslInspection::new("free_quad.wgsl", FREE_QUAD_WGSL),
        WgslInspection::new("module_instance.wgsl", MODULE_INSTANCE_WGSL),
    ] {
        shader.verify_early_z_preserved();
    }
    for shader in [
        WgslInspection::new("firmament_lut.wgsl", FIRMAMENT_LUT_WGSL),
        WgslInspection::new("monitor_blit.wgsl", MONITOR_BLIT_WGSL),
    ] {
        shader.verify();
    }
}
