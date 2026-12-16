; Core Optimizer — Inno Setup 6 Installer Script
; Build manually via: iscc /DAppVersion=0.1.0 /DAppSourceExe=..\CoreOptimizer.exe packaging\CoreOptimizer.iss
; Or automatically via: .\packaging\build-release.ps1 -AutoDevCert

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef AppSourceExe
  #define AppSourceExe "..\CoreOptimizer.exe"
#endif
#define AppName "Core Optimizer"
#define AppPublisher "Core Optimizer"
#define AppExeName "CoreOptimizer.exe"
#define AppURL "https://github.com/zeitfiel-dev/core-optimizer"

[Setup]
AppId={{7B6F5C42-3A91-4B2A-9D8E-1F2E3D4C5B6A}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} v{#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} Setup
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableWelcomePage=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist\v{#AppVersion}
OutputBaseFilename=CoreOptimizer-v{#AppVersion}-win64-setup
SetupIconFile=..\CoreOptimizer.ico
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
turkish.TaskAutostart=Windows açılışında bildirim alanında (gizli simgelerde) sessiz başlat
english.TaskAutostart=Start minimized in the notification area when Windows starts
french.TaskAutostart=Démarrer réduit dans la zone de notification au lancement de Windows
russian.TaskAutostart=Запускать свёрнутым в области уведомлений при старте Windows

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "autostart"; Description: "{cm:TaskAutostart}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppSourceExe}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{group}\{cm:UninstallProgram,{#AppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "CoreOptimizer"; ValueData: """{app}\{#AppExeName}"" --minimized"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
