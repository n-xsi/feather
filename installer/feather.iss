; For Inno Setup 6. After a release build:
;
;   iscc /DAppVersion=0.7.2 installer\feather.iss
;
; Installs for the current user, so there's no admin prompt and the updater can replace the exe.
; Over an old Resona (before 0.6.0) it replaces the program and shortcuts.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppExe
  #define AppExe "..\target\release\feather.exe"
#endif

; don't change this, Windows and the updater find Feather by it
#ifndef AppId
  #define AppId "D9E05330-9B48-4FB9-BBD0-120B39FE3973"
#endif
; for testing without touching a real install
#ifndef AppName
  #define AppName "Feather"
#endif
#ifndef OldName
  #define OldName "Resona"
#endif
#define Pinned "{userappdata}\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\" + OldName

[Setup]
AppId={{{#AppId}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Feather contributors
AppPublisherURL=https://github.com/n-xsi/feather
AppSupportURL=https://github.com/n-xsi/feather/issues
AppUpdatesURL=https://github.com/n-xsi/feather/releases
VersionInfoVersion={#AppVersion}
VersionInfoDescription=Feather Setup
PrivilegesRequired=lowest
DefaultDirName={autopf}\Feather
DisableDirPage=auto
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern dynamic
WizardImageFile=wizard-1x.png,wizard-2x.png
WizardSmallImageFile=wizard-small-1x.png,wizard-small-2x.png
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\feather.exe
UninstallDisplayName={#AppName}
CloseApplications=yes
RestartApplications=no
Compression=lzma2/ultra64
SolidCompression=yes
OutputDir=..\target\installer
OutputBaseFilename=feather-{#AppVersion}-setup

[Tasks]
Name: desktopicon; Description: "Create a &desktop shortcut"

[Files]
Source: "{#AppExe}"; DestDir: "{app}"; DestName: "feather.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\assets\fonts\LICENSE-*.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\feather.exe"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\feather.exe"; Tasks: desktopicon
; keeps a taskbar button from before 0.6.0 working
Name: "{#Pinned}"; Filename: "{app}\feather.exe"; Check: FileExists(ExpandConstant('{#Pinned}.lnk'))

[Run]
Filename: "{app}\feather.exe"; Description: "Open Feather"; Flags: nowait postinstall skipifsilent

[InstallDelete]
; left by the updater
Type: files; Name: "{app}\feather.old.exe"
; before 0.6.0
Type: files; Name: "{app}\resona.exe"
Type: files; Name: "{app}\resona.old.exe"
Type: files; Name: "{autoprograms}\{#OldName}.lnk"
Type: files; Name: "{autodesktop}\{#OldName}.lnk"

[UninstallDelete]
Type: files; Name: "{app}\feather.old.exe"

[Code]
// Offer to remove settings and caches too (kept by default, for a reinstall).
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    if MsgBox('Also remove your Feather settings, sign-in and cached music?' + #13#10 + #13#10 +
              'Your Spotify account and library are not affected.',
              mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    begin
      DelTree(ExpandConstant('{userappdata}\{#AppName}'), True, True, True);
      DelTree(ExpandConstant('{localappdata}\{#AppName}'), True, True, True);
      DelTree(ExpandConstant('{userappdata}\{#OldName}'), True, True, True);
      DelTree(ExpandConstant('{localappdata}\{#OldName}'), True, True, True);
    end;
end;
