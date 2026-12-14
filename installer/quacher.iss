#define MyAppName "Quacher"
#ifndef AppVersion
  #define AppVersion "0.2.3"
#endif
#define MyAppPublisher "Quacher"
#define MyAppExeName "QuacherLauncher.exe"

[Setup]
AppId={{A3D7E2B1-7C4F-4F91-9A2D-6B8C0A4E0001}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\Quacher
DefaultGroupName=Quacher
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=output
OutputBaseFilename=Quacher-Setup-{#AppVersion}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#MyAppExeName}
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Crea un collegamento sul desktop"; GroupDescription: "Collegamenti aggiuntivi:"

[Files]
Source: "..\target\release\launcher.exe"; DestDir: "{app}"; DestName: "QuacherLauncher.exe"; Flags: ignoreversion
Source: "..\target\release\quacher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\version.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

[Dirs]
Name: "{app}\maps"

[Icons]
Name: "{group}\Quacher"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\Quacher"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Avvia Quacher"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent
