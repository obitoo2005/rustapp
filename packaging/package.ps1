$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true
if ($env:GITHUB_ACTIONS -ne "true" -or $env:RUNNER_ENVIRONMENT -ne "github-hosted") { throw "Hosted job required" }
$version = (Get-Content Cargo.toml | Select-String '^version = "([^"]+)"').Matches[0].Groups[1].Value
$package = "Island-$version-windows-x64-$($env:GITHUB_SHA.Substring(0,12))-unsigned"
$bin = "target/x86_64-pc-windows-msvc/release"
New-Item -ItemType Directory -Force out/portable/assets,out/symbols | Out-Null
Copy-Item "$bin/island.exe","$bin/restore.exe",README.md,RESTORE.md,RELEASE.md,THIRD-PARTY.md,profile.schema.json -Destination out/portable
Copy-Item -Recurse profiles out/portable
$meta = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
foreach ($crate in $meta.packages | Where-Object source) {
    $root = Split-Path $crate.manifest_path
    $dest = "out/portable/licenses/$($crate.name)-$($crate.version)"
    New-Item -ItemType Directory -Force $dest | Out-Null
    Get-ChildItem $root -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE)' } | Copy-Item -Destination $dest
    "$($crate.name) $($crate.version) $($crate.license) $($crate.repository)" | Set-Content "$dest/source.txt"
}
Copy-Item assets/rendered/* out/portable/assets
foreach ($art in 'wave.png','coast.png','photo.png') {
    Copy-Item "assets/home/$art" out/portable/assets -Force
    if ((Get-FileHash "assets/home/$art").Hash -ne (Get-FileHash "out/portable/assets/$art").Hash) { throw "Artwork mismatch" }
    Get-FileHash "assets/home/$art" | Select-Object Hash,Path | ConvertTo-Json -Compress | Add-Content evidence/artwork.txt
}
Copy-Item "$bin/island.pdb","$bin/restore.pdb" out/symbols
$env:GITHUB_SHA | Set-Content out/portable/COMMIT.txt
foreach ($name in 'island','restore') {
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path "out/portable/$name.exe"))
    if ([BitConverter]::ToUInt16($bytes, [BitConverter]::ToInt32($bytes,60)+4) -ne 0x8664) { throw "Wrong architecture" }
}
$compiler = Join-Path ([Environment]::GetFolderPath("ProgramFilesX86")) 'Inno Setup 6\ISCC.exe'
if (!(Test-Path $compiler)) {
    choco install innosetup --no-progress --yes
}
& $compiler "/DVersion=$version" "/DPackage=$package" packaging/island.iss
Compress-Archive out/portable/* "out/$package-portable.zip"
Compress-Archive out/symbols/* "out/$package-symbols.zip"
$smoke = Join-Path $env:RUNNER_TEMP "Island-test-$env:GITHUB_RUN_ID"
$setup = Start-Process -FilePath (Resolve-Path "out/$package-Setup.exe") -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=""$smoke"" /LOG=""$pwd\evidence\install.log""" -Wait -PassThru -WindowStyle Hidden
if ($setup.ExitCode) { throw "Installer failed $($setup.ExitCode)" }
foreach ($file in Get-ChildItem out/portable -File -Recurse) {
    $relative = [IO.Path]::GetRelativePath((Resolve-Path out/portable).Path,$file.FullName)
    $installed = Join-Path $smoke $relative
    if ((Get-FileHash $file.FullName).Hash -ne (Get-FileHash $installed).Hash) { throw "Installer mismatch $relative" }
}
$watch = [Diagnostics.Stopwatch]::StartNew()
$preview = Start-Process -FilePath "$smoke\island.exe" -ArgumentList "--settings" -WindowStyle Hidden -PassThru
$visible = $false
for ($i=0; $i -lt 50; $i++) {
    Start-Sleep -Milliseconds 200
    $preview.Refresh()
    if ($preview.HasExited) { throw "Preview ended before smoke test" }
    if ($preview.MainWindowHandle -ne 0 -and $preview.Responding) {
        $visible = $true
        $preview.MainWindowTitle | Set-Content evidence/window.txt
        [ordered]@{
            workload = "Preview and Settings on disposable Windows Server. No activation. Not a Windows 11 desktop measurement."
            firstResponsivePollMs = $watch.ElapsedMilliseconds
            pollIntervalMs = 200
            processHandles = $preview.HandleCount
            workingSetBytes = $preview.WorkingSet64
            privateBytes = $preview.PrivateMemorySize64
            cpuCount = [Environment]::ProcessorCount
            commit = $env:GITHUB_SHA
        } | ConvertTo-Json | Set-Content evidence/preview.json
        break
    }
}
if (!$visible) { throw "No responsive preview window" }
if (Test-Path "$env:LOCALAPPDATA\IslandDesktop\recovery.json") { throw "Preview must never activate" }
if ($env:MEASURE_PREVIEW -eq 'true') {
    # Leave the disposable preview and Settings untouched. The appbar and the
    # recovery watchdog are never started on a shared host.
    $samples = @()
    $preview.Refresh()
    $cpuStart = $preview.TotalProcessorTime.TotalSeconds
    $idle = [Diagnostics.Stopwatch]::StartNew()
    foreach ($minute in 1..5) {
        Start-Sleep -Seconds 60
        $preview.Refresh()
        if ($preview.HasExited -or !$preview.Responding) { throw "Preview stopped responding at minute $minute" }
        if (Test-Path "$env:LOCALAPPDATA\IslandDesktop\recovery.json") { throw "Unexpected activation" }
        $counter = Get-CimInstance -ClassName Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($preview.Id)" -ErrorAction SilentlyContinue
        $samples += [ordered]@{
            seconds = $idle.Elapsed.TotalSeconds
            privateWorkingSetBytes = $counter.WorkingSetPrivate
            privateBytes = $preview.PrivateMemorySize64
            workingSetBytes = $preview.WorkingSet64
            handles = $preview.HandleCount
        }
        Write-Host "Preview idle sample $minute of 5"
    }
    $preview.Refresh()
    $elapsed = $idle.Elapsed.TotalSeconds
    $cores = [Environment]::ProcessorCount
    $cpu = $preview.TotalProcessorTime.TotalSeconds - $cpuStart
    [ordered]@{
        commit = $env:GITHUB_SHA
        workload = 'Installed preview and Settings only, no appbars or watchdog. Includes async startup and app indexing. Direct2D and DirectWrite on Windows Server.'
        providers = 'Default audio, network and battery. Media, weather, radios and notifications disabled.'
        display = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object Name,CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate)
        seconds = $elapsed
        logicalCores = $cores
        previewProcessPercentOfTotalCpu = 100 * $cpu / ($elapsed * $cores)
        samples = $samples
    } | ConvertTo-Json -Depth 4 | Set-Content evidence/idle.json
}
foreach ($i in 1..2) {
    $restore = Start-Process -FilePath "$smoke\restore.exe" -ArgumentList "--silent" -Wait -PassThru -WindowStyle Hidden
    if ($restore.ExitCode) { throw "Recovery failed" }
}
if (!$preview.WaitForExit(10000)) { throw "Preview did not exit" }
$uninstall = Start-Process -FilePath "$smoke\unins000.exe" -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=""$pwd\evidence\uninstall.log""" -Wait -PassThru -WindowStyle Hidden
if ($uninstall.ExitCode -or (Test-Path "$smoke\island.exe") -or (Test-Path "$smoke\restore.exe")) { throw "Removal failed" }
Get-ChildItem out -File | ForEach-Object { "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.Name)" } | Tee-Object out/SHA256SUMS.txt
Copy-Item out/SHA256SUMS.txt evidence/SHA256SUMS.txt
@"
# Verification for $env:GITHUB_SHA

Hosted Windows run $env:GITHUB_RUN_ID. See runner.json for environment details and preview.json for a single process sample.

| Scenario | Automated result | Windows 11 desktop result |
| --- | --- | --- |
| First run and recovery | PASS for preview responsiveness, isolated journal failure boundaries, second restore | Unverified for live activation and hang recovery |
| Hover and input | PASS for deterministic timing and reversals | Unverified for physical input |
| Concurrent activities | PASS for synthetic preemption and dismissal | Unverified for live providers, no call integration |
| Controls | PASS for rendered control bounds | Unverified for external changes and real endpoints |
| Apps and profiles | PASS for pack enumeration, search, validation and round trip | Unverified for installed-app launch |
| Displays | PASS for four offscreen DPI scales | Unverified for hotplug and mixed displays |
| Accessibility | PASS for fixture target names and dimensions | Unverified for screen readers and UI Automation |
| Resource use | PASS for 100 logical and 100 rendered cycles, see frames.json | Unverified for desktop performance, see measurement.txt |
| Packaging | PASS for x64 headers, file hashes, restore and removal on disposable hosted runner | Unverified for Windows 11 client |
"@ | Set-Content evidence/verification.md
Get-Content out/SHA256SUMS.txt | Add-Content $env:GITHUB_STEP_SUMMARY
