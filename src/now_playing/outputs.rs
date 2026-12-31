//! Notices when the wireless headphones in use disconnect.

use super::News;
use objc2_core_audio::*;
use std::{
    ffi::c_void,
    mem::size_of,
    ptr::{NonNull, null},
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

/// Headphones that disconnect this soon after sound moved away from them are why it moved.
const TOGETHER: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(super) struct Outputs {
    /// The wireless headphones (or speaker) sound goes to, if it does.
    on: Option<AudioObjectID>,
    /// The ones it went to before, and until when.
    before: Option<(AudioObjectID, Instant)>,
}

impl Outputs {
    /// Starts sending `News::Outputs` when something changes.
    pub fn watch(tell: Sender<News>) -> Self {
        // Kept for as long as the program runs, as the listener is.
        let tell: *const Sender<News> = Box::leak(Box::new(tell));
        for what in [kAudioHardwarePropertyDevices, kAudioHardwarePropertyDefaultOutputDevice] {
            // Safety: `changed` gets the sender it expects, which is never freed.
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

    /// Whether the headphones in use have disconnected since the last time.
    pub fn lost_headphones(&mut self) -> bool {
        self.changed(wireless(output()), &devices(), Instant::now())
    }

    /// The same for sound now going to `on`, with these devices connected. A device going and sound
    /// moving to another one are reported apart, in any order.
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

/// Runs on a thread of the sound system's.
unsafe extern "C-unwind" fn changed(
    _: AudioObjectID,
    _: u32,
    _: NonNull<AudioObjectPropertyAddress>,
    tell: *mut c_void,
) -> i32 {
    // Safety: it's the sender from `watch`.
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

/// The device sound goes to.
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

/// A property made of 32-bit numbers. Empty if it can't be read.
fn read(object: AudioObjectID, what: AudioObjectPropertySelector) -> Vec<u32> {
    let mut address = address(what);
    let at = NonNull::from(&mut address);
    let mut size = 0u32;
    // Safety: `size` says how much room there is, and afterwards how much of it was filled.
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
    fn disconnecting_is_noticed_once_in_any_order() {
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
    fn switching_outputs_by_hand_plays_on() {
        let t = Instant::now();
        let mut o = on_pods();
        assert!(!o.changed(None, &[SPEAKERS, PODS], t));
        assert!(!o.changed(None, &[SPEAKERS], t + Duration::from_secs(60)), "put away later");
        assert!(!Outputs::default().changed(Some(PODS), &[SPEAKERS, PODS], t), "put on");
    }

    #[test]
    fn this_macs_outputs_can_be_read() {
        // Machines without sound (CI's) have no devices at all.
        assert!(output().is_none_or(|id| devices().contains(&id)));
    }
}
