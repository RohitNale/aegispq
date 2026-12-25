; Inno Setup 6 installer script for AegisPQ (Windows x64 and ARM64)
;
; Build with:
;   ISCC.exe /DAppVersion=0.1.0 /DAppArch=x64 ^
;     /DSourceExe=..\..\target\x86_64-pc-windows-msvc\release\aegispq.exe ^
;     /DOutputBaseFilename=aegispq-0.1.0-x86_64-setup ^
;     /DOutputDir=..\..\dist ^
;     packaging\windows\installer.iss

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#ifndef AppArch
  #define AppArch "x64"
#endif

#ifndef SourceExe
  #if AppArch == "arm64"
    #define SourceExe "..\..\target\aarch64-pc-windows-msvc\release\aegispq.exe"
  #else
    #define SourceExe "..\..\target\x86_64-pc-windows-msvc\release\aegispq.exe"
  #endif
#endif

#ifndef OutputBaseFilename
  #if AppArch == "arm64"
    #define OutputBaseFilename "aegispq-" + AppVersion + "-arm64-setup"
  #else
    #define OutputBaseFilename "aegispq-" + AppVersion + "-x86_64-setup"
  #endif
#endif

#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

#define AppName "AegisPQ"
#define AppExeName "aegispq.exe"
#define AppPublisher "AegisPQ"
#define AppURL "https://github.com/RohitNale/aegispq"

[Setup]
AppId={{8F3B6D4E-4B1C-4E9A-9D7A-3C2B5E6F7A8B}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
SetupIconFile=..\..\assets\favicon.ico
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
#if AppArch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\{#AppExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
