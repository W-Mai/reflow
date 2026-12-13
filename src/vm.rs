//! MirVM 0.61.2 adapter for a playable bar. The host supplies audio and a clock.
//! The compiler is optional. A player needs only the `mirvm` feature.
use crate::music::{self, Direction, Instrument, Measure, Transport, TransportHandle, Voice};
#[path = "import.rs"]
mod import;
pub use import::{ImportedBar, open_score};
use mirui::prelude::*;
use mirvm::{Module, ModuleResourcesPlugin, VmError, VmRuntime};

/// Data-only extension components form the ABI. Signals stay in the host.
#[mirui::component]
#[mirui::native(namespace = "reflow", component)]
#[derive(Clone, Copy)]
pub struct Meter {
    pub bpm: u16,
    pub beats: u8,
    pub direction: u8,
}

#[mirui::component]
#[mirui::native(namespace = "reflow", component)]
#[derive(Clone, Copy)]
pub struct Note {
    pub instrument: u8,
    pub pitch: u8,
    pub gain: u8,
}

mirui::native_manifest! {
    pub ReflowApi;
    namespace = "reflow";
    version = 1;
    types: [Meter, Note];
    components: [Meter, Note];
}

/// Newly mounted entities need their own playback signals, including after reload.
#[system(order=Animation)]
fn bind_module(
    clock: model!(Transport),
    bars: query!(Entity, Meter; without Measure;),
    notes: query!(Entity, Note; without Voice;),
    commands: commands!(),
) {
    for (entity, spec) in bars {
        let direction = match spec.direction {
            1 => Direction::Down,
            2 => Direction::Left,
            3 => Direction::Up,
            _ => Direction::Right,
        };
        clock.configure(spec.bpm, spec.beats, direction);
        clock.restart();
        commands.insert(entity, Measure);
    }
    for (entity, n) in notes {
        if let Some(&instrument) = Instrument::ALL.get(usize::from(n.instrument)) {
            commands.insert(
                entity,
                Voice::instrument(instrument, n.pitch.clamp(24, 96), n.gain.min(100)),
            );
        }
    }
}

#[view(component=Meter)]
fn meter_view() {}

/// Install once in an app with default widgets, default systems and an AudioPlugin.
/// When configuring ModuleResourcesPlugin yourself, register ReflowApi and use
/// [bind] instead.
pub fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {
    app.add_plugin(ModuleResourcesPlugin::new().with_native_api::<ReflowApi>());
    bind(app)
}

/// Connect the VM components to the host music system. Use one player per app.
pub fn bind<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {
    let clock = music::install(app);
    app.with_widget(meter_view::view().with_systems([bind_module::system(clock.clone())]));
    clock
}

/// The two IDs can also be used with MirVM's reload and unmount APIs.
pub struct MountedBar {
    pub module: mirvm::ModuleId,
    pub mount: mirvm::MountId,
}

impl MountedBar {
    /// Replace the current score in place. An invalid package leaves the old bar mounted.
    pub fn reload<B: Surface, F: RendererFactory<B>>(
        &self,
        app: &mut App<B, F>,
        bytes: impl Into<mirvm::ModuleBytes>,
    ) -> Result<(), VmError> {
        let next = Module::from_mirx(bytes)?;
        VmRuntime::reload_module(&mut app.world, self.module, &next)
    }
    /// Remove the marked subtree and free this module's runtime storage.
    pub fn unmount<B: Surface, F: RendererFactory<B>>(self, app: &mut App<B, F>) -> bool {
        VmRuntime::unmount(&mut app.world, self.mount)
            && VmRuntime::unload(&mut app.world, self.module)
    }
}

/// Load a verified MIRX bundle and compose its exported `bar` under `parent`.
pub fn mount<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    parent: Entity,
    bytes: impl Into<mirvm::ModuleBytes>,
) -> Result<MountedBar, VmError> {
    let module = Module::from_mirx(bytes)?;
    let id = VmRuntime::instantiate_module(&mut app.world, &module)?;
    match VmRuntime::mount(&mut app.world, parent, id, "bar", &[]) {
        Ok(mount) => Ok(MountedBar { module: id, mount }),
        Err(error) => {
            VmRuntime::unload(&mut app.world, id);
            Err(error)
        }
    }
}

/// Compile the selected bar with the current orbit order into an in-memory MIRX bundle.
#[cfg(feature = "compiler")]
pub fn compile(score: &crate::score::Score, lap: u32) -> Result<Vec<u8>, String> {
    use mirui::api::NativeApi;
    score.validate().map_err(str::to_owned)?;
    if score.page >= score.count() {
        return Err("Invalid bar index".into());
    }
    let output = mircc::Compiler::new()
        .with_module_name("reflow_bar")
        .with_api(ReflowApi::description())
        .compile_str(&crate::export::module_source(score, lap))
        .map_err(|err| format!("{err:?}"))?;
    let bytes = mirvm::ModulePackage::new(output.mrvm_bytes)
        .encode_mirx()
        .map_err(|err| format!("{err:?}"))?;
    import::encode(bytes, score, lap)
}
