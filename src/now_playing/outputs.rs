use super::News;
use objc2_core_audio::*;
use std::{
    ffi::c_void,
    mem::size_of,
    ptr::{NonNull, null},
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

/// The sound moving and the headphones disconnecting are two events. This close together it's one
/// thing.
const TOGETHER: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(super) struct Outputs {
    on: Option<AudioObjectID>,
    /// Where it was before, and until when
    before: Option<(AudioObjectID, Instant)>,
}

impl Outputs {
    pub fn watch(tell: Sender<News>) -> Self {
        // never freed, the listener runs until exit
        let tell: *const Sender<News> = Box::leak(Box::new(tell));
        for what in [kAudioHardwarePropertyDevices, kAudioHardwarePropertyDefaultOutputDevice] {
            // SAFETY: `changed` gets the sender it expects, and that's never freed
            let status = unsafe {
                AudioObjectAddPropertyListener(
                    SYSTEM,
                    NonNull::from(&mut address(what)),
                    Some(changed),
                    tell.cast_mut().cast(),
                )
            };
            if status != 0 {
                log::warn!("can't tell when headphones disconnect: error {status}");
            }
        }
        Self { on: wireless(output()), before: None }
    }

    pub fn lost_headphones(&mut self) -> bool {
        self.changed(wireless(output()), &devices(), Instant::now())
    }

    /// The two events come in any order.
    fn changed(&mut self, on: Option<AudioObjectID>, connected: &[AudioObjectID], now: Instant) -> bool {
        if on != self.on
            && let Some(old) = self.on
        {
            self.before = Some((old, now));
        }
        self.on = on;
        let gone = |id| !connected.contains(&id);
        if self.on.is_some_and(gone) {
            self.on = None;
            return true;
        }
        match self.before {
            Some((_, moved)) if now.duration_since(moved) > TOGETHER => self.before = None,
            Some((id, _)) if gone(id) => {
                self.before = None;
                return true;
            }
            _ => {}
        }
        false
    }
}

const SYSTEM: AudioObjectID = kAudioObjectSystemObject as AudioObjectID;

/// Called on one of CoreAudio's threads.
unsafe extern "C-unwind" fn changed(
    _: AudioObjectID,
    _: u32,
    _: NonNull<AudioObjectPropertyAddress>,
    tell: *mut c_void,
) -> i32 {
    // SAFETY: it's the sender from `watch`
    let _ = unsafe { &*tell.cast::<Sender<News>>() }.send(News::Outputs);
    0
}

fn address(what: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        mSelector: what,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    }
}

fn output() -> Option<AudioObjectID> {
    read(SYSTEM, kAudioHardwarePropertyDefaultOutputDevice).first().copied().filter(|id| *id != 0)
}

fn devices() -> Vec<AudioObjectID> {
    read(SYSTEM, kAudioHardwarePropertyDevices)
}

fn wireless(device: Option<AudioObjectID>) -> Option<AudioObjectID> {
    let kinds = [kAudioDeviceTransportTypeBluetooth, kAudioDeviceTransportTypeBluetoothLE];
    device.filter(|id| read(*id, kAudioDevicePropertyTransportType).first().is_some_and(|k| kinds.contains(k)))
}

fn read(object: AudioObjectID, what: AudioObjectPropertySelector) -> Vec<u32> {
    let mut address = address(what);
    let at = NonNull::from(&mut address);
    let mut size = 0u32;
    // SAFETY: `size` is the room there is, then how much was written
    unsafe {
        if AudioObjectGetPropertyDataSize(object, at, 0, null(), NonNull::from(&mut size)) != 0 || size == 0 {
            return Vec::new();
        }
        let mut out = vec![0u32; size as usize / size_of::<u32>()];
        let room = NonNull::from(out.as_mut_slice()).cast();
        if AudioObjectGetPropertyData(object, at, 0, null(), NonNull::from(&mut size), room) != 0 {
            return Vec::new();
        }
        out.truncate(size as usize / size_of::<u32>());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PODS: AudioObjectID = 7;
    const SPEAKERS: AudioObjectID = 1;

    fn on_pods() -> Outputs {
        Outputs { on: Some(PODS), before: None }
    }

    #[test]
    fn headphones_disconnect() {
        let t = Instant::now();
        let mut o = on_pods();
        assert!(!o.changed(None, &[SPEAKERS, PODS], t), "sound moved first");
        assert!(o.changed(None, &[SPEAKERS], t + Duration::from_millis(200)));
        assert!(!o.changed(None, &[SPEAKERS], t + Duration::from_millis(300)));

        let mut o = on_pods();
        assert!(o.changed(Some(PODS), &[SPEAKERS], t), "the headphones went first");
        assert!(!o.changed(None, &[SPEAKERS], t));

        assert!(on_pods().changed(None, &[SPEAKERS], t), "both at once");
    }

    #[test]
    fn manual_output_switch() {
        let t = Instant::now();
        let mut o = on_pods();
        assert!(!o.changed(None, &[SPEAKERS, PODS], t));
        assert!(!o.changed(None, &[SPEAKERS], t + Duration::from_secs(60)), "put away later");
        assert!(!Outputs::default().changed(Some(PODS), &[SPEAKERS, PODS], t), "put on");
    }

    #[test]
    fn reads_outputs() {
        // CI has no sound devices
        assert!(output().is_none_or(|id| devices().contains(&id)));
    }
}
