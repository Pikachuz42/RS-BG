use std::collections::HashSet;
use std::sync::Once;

use windows::core::Interface;
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
};

static COM_INIT: Once = Once::new();

pub fn set_mute(pid: u32, mute: bool) -> Result<(), String> {
    if pid == 0 {
        return Err("Invalid process id.".into());
    }
    COM_INIT.call_once(|| unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
    });

    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|error| format!("Could not create audio device enumerator: {error}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|error| format!("Could not open the default audio device: {error}"))?;
        let manager: IAudioSessionManager2 = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|error| format!("Could not open the audio session manager: {error}"))?;
        let sessions = manager
            .GetSessionEnumerator()
            .map_err(|error| format!("Could not enumerate audio sessions: {error}"))?;
        let count = sessions
            .GetCount()
            .map_err(|error| format!("Could not count audio sessions: {error}"))?;

        for index in 0..count {
            let Ok(control) = sessions.GetSession(index) else {
                continue;
            };
            let Ok(control) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(session_pid) = control.GetProcessId() else {
                continue;
            };
            if session_pid != pid {
                continue;
            }
            let volume: ISimpleAudioVolume = control
                .cast()
                .map_err(|error| format!("Could not access the audio volume control: {error}"))?;
            volume
                .SetMute(mute, std::ptr::null())
                .map_err(|error| format!("Could not set the audio mute state: {error}"))?;
            return Ok(());
        }
    }

    Err(format!("No audio session found for process {pid}."))
}

pub struct AudioMute {
    users: std::collections::HashMap<isize, u32>,
    muted: HashSet<u32>,
}

impl AudioMute {
    pub fn new() -> Self {
        Self {
            users: std::collections::HashMap::new(),
            muted: HashSet::new(),
        }
    }

    pub fn add(&mut self, key: isize, pid: u32) {
        self.users.insert(key, pid);
    }

    pub fn remove(&mut self, key: isize) {
        self.users.remove(&key);
        self.sync(u32::MAX);
    }

    pub fn retain(&mut self, keys: &HashSet<isize>, foreground_pid: u32) {
        self.users.retain(|key, _| keys.contains(key));
        self.sync(foreground_pid);
    }

    pub fn is_active(&self) -> bool {
        !self.users.is_empty() || !self.muted.is_empty()
    }

    pub fn sync(&mut self, foreground_pid: u32) {
        let desired: HashSet<u32> = self
            .users
            .values()
            .copied()
            .filter(|pid| *pid != 0 && *pid != foreground_pid)
            .collect();

        let to_unmute: Vec<u32> = self
            .muted
            .iter()
            .copied()
            .filter(|pid| !desired.contains(pid))
            .collect();
        for pid in to_unmute {
            let _ = set_mute(pid, false);
            self.muted.remove(&pid);
        }

        for pid in desired {
            if !self.muted.contains(&pid) && set_mute(pid, true).is_ok() {
                self.muted.insert(pid);
            }
        }
    }
}

impl Drop for AudioMute {
    fn drop(&mut self) {
        for pid in self.muted.drain() {
            let _ = set_mute(pid, false);
        }
    }
}
