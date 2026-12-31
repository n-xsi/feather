; Feather's Windows installer (Inno Setup 6).
;
; Installs for the current user only, without an admin prompt, to
; %LOCALAPPDATA%\Programs\Feather, so Feather's own updater can replace its exe in place.
; Before 0.6.0 the app was called Resona. Installing over that replaces its program and shortcuts,
; and leaves its folders as they are.
;
; Build a release binary first, then:
;
;   iscc /DAppVersion=0.4.1 installer\feather.iss
;
; The setup file is written to target\installer.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppExe
  #define AppExe "..\target\release\feather.exe"
#endif

; Never change this: Windows knows an installed Feather by it (and so does the updater).
#ifndef AppId
  #define AppId "D9E05330-9B48-4FB9-BBD0-120B39FE3973"
#endif
; Only changed to try the installer out without touching a real install.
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
; A button that was pinned to the taskbar under the old name goes on working.
Name: "{#Pinned}"; Filename: "{app}\feather.exe"; Check: FileExists(ExpandConstant('{#Pinned}.lnk'))

[Run]
Filename: "{app}\feather.exe"; Description: "Open Feather"; Flags: nowait postinstall skipifsilent

[InstallDelete]
; Left over from an update Feather installed itself.
Type: files; Name: "{app}\feather.old.exe"
; From when it was called Resona.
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
