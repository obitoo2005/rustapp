[Setup]
AppId=IslandDesktop.Obitoo2005
AppName=Island Desktop
AppVersion={#Version}
AppVerName=Island Desktop {#Version} (unsigned preview)
DefaultDirName={localappdata}\Programs\Island Desktop
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\out
OutputBaseFilename={#Package}-Setup
SetupIconFile=..\assets\rendered\00.ico
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\island.exe
CloseApplications=no
WizardStyle=modern
[Files]
Source: "..\out\portable\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{userprograms}\Island Desktop\Island Desktop"; Filename: "{app}\island.exe"; IconFilename: "{app}\assets\00.ico"
Name: "{userprograms}\Island Desktop\Settings"; Filename: "{app}\island.exe"; Parameters: "--settings"
Name: "{userprograms}\Island Desktop\Restore Windows"; Filename: "{app}\restore.exe"
[Run]
Filename: "{app}\island.exe"; Description: "Open desktop preview"; Flags: nowait postinstall skipifsilent unchecked
[Code]
function RestoreFirst(): Boolean;
var
  Code: Integer;
  Recovery: String;
begin
  Recovery := ExpandConstant('{app}\restore.exe');
  Result := not FileExists(Recovery);
  if not Result then
    Result := Exec(Recovery, '--silent', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
  if FileExists(ExpandConstant('{localappdata}\IslandDesktop\recovery.json')) then
    Result := False;
end;
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if not RestoreFirst() then
    Result := 'Restore Windows from Island before continuing.';
end;
function InitializeUninstall(): Boolean;
begin
  Result := RestoreFirst();
  if not Result then
    SuppressibleMsgBox('Restore incomplete. Reconnect any removed displays and retry. The recovery files were kept.', mbError, MB_OK, IDOK);
end;
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Base: String;
  Search: TFindRec;
begin
  if CurUninstallStep = usPostUninstall then begin
    Base := ExpandConstant('{localappdata}\IslandDesktop\');
    if not UninstallSilent then
      if MsgBox('Delete your saved Island profiles too? Downloads and recordings will be kept.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then begin
        DeleteFile(Base+'profile.json');
        DeleteFile(Base+'last-good.json');
        DeleteFile(Base+'priority.json');
        DeleteFile(Base+'timers.json');
        DeleteFile(Base+'custom.json');
        DeleteFile(Base+'wallpaper.jpg');
        DeleteFile(Base+'photo.jpg');
        DeleteFile(Base+'failures.json');
        if FindFirst(Base+'profiles\*.json', Search) then begin
          try
            repeat
              DeleteFile(Base+'profiles\'+Search.Name);
            until not FindNext(Search);
          finally
            FindClose(Search);
          end;
        end;
      end;
  end;
end;
