# Island Desktop for Windows 11 x64

Island is an unsigned native Rust desktop preview. Explorer stays running. Get the installer or portable ZIP from a successful [Windows run](https://github.com/obitoo2005/rustapp/actions/workflows/ci.yml). Keep the portable folder together, including restore.exe. The application never needs to run as administrator.

## First launch

The work area opens in preview. Choose **Sunset coast** for the widget layout, or keep **Clean wave**. Use **Settings** to select a monitor, edit a profile or enable a provider. **Use this desktop** reserves two edges and starts a 20-second trial. Choose **Keep desktop** to continue for this session. Exit restores the previous desktop. See [recovery](RESTORE.md).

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

Choose **View → Light**, **Dark** or **Follow Windows** from the top bar. The same choices are under **Appearance** in the desktop menu. Follow Windows is the default. Each named profile remembers its choice. The dock, Control Center, calendar and weather adapt together. Dragging the sliders previews the selected level, then applies it on release.

The dock and top-right Control Center use a native Windows approximation of [Liquid Glass](https://developer.apple.com/documentation/technologyoverviews/liquid-glass). A rounded lens bends the selected wallpaper near the rim. Fine edges stay still by default. Enable **reflections** in Display for a subtle edge light that follows the pointer. Reduced motion turns it off. When another app is in front, the panels use alpha transparency and never capture its pixels. The center Island stays matte black. Disable transparency in Settings for solid surfaces. Windows high contrast also overrides glass.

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
