use crate::model::{Action, Activity, Profile, elapsed};
use crate::paint::Pixels;
use crate::{home, now};
use std::{
    ptr::null,
    sync::mpsc::{self, Receiver, SyncSender},
    time::Duration,
};
use windows::{
    Devices::Radios::*,
    Media::Control::*,
    Networking::Connectivity::*,
    Storage::Streams::DataReader,
    Win32::{
        Foundation::*,
        Media::{
            Audio::{Endpoints::IAudioEndpointVolume, *},
            Multimedia::mciSendStringW,
        },
        System::{Com::*, Power::*, WinRT::*},
    },
    core::*,
};

#[derive(Clone, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub pos: u64,
    pub length: u64,
    pub toggle: bool,
    pub prev: bool,
    pub next: bool,
    pub seek: bool,
}
#[derive(Default, Clone)]
pub struct Snapshot {
    pub track: Option<Track>,
    pub network: String,
    pub battery: String,
    pub volume: Option<u32>,
    pub muted: bool,
    pub wifi: String,
    pub bluetooth: String,
    pub notices: Vec<Activity>,
    pub recording: Option<u64>,
    pub status: String,
}
#[derive(Clone, Debug)]
pub enum Request {
    Refresh,
    Configure(Box<Profile>),
    Volume(u32),
    Mute,
    Toggle,
    Next,
    Previous,
    Seek(f32),
    Record,
    Save,
    Shutdown,
}
pub struct Update {
    pub state: Snapshot,
    pub art: Option<Pixels>,
}
pub struct Service {
    pub tx: SyncSender<Request>,
    pub rx: Receiver<Update>,
    stopped: Receiver<()>,
}
fn endpoint() -> Result<IAudioEndpointVolume> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)
    }
}
type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;
fn cover(
    data: &GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Result<Option<Pixels>> {
    let stream = data.Thumbnail()?.OpenReadAsync()?.get()?;
    let size = stream.Size()?;
    if size == 0 || size > 3_000_000 {
        return Ok(None);
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let len = reader.LoadAsync(size as u32)?.get()?;
    let mut b = vec![0; len as usize];
    reader.ReadBytes(&mut b)?;
    Ok(Pixels::decode(&b, 360).map(|art| art.rounded(0.14)))
}
fn track(s: &Session, previous: &str, art: &mut Option<Pixels>) -> Result<Track> {
    let data = s.TryGetMediaPropertiesAsync()?.get()?;
    let title = data.Title()?.to_string();
    if title != previous {
        *art = cover(&data).ok().flatten()
    }
    let info = s.GetPlaybackInfo()?;
    let controls = info.Controls()?;
    let playing =
        info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let mut pos = 0;
    let mut length = 0;
    if let Ok(t) = s.GetTimelineProperties() {
        length = t.EndTime()?.Duration.max(0) as u64 / 10_000_000;
        pos = t.Position()?.Duration.max(0) as u64 / 10_000_000;
        if playing && length > 0 {
            let then =
                (t.LastUpdatedTime()?.UniversalTime / 10_000_000 - 11644473600).max(0) as u64;
            if then > 0 {
                pos = (pos + now().saturating_sub(then)).min(length)
            }
        }
    }
    Ok(Track {
        title,
        artist: data.Artist()?.to_string(),
        playing,
        pos,
        length,
        toggle: controls.IsPlayPauseToggleEnabled()?,
        prev: controls.IsPreviousEnabled()?,
        next: controls.IsNextEnabled()?,
        seek: controls.IsPlaybackPositionEnabled()?,
    })
}
fn radios(out: &mut Snapshot) -> Result<()> {
    for radio in Radio::GetRadiosAsync()?.get()? {
        let dest = match radio.Kind()? {
            RadioKind::WiFi => &mut out.wifi,
            RadioKind::Bluetooth => &mut out.bluetooth,
            _ => continue,
        };
        *dest = match radio.State()? {
            RadioState::On => "On",
            RadioState::Off => "Off",
            RadioState::Disabled => "Disabled",
            _ => "Unknown",
        }
        .into();
    }
    Ok(())
}
fn network() -> Result<String> {
    let p = NetworkInformation::GetInternetConnectionProfile()?;
    Ok(match p.GetNetworkConnectivityLevel()? {
        NetworkConnectivityLevel::InternetAccess => p.ProfileName()?.to_string(),
        NetworkConnectivityLevel::None => "Offline".into(),
        _ => "Local only".into(),
    })
}
pub fn battery() -> String {
    unsafe {
        let mut s = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut s).is_err()
            || s.BatteryLifePercent > 100
            || s.BatteryFlag & 128 != 0
        {
            return String::new();
        }
        format!(
            "{}{}%",
            if s.BatteryFlag & 8 != 0 { "⚡ " } else { "" },
            s.BatteryLifePercent
        )
    }
}
fn record(command: &str) -> Result<()> {
    if unsafe { mciSendStringW(&HSTRING::from(command), None, None) } == 0 {
        Ok(())
    } else {
        Err(E_FAIL.into())
    }
}
fn stop_recording(start: u64) -> Result<()> {
    let path = home().join("Recordings");
    std::fs::create_dir_all(&path).map_err(|_| Error::from(E_FAIL))?;
    record("stop voice")?;
    record(&format!(
        "save voice \"{}\"",
        path.join(format!("Voice-{start}.wav")).display()
    ))?;
    record("close voice")
}
fn process(req: &Request, session: Option<&Session>, s: &mut Snapshot) -> Result<()> {
    let current = || session.ok_or_else(|| Error::from(E_FAIL));
    match req {
        Request::Mute => unsafe {
            let e = endpoint()?;
            e.SetMute(!e.GetMute()?.as_bool(), null())?;
        },
        Request::Volume(v) => unsafe {
            endpoint()?.SetMasterVolumeLevelScalar((*v).min(100) as f32 / 100., null())?;
        },
        Request::Toggle => {
            if !current()?.TryTogglePlayPauseAsync()?.get()? {
                return Err(E_FAIL.into());
            }
        }
        Request::Previous => {
            current()?.TrySkipPreviousAsync()?.get()?;
        }
        Request::Next => {
            current()?.TrySkipNextAsync()?.get()?;
        }
        Request::Seek(f) => {
            if let Some(t) = &s.track
                && t.seek
            {
                current()?
                    .TryChangePlaybackPositionAsync((t.length as f32 * f * 10_000_000.) as i64)?
                    .get()?;
            }
        }
        Request::Record if s.recording.is_none() => {
            record("open new type waveaudio alias voice")?;
            if record("record voice").is_err() {
                let _ = record("close voice");
                return Err(E_ACCESSDENIED.into());
            }
            s.recording = Some(now());
        }
        Request::Save => {
            if let Some(t) = s.recording {
                stop_recording(t)?;
                s.recording = None;
                s.status = "Saved in IslandDesktop / Recordings".into()
            }
        }
        _ => {}
    }
    Ok(())
}
#[cfg(feature = "communications")]
fn notices(p: &Profile) -> Result<Vec<Activity>> {
    use windows::UI::Notifications::{Management::*, *};
    let listener = UserNotificationListener::Current()?;
    if listener.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed {
        return Err(E_ACCESSDENIED.into());
    }
    let mut out = Vec::new();
    for n in listener
        .GetNotificationsAsync(NotificationKinds::Toast)?
        .get()?
    {
        let app = n.AppInfo()?.DisplayInfo()?.DisplayName()?.to_string();
        if !p.allow.contains(&app) {
            continue;
        }
        let text = n
            .Notification()?
            .Visual()?
            .GetBinding(&KnownNotificationBindings::ToastGeneric()?)?
            .GetTextElements()?;
        if text.Size()? == 0 {
            continue;
        }
        let title = text.GetAt(0)?.Text()?.to_string();
        let id = format!("notice:{app}:{title}");
        if out.iter().any(|a: &Activity| a.id == id) {
            continue;
        }
        out.push(Activity {
            id,
            provider: app.clone(),
            timestamp: n.CreationTime()?.UniversalTime.max(0) as u64 / 10_000_000,
            priority: 35,
            private: true,
            label: app.clone(),
            detail: title,
            actions: vec![Action::Open(app)],
        });
        if out.len() >= 12 {
            break;
        }
    }
    Ok(out)
}
impl Service {
    pub fn start(mut p: Profile) -> Self {
        let (tx, input) = mpsc::sync_channel(16);
        let (output, rx) = mpsc::sync_channel(2);
        let (finished, stopped) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let mut s = Snapshot::default();
            let mut manager: Option<Manager> = None;
            let mut session = None;
            let mut last = 0;
            loop {
                let request = match input.recv_timeout(Duration::from_secs(
                    if s.track.is_some() || s.recording.is_some() {
                        1
                    } else {
                        3
                    },
                )) {
                    Ok(r) => r,
                    Err(mpsc::RecvTimeoutError::Timeout) => Request::Refresh,
                    Err(_) => break,
                };
                if matches!(request, Request::Shutdown) {
                    break;
                }
                s.status.clear();
                if let Request::Configure(new) = &request {
                    p = *new.clone();
                    last = 0;
                    s.notices.clear()
                }
                if process(&request, session.as_ref(), &mut s).is_err() {
                    s.status = "Action unavailable • Check Windows permissions".into()
                }
                if now().saturating_sub(last) >= 10 {
                    last = now();
                    s.network = network().unwrap_or_else(|_| "Network".into());
                    s.battery = battery();
                    s.wifi.clear();
                    s.bluetooth.clear();
                    if p.radios {
                        let _ = radios(&mut s);
                    }
                }
                s.volume = None;
                if p.audio
                    && let Ok(e) = endpoint()
                {
                    unsafe {
                        s.volume = e
                            .GetMasterVolumeLevelScalar()
                            .ok()
                            .map(|v| (v * 100.).round() as u32);
                        s.muted = e.GetMute().is_ok_and(|v| v.as_bool());
                    }
                }
                let mut art = None;
                if p.media && !p.presentation {
                    if manager.is_none() {
                        manager = Manager::RequestAsync().and_then(|op| op.get()).ok()
                    }
                    session = manager.as_ref().and_then(|m| m.GetCurrentSession().ok());
                    let old = s.track.as_ref().map_or("", |t| t.title.as_str());
                    s.track = session.as_ref().and_then(|x| track(x, old, &mut art).ok());
                } else {
                    s.track = None;
                    session = None;
                    manager = None
                }
                #[cfg(feature = "communications")]
                if p.notifications && !p.presentation {
                    s.notices = notices(&p).unwrap_or_default();
                }
                if output
                    .send(Update {
                        state: s.clone(),
                        art,
                    })
                    .is_err()
                {
                    break;
                }
            }
            if let Some(start) = s.recording {
                let _ = stop_recording(start);
            }
            drop(session);
            drop(manager);
            let _ = finished.send(());
            unsafe {
                RoUninitialize();
            }
        });
        let _ = tx.try_send(Request::Refresh);
        Self { tx, rx, stopped }
    }
    pub fn finish(&self) {
        let until = std::time::Instant::now() + Duration::from_secs(5);
        let mut sent = false;
        while std::time::Instant::now() < until {
            while self.rx.try_recv().is_ok() {}
            if !sent {
                sent = self.tx.try_send(Request::Shutdown).is_ok()
            }
            if !matches!(
                self.stopped.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                break;
            }
        }
    }
}
pub fn activities(s: &Snapshot, timers: &[crate::model::Timer], time: u64) -> Vec<Activity> {
    let mut a = s.notices.clone();
    if let Some(t) = &s.track {
        a.push(Activity {
            id: "media".into(),
            provider: "Media".into(),
            timestamp: 0,
            priority: 10,
            private: true,
            label: t.title.clone(),
            detail: if t.playing { "Playing" } else { "Paused" }.into(),
            actions: vec![Action::Media],
        })
    }
    if let Some(start) = s.recording {
        a.push(Activity {
            id: "record".into(),
            provider: "Microphone".into(),
            timestamp: start,
            priority: 90,
            private: false,
            label: "Recording".into(),
            detail: elapsed(time.saturating_sub(start)),
            actions: vec![Action::Stop],
        })
    }
    for t in timers {
        a.push(Activity {
            id: t.id.to_string(),
            provider: "Timer".into(),
            timestamp: t.id,
            priority: if t.remaining(time) == 0 { 85 } else { 60 },
            private: false,
            label: t.title.clone(),
            detail: elapsed(t.remaining(time)),
            actions: vec![Action::Toggle(t.id), Action::Cancel(t.id)],
        })
    }
    a
}
