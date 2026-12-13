//! MirVM 0.61.2 adapter for playable bars and songs. The host supplies audio and a clock.
//! The compiler is optional. A player needs only the `mirvm` feature.
use crate::music::{self, Direction, Instrument, Measure, Transport, TransportHandle, Voice};
#[path = "import.rs"]
mod import;
pub use import::{ImportedBar, ImportedScore, MAX_MIRX_BYTES, open_score, sequence};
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

/// Keep the v1 meter/note ABI intact for old scores and hosts.
#[mirui::component]
#[mirui::native(namespace = "groove", component)]
#[derive(Clone, Copy)]
pub struct Timing {
    pub swing: u8,
    pub human: u8,
    pub repeats: u8,
}
impl Timing {
    fn feel(self) -> crate::feel::Feel {
        crate::feel::Feel {
            swing: self.swing.min(100),
            human: self.human.min(100),
            repeats: self.repeats.clamp(1, 8),
        }
    }
}
mirui::native_manifest! {
    pub GrooveApi;
    namespace = "groove";
    version = 1;
    types: [Timing];
    components: [Timing];
}

/// Newly mounted entities need their own playback signals, including after reload.
#[system(order=Animation)]
fn bind_module(
    clock: model!(Transport),
    bars: query!(Entity, Meter; without Measure;),
    notes: query!(Entity, Note; without Voice;),
    timings: query!(Timing),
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
            let mut voice = Voice::instrument(instrument, n.pitch.clamp(24, 96), n.gain.min(100));
            if let Some(t) = timings.get(entity) {
                voice.sound.feel = t.feel();
            }
            commands.insert(entity, voice);
        }
    }
}

#[view(component=Meter)]
fn meter_view() {}

/// Allow up to 127 score nodes including fully voiced rows. A custom
/// host can use this per-callback budget when configuring its own runtime.
pub const BAR_FUEL: u32 = 8192;

/// Install once in an app with default widgets, default systems and an AudioPlugin.
/// When configuring ModuleResourcesPlugin yourself, register ReflowApi and GrooveApi and use
/// [bind] instead.
pub fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> TransportHandle {
    let own_runtime = app.world.resource::<VmRuntime>().is_none();
    app.add_plugin(
        ModuleResourcesPlugin::new()
            .with_native_api::<ReflowApi>()
            .with_native_api::<GrooveApi>(),
    );
    if own_runtime && let Some(vm) = app.world.resource_mut::<VmRuntime>() {
        vm.fuel_budget = BAR_FUEL;
    }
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
        self.reload_module(app, &next)
    }
    /// Switch to another verified bar from [sequence].
    pub fn reload_module<B: Surface, F: RendererFactory<B>>(
        &self,
        app: &mut App<B, F>,
        next: &Module,
    ) -> Result<(), VmError> {
        VmRuntime::reload_module(&mut app.world, self.module, next)
    }
    /// Remove the marked subtree and free this module's runtime storage.
    pub fn unmount<B: Surface, F: RendererFactory<B>>(self, app: &mut App<B, F>) -> bool {
        VmRuntime::unmount(&mut app.world, self.mount)
            && VmRuntime::unload(&mut app.world, self.module)
    }
}

/// Compose the primary bar (the first bar of a song) under `parent`.
/// Use [sequence] and [mount_module] to control the playhead yourself.
pub fn mount<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    parent: Entity,
    bytes: impl Into<mirvm::ModuleBytes>,
) -> Result<MountedBar, VmError> {
    let module = Module::from_mirx(bytes)?;
    mount_module(app, parent, &module)
}

/// Compose one bar returned by [sequence].
pub fn mount_module<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    parent: Entity,
    module: &Module,
) -> Result<MountedBar, VmError> {
    let id = VmRuntime::instantiate_module(&mut app.world, module)?;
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
    score.validate().map_err(str::to_owned)?;
    if score.page >= score.count() {
        return Err("Invalid bar index".into());
    }
    import::encode(import::snapshot(score, lap), import::SOURCE)
}

/// Compile one complete pass starting on the first downbeat, independent of
/// the editor playhead. The editable score keeps its original orbit groups.
#[cfg(feature = "compiler")]
pub fn compile_song(score: &crate::score::Score) -> Result<Vec<u8>, String> {
    score.validate().map_err(str::to_owned)?;
    import::encode(score.clone(), import::SONG)
}
