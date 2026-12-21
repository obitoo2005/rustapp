# Restore Windows

Choose **Restore Windows** from the top-left menu or Settings. The default recovery shortcut is **Ctrl+Alt+Shift+F11**. The keyboard setting accepts 112 through 122, corresponding to F1 through F11. Reserved F12 is excluded. Changing the shortcut takes effect at the next activation.

If controls are unreachable, use the **Restore Windows** Start menu shortcut or open **restore.exe** in the installed or portable folder. The utility requests a normal exit and retries restoration. It is safe to use it twice. If the UI stops responding, the independent watchdog checks the identity of the Island process before ending it. It never terminates Explorer.

The app writes %LOCALAPPDATA%\IslandDesktop\recovery.json before each change. The journal records prior and intended values. An interrupted restore retains the journal for another attempt. Reconnect any detached monitor and retry recovery before removing the program. Do not delete the journal or move the portable folder during activation.

Appbars and the recovery hotkey belong to the process. Desktop picture and taskbar auto-hide restoration recheck the current value. If you changed either setting after activation, Island leaves your newer value in place. Slideshow, solid colour and inaccessible wallpaper sources may keep their Windows background. If the original picture is missing, use Windows Personalization to choose another picture and retry recovery.

After repeated failures or invalid preferences the app enters safe preview. Open Settings, correct the invalid profile or reset its settings, then choose Safe reset after fixing the cause. The last valid profile is also stored as last-good.json.

Uninstall through Installed apps. Removal calls recovery first and stops on a failed restore. Interactive uninstall offers to delete local profiles. Recordings, downloads and exported profiles remain yours. A portable copy can be removed after successful recovery. This version does not install a startup service, change shell policy or replace system executables.
