# Island Desktop for Windows 11 x64

Island is an unsigned native Rust and C++20 desktop preview. Explorer stays running. Get the installer or portable ZIP from a successful [Windows run](https://github.com/obitoo2005/rustapp/actions/workflows/ci.yml). Keep the portable folder together, including restore.exe. The application never needs to run as administrator.

## First launch

The work area opens in preview. Choose **Sunset coast** for the widget layout, or keep **Clean wave**. Choose **Customize** for appearance, motion and widgets. Open **All settings** to select a monitor, edit a profile or enable a provider. **Use this desktop** reserves two edges and starts a 20-second trial. Choose **Keep desktop** to continue for this session. Exit restores the previous desktop. See [recovery](RESTORE.md).

| Input | Action |
| --- | --- |
| Hover over the center for 140 ms | Open without taking keyboard focus |
| Click, touch, or Ctrl+Alt+I | Open the Island or go to Controls |
| Ctrl+Alt+J | Open Apps, then type to search |
| Ctrl+Alt+K | Open native settings |
| Ctrl+Alt+Shift+F11 | Restore Windows during activation or use |
| Tab, Shift+Tab, arrows, Enter | Navigate and invoke actions |
| F6 | Open the current Island actions as a native keyboard menu |
| Escape | Leave editing, close the panel, or reject a trial |
| Wheel or Page Up / Down | Page through activities and applications |
| Right-click a dock or app icon | Pin, unpin, assign artwork, create a folder or select a window |
| Drag between pinned items | Exchange dock positions |
| Right-click an activity row | Adjust compact priority and visibility |

The top menu offers window switching, settings, restore and exit. Launchers are indexed using Windows Get-StartApps. Apps shows installed identities and built-in shell actions. Right-click an app and choose **Choose icon** for all 48 designs. When the Windows taskbar keeps its edge, the dock reserves space above it.

## Glass surfaces

Choose **View** in the top bar or **Customize** in the preview or Controls tab. Choose **Automatic** to follow Windows, **Light** or **Dark**. Each profile remembers its choice. The appearance panel offers switches for glass, dock magnification, widgets and reduced motion. **All settings** opens the native Windows preferences editor.

Drag the segmented control at the top of the Island and release over a tab. The selector follows your finger or mouse. Move across the dock to lift adjacent icons. The menu bar, widgets, quick controls and launcher react to hover and press. Sliders preview changes before committing on release.

This is an independent Windows implementation. A C++20 Direct2D layer draws the shared materials and icons for controls. It uses a filtered copy of the chosen wallpaper behind the dock, Control Center and expanded Island. A second pass refracts the app's own pixels inside moving lenses, with separate color samples near the edge. Other windows show through using transparency only. No desktop capture or background browser is used. The compact Island stays matte black. High contrast overrides the effect. Optional pointer reflections default to off.

The Apps grid defaults to 912 × 710 logical pixels with eight columns, six rows and 64-pixel icons. Smaller screens paginate. The red button resets the view, yellow folds the Island and green toggles zoom. Live and Control Center reveal the tab strip on hover or keyboard focus. Open Customize for Light, Dark or Auto and a preview of your current wallpaper.

The hosted job compiles the native library with the x64 Visual Studio toolchain and links it into Island. The animation loop uses a one-shot Windows timer and the message queue. It stops scheduling frames at rest. **Reduce motion** and the Windows motion preference both suppress movement. Open the evidence artifact for **interaction.webp** and **glass-detail.webp**, captured with scripted input and synthetic data. These are visual regression fixtures rendered at simulated 60 Hz.

## Activities and data

- Enter a duration in minutes followed by a name for each timer. A Focus timer runs for 25 minutes independently of system Focus.
- Enable Media to use the current Windows media session. Transport buttons depend on the session. Microphone recording starts only after a separate confirmation. **Stop & save** writes a WAV to the Recordings folder.
- Enter a complete HTTPS URL for an app-owned transfer. The app saves opaque .bin files under Downloads and never opens them. Pause suspends reading on the same connection. The server can time out.
- In Sunset coast, use the calendar arrows or wheel to browse months. Select the month heading to return to today. Click the flower image to replace it with a private photo.
- Click the weather widget to open the city field. Enter a city to send it to the Open-Meteo geocoder. Forecast requests use the returned coordinates. Weather is refreshed every 30 minutes when widgets are enabled. Clear the city to stop requests.
- Volume controls the current default output. Brightness uses Windows WMI on supported internal panels and opens display settings elsewhere. The top-bar sliders icon opens a separate quick panel. The other system tiles open Windows settings. Enable Radios for supported radio state reporting.
- Presentation hides private content. Local profiles and recordings are stored below %LOCALAPPDATA%\IslandDesktop. No analytics or service account is required.

## Settings and profiles

Search by key or section. Select a row, then use Toggle for switches or edit the value and choose Apply. Save a named copy by changing name. Type its name in the Value field and click Load profile to return to it. The profile format is documented in [the schema](profile.schema.json). Undo keeps up to 20 edits. Exported portable JSON excludes local paths, city, permissions and taskbar opt-in. Image imports are separate from profile exchange.

The [release notes and verification matrix](RELEASE.md) list the remaining limitations. [Windows CI](.github/workflows/ci.yml) and [release validation](.github/workflows/release.yml) use GitHub-hosted windows-2025 only. Publication requires an approved merge and matching version tag. There is no self-hosted build path.
