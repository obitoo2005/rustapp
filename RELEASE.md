# Island Desktop 0.1.0 • unsigned preview

Native Windows x64 preview with Direct2D, DirectWrite, Win32 appbars, a recovery process and local profiles. Choose Light, Dark or Automatic from View. Both presets have light and dark screenshot coverage, including Control Center. The pointer highlight is opt-in. The dock and detached controls use a custom C++20 refraction effect for Island wallpaper. Other windows show through with transparency only. No signing credentials are used. The archive includes the exact source revision in COMMIT.txt. Each successful package job supplies SHA256SUMS.txt, a separate symbols archive and evidence logs.

## Design and motion

This build adds draggable Island tabs, animated magnification, a quick appearance editor, calendar artwork driven by the Windows date, revised 48-icon artwork and a native optical pass over Island content. Rust owns desktop integration, interaction state and recovery. C++20 handles optical sampling, springs, dock layout, shared Direct2D materials and control symbols. The detailed settings editor, context menus and system pages still use Windows controls.

See interaction.webp for the desktop motion sequence and glass-detail.webp for unscaled crops. Frames use synthetic data in the hosted tests. The recorded interval represents scripted time. Live input, display synchronization and mixed-DPI smoothness require Windows 11 validation.

## Provider availability

| Capability | Implementation |
| --- | --- |
| Default endpoint volume and mute | Direct Core Audio control with bounded refresh |
| Brightness | WMI on supported panels, otherwise Windows display settings |
| Music | Windows media sessions, cover art, transport and seek when exposed |
| Timers, focus timer, voice notes, HTTPS transfers | App-owned actions and progress |
| Network, battery, permitted radios, clock | Read-only Windows state |
| Forecast | Optional Open-Meteo city lookup, conditions, temperature and daily range |
| Wi-Fi, Bluetooth, projection, system Focus, airplane mode, lighting, power and output selection | Windows settings handoff, subject to device and edition |
| Calls, message actions, calendar meetings, incoming files, screen sharing, earbud batteries and navigation | No provider connected in the unsigned package. Open the source app through Apps. No fake controls. |
| Notifications | Optional compile-time reader requires an already authorized packaged identity. Disabled in the portable and installer build. |

## Verification matrix

The evidence artifact for each revision contains the actual test output. The following desktop scenarios remain **unverified** on Windows 11 until interactive testing. Passing pieces of these scenarios do not establish an end-to-end pass.

| Scenario | Automated evidence | Remaining verification |
| --- | --- | --- |
| First run | Faults at each journal boundary, double rollback with an in-memory desktop | Trial, real appbars, crashes, hangs, wallpaper ownership, taskbar changes |
| Hover and input | Synthetic clock and 100 interruption-free open/close cycles | Touch, focus, menu capture, rapid physical reversal |
| Concurrent activity | Synthetic priority and dismissal test | Live call support unavailable, device and transfer interaction unverified |
| Controls | Offscreen Controls and detached panel frames | External changes, Bluetooth denial, endpoint loss |
| Apps and profiles | 48 icon checks, search aliases, malformed imports and profile round-trip | Installed app launch, persistence and drag on a client machine |
| Displays | Offscreen frames at 100%, 125%, 150%, 200% | Physical displays, unplug, portrait, remote desktop and fullscreen |
| Accessibility | Hit names and minimum bounds on fixture frames | Screen reader, complete UI Automation, RTL and high contrast |
| Resource use | 100 offscreen release cycles and preview process samples. Release validation adds a five-minute idle sample | Hardware measurements, memory growth, handles and GPU usage |
| Packaging | Installed file and artwork hashes, responsive preview launch, two recovery invocations and removal on disposable hosted runner | Windows 11 client installation and SmartScreen |

See `frames.json` for offscreen draw times and handle counts. The release workflow also records `idle.json` with one-minute samples and average CPU across five minutes. A null private working set means the runner did not expose that counter. Neither workload activates the shell. Windows 11 targets pending measurement include 80 MiB total private working set after 60 seconds, separate private bytes, 0.5% total CPU over five minutes, 1 s cold launch, 50 ms response after dwell, 60 fps, p95 frame times and dropped frames over 100 cycles. Hosted offscreen frames cannot verify these targets. Thin LTO has not been benchmarked against other modes.

## Scope of this preview

Standard mode runs for the current session on one selected monitor. The desktop file list is preview-only. The calendar renders a live month grid. Dock previews use DWM when available. Settings use native controls, while the rendered Island has keyboard navigation without a full UI Automation tree. Some customization, provider permissions and imported asset manifests are limited. The portable profile importer rejects nonempty asset manifests. Simultaneous independent docks, per-application and virtual desktop rules, and managed shell replacement are unavailable. Do not deploy as a managed replacement shell.
