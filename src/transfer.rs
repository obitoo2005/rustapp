use crate::{home, now};
use std::{
    ffi::c_void,
    io::Write,
    ptr::{null, null_mut},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};
use windows::{
    Win32::Networking::WinHttp::*,
    core::{HSTRING, PCWSTR, w},
};
struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Self, String> {
        if p.is_null() {
            Err("Connection unavailable".into())
        } else {
            Ok(Self(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}
fn header(h: &Handle, n: u32) -> Option<u32> {
    let mut v = 0u32;
    let mut size = 4;
    unsafe {
        WinHttpQueryHeaders(
            h.0,
            n | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut v as *mut u32).cast()),
            &mut size,
            null_mut(),
        )
    }
    .ok()
    .map(|_| v)
}
fn request(
    url: &str,
    mut consume: impl FnMut(&[u8], Option<u32>) -> Result<(), String>,
) -> Result<(), String> {
    let u = url.strip_prefix("https://").ok_or("HTTPS links only")?;
    let (host, path) = u.split_once('/').ok_or("Include a URL path")?;
    if !host.contains('.')
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        || path.chars().any(char::is_control)
    {
        return Err("Invalid address".into());
    }
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("Island/1"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 5000, 8000, 8000, 12000).map_err(|e| e.to_string())?;
        let connection = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let req = Handle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &HSTRING::from(format!("/{path}")),
            PCWSTR::null(),
            PCWSTR::null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(req.0, None, None, 0, 0, 0)
            .and_then(|_| WinHttpReceiveResponse(req.0, null_mut()))
            .map_err(|e| e.to_string())?;
        if header(&req, WINHTTP_QUERY_STATUS_CODE) != Some(200) {
            return Err("Server rejected request".into());
        }
        let length = header(&req, WINHTTP_QUERY_CONTENT_LENGTH);
        let mut buf = [0u8; 65536];
        let mut count = 0u64;
        loop {
            let mut n = 0;
            WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n)
                .map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            consume(&buf[..n as usize], length)?;
            count += n as u64;
        }
        if length.is_some_and(|l| count != l as u64) {
            return Err("Incomplete response".into());
        }
    }
    Ok(())
}
#[derive(Clone, Default)]
pub struct Download {
    pub control: Arc<AtomicU8>,
    pub progress: Arc<Mutex<String>>,
}
impl Download {
    pub fn start(url: String) -> Self {
        let task = Self::default();
        let d = task.clone();
        std::thread::spawn(move || {
            let dir = home().join("Downloads");
            let stamp = now();
            let tmp = dir.join(format!("{stamp}.part"));
            let result = (|| -> Result<(), String> {
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let mut file = std::fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
                let mut done = 0u64;
                let r = request(&url, |b, len| {
                    while d.control.load(Ordering::Relaxed) == 1 {
                        std::thread::sleep(Duration::from_millis(150))
                    }
                    if d.control.load(Ordering::Relaxed) == 2 {
                        return Err("Cancelled".into());
                    }
                    file.write_all(b).map_err(|e| e.to_string())?;
                    done += b.len() as u64;
                    *d.progress.lock().unwrap() = match len {
                        Some(n) if n > 0 => format!("{}%", done * 100 / n as u64),
                        _ => format!("{} KiB", done / 1024),
                    };
                    Ok(())
                });
                drop(file);
                if r.is_err() {
                    let _ = std::fs::remove_file(&tmp);
                    return r;
                }
                // Never launch downloads or trust a remote extension.
                let dest = dir.join(format!("Download-{stamp}.bin"));
                std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
                let _ = std::fs::write(
                    format!("{}:Zone.Identifier", dest.display()),
                    "[ZoneTransfer]\r\nZoneId=3\r\n",
                );
                Ok(())
            })();
            *d.progress.lock().unwrap() =
                result.err().unwrap_or_else(|| "Saved • Open folder".into());
            d.control.store(3, Ordering::Release);
        });
        task
    }
    pub fn state(&self) -> u8 {
        self.control.load(Ordering::Acquire)
    }
    pub fn set(&self, v: u8) {
        self.control.store(v, Ordering::Release)
    }
}
fn json(url: &str) -> Option<serde_json::Value> {
    let mut buf = vec![];
    request(url, |data, _| {
        if buf.len() + data.len() > 1_048_576 {
            return Err("Response too large".into());
        }
        buf.extend(data);
        Ok(())
    })
    .ok()?;
    serde_json::from_slice(&buf).ok()
}
pub fn weather(city: &str, fahrenheit: bool) -> Option<String> {
    let q = city
        .bytes()
        .map(|b| format!("%{b:02X}"))
        .collect::<String>();
    let result = json(&format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={q}&count=1"
    ))?;
    let r = &result["results"][0];
    let (lat, lon) = (r["latitude"].as_f64()?, r["longitude"].as_f64()?);
    let unit = if fahrenheit { "fahrenheit" } else { "celsius" };
    let result = json(&format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m&temperature_unit={unit}"
    ))?;
    Some(format!(
        "{:.0}°{}  {}",
        result["current"]["temperature_2m"].as_f64()?,
        if fahrenheit { "F" } else { "C" },
        r["name"].as_str()?
    ))
}
