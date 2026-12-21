#![windows_subsystem = "windows"]
use island::recovery::*;
use windows::{
    Win32::{System::Com::*, UI::WindowsAndMessaging::*},
    core::*,
};
fn main() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut args = std::env::args().skip(1);
        let cmd = args.next();
        let result = if cmd.as_deref() == Some("--watch") {
            watchdog(args.next().and_then(|x| x.parse().ok()).unwrap_or(0))
        } else {
            request_exit()
        };
        if result.is_err() {
            if cmd.is_none() {
                MessageBoxW(
                    None,
                    w!(
                        "Could not finish restoring. Reconnect any removed display, close Island and retry. Your recovery journal is retained."
                    ),
                    w!("Island recovery"),
                    MB_ICONERROR,
                );
            }
            std::process::exit(1)
        }
        CoUninitialize();
    }
}
