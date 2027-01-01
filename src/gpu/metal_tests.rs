//! Exercise the Metal translator even on Windows. Driver compilation and
//! presentation are checked separately by the native macOS smoke test.
use naga::{AddressSpace, ImageClass, StorageAccess, TypeInner, back::msl, valid};

#[test]
fn backend_selection_matches_the_compiled_platform() {
    use super::backends;
    use wgpu::Backends as B;
    let native = if cfg!(target_os = "macos") {
        B::METAL
    } else if cfg!(windows) {
        B::VULKAN | B::DX12
    } else {
        B::VULKAN
    };
    assert_eq!(backends(&["--smoke".into()]).unwrap(), native);
    for (flag, api) in [("--metal", B::METAL), ("--vulkan", B::VULKAN), ("--dx12", B::DX12)] {
        assert_eq!(backends(&[flag.into()]).ok(), native.contains(api).then_some(api));
    }
    assert!(backends(&["--dx12".into(), "--vulkan".into()]).is_err());
}

#[test]
fn game_shaders_translate_to_metal() {
    let passes: &[&[&str]] = &[
        &["fft"],
        &["surface", "cloudfield", "sea"],
        &["temporal"],
        &["evolve"],
        &["assemble"],
        &["mip"],
        &["observatory", "sky"],
        &["foamtex"],
        &["surface", "probe"],
        &["noise3"],
        &["surface", "cloudfield", "air"],
        &["post"],
        &["scene", "studio", "stunt", "meridian", "lit"],
        &["scene", "capture"],
        &["effects"],
        &["overlay"],
    ];
    let mut count = 0;
    for &files in passes {
        let name = files.last().unwrap();
        let code = if *name == "overlay" {
            include_str!("../../shaders/overlay.wgsl").to_owned()
        } else {
            super::shader_source(files).unwrap()
        };
        let module = naga::front::wgsl::parse_str(&code)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&code)));
        let info = valid::Validator::new(
            valid::ValidationFlags::all(),
            valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&code)));
        let mut map = msl::EntryPointResourceMap::new();
        for (i, entry) in module.entry_points.iter().enumerate() {
            let mut resources = msl::EntryPointResources::default();
            let (mut buffers, mut textures, mut samplers) = (0, 0, 0);
            for (handle, var) in module.global_variables.iter() {
                let Some(binding) = var.binding else { continue };
                if info.get_entry_point(i)[handle].is_empty() {
                    continue;
                }
                let mut target = msl::BindTarget::default();
                match module.types[var.ty].inner {
                    TypeInner::Sampler { .. } => {
                        target.sampler = Some(msl::BindSamplerTarget::Resource(samplers));
                        samplers += 1;
                    }
                    TypeInner::Image { class, .. } => {
                        target.texture = Some(textures);
                        target.mutable = matches!(class, ImageClass::Storage { access, .. }
                            if access.contains(StorageAccess::STORE));
                        textures += 1;
                    }
                    _ => {
                        target.buffer = Some(buffers);
                        target.mutable = matches!(var.space, AddressSpace::Storage { access }
                            if access.contains(StorageAccess::STORE));
                        buffers += 1;
                    }
                }
                resources.resources.insert(binding, target);
            }
            assert!(buffers < 30 && textures <= 128 && samplers <= 16, "{name}");
            resources.sizes_buffer = Some(buffers);
            map.insert(entry.name.clone(), resources);
        }
        for lang_version in [(2, 4), (3, 0), (3, 1)] {
            let options = msl::Options {
                lang_version,
                per_entry_point_map: map.clone(),
                fake_missing_bindings: false,
                ..Default::default()
            };
            let (_, out) = msl::write_string(&module, &info, &options, &Default::default())
                .unwrap_or_else(|e| panic!("{name} MSL {lang_version:?}: {e}"));
            assert_eq!(out.entry_point_names.len(), module.entry_points.len());
            for result in out.entry_point_names {
                result.unwrap_or_else(|e| panic!("{name} MSL {lang_version:?}: {e}"));
            }
        }
        count += module.entry_points.len();
    }
    println!(
        "{} shader modules, {count} entry points, MSL 2.4 / 3.0 / 3.1",
        passes.len()
    );
}
