//! The fallback (software) adapter that `render_to_image` falls back to exists, and gives a
//! device. On CI (windows-latest, which has no GPU) that adapter is WARP, through DirectX 12.
//!
//! Not ignored, unlike the acceptance tests: it calls wgpu directly, so it runs from the
//! scaffold on and shows on CI whether AC #1 can hold there.

use formsim_render::wgpu;

#[test]
fn the_fallback_adapter_exists_and_gives_a_device() {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::PRIMARY;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        force_fallback_adapter: true,
        ..Default::default()
    }))
    .unwrap_or_else(|error| panic!("no fallback adapter on the primary backends: {error}"));
    let info = adapter.get_info();
    eprintln!(
        "the fallback adapter: {} ({:?}, {:?})",
        info.name, info.backend, info.device_type
    );
    assert_eq!(
        info.device_type,
        wgpu::DeviceType::Cpu,
        "the fallback adapter is a software one: {info:?}"
    );
    let (device, _queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("formsim-render adapter test"),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .unwrap_or_else(|error| {
        panic!(
            "the fallback adapter {} gives no device: {error}",
            info.name
        )
    });
    assert!(
        device.limits().max_texture_dimension_2d >= 2048,
        "{:?}",
        device.limits()
    );
}
