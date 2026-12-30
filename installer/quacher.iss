#define MyAppName "Quacher"
#ifndef AppVersion
  #define AppVersion "0.1.0"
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
OutputBaseFilename=Quacher-Setup-{#AppVersion}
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
Name: "desktopicon"; Description: "Crea un collegamento sul desktop"; GroupDescription: "Collegamenti aggiuntivi:"; 

[Files]
Source: "..\target\release\quacher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\launcher.exe"; DestDir: "{app}"; DestName: "QuacherLauncher.exe"; Flags: ignoreversion
; Le mappe sono dentro quacher.exe: i file in assets\maps servono solo per le modifiche locali.
Source: "..\assets\*"; DestDir: "{app}\assets"; Excludes: "maps\*,audio\*"; Flags: ignoreversion recursesubdirs createallsubdirs

[Dirs]
Name: "{app}\maps"
Name: "{app}\assets\models"
Name: "{app}\assets\sounds"

[Icons]
Name: "{group}\Quacher"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\Quacher"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[UninstallDelete]
Type: files; Name: "{app}\version.txt"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Avvia Quacher"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent

[Code]
// Versione piu' recente tra quella del gioco installato (version.txt, aggiornata dal launcher)
// e quella registrata dall'installer. Impostazioni, mappe e statistiche stanno nella cartella
// del gioco e non vengono mai cancellate.
// Attenzione: niente parentesi graffe nei commenti, una costante come quella della cartella li chiude.

function NextPart(var S: String): Integer;
var P: Integer;
begin
  P := Pos('.', S);
  if P = 0 then begin
    Result := StrToIntDef(S, 0);
    S := '';
  end else begin
    Result := StrToIntDef(Copy(S, 1, P - 1), 0);
    Delete(S, 1, P);
  end;
end;

function CompareVersion(A, B: String): Integer;
var I, X, Y: Integer;
begin
  Result := 0;
  for I := 1 to 3 do begin
    X := NextPart(A);
    Y := NextPart(B);
    if X <> Y then begin
      if X > Y then Result := 1 else Result := -1;
      Exit;
    end;
  end;
end;

function InstalledVersion(): String;
var
  Key, AppPath: String;
  FromFile: AnsiString;
begin
  Result := '';
  Key := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{A3D7E2B1-7C4F-4F91-9A2D-6B8C0A4E0001}_is1';
  RegQueryStringValue(HKCU, Key, 'DisplayVersion', Result);
  if RegQueryStringValue(HKCU, Key, 'Inno Setup: App Path', AppPath) then
    if LoadStringFromFile(AddBackslash(AppPath) + 'version.txt', FromFile) then begin
      FromFile := Trim(FromFile);
      if (Length(FromFile) > 0) and (FromFile[1] = 'v') then Delete(FromFile, 1, 1);
      if (FromFile <> '') and ((Result = '') or (CompareVersion(FromFile, Result) > 0)) then
        Result := FromFile;
    end;
end;

function InitializeSetup(): Boolean;
var Current: String;
begin
  Result := True;
  Current := InstalledVersion();
  if (Current <> '') and (CompareVersion(Current, '{#AppVersion}') > 0) then begin
    MsgBox('E'' gia'' installata una versione piu'' recente di Quacher (' + Current + '). Questo programma di installazione e'' della versione {#AppVersion} e non verra'' eseguito.', mbError, MB_OK);
    Result := False;
  end;
end;

// version.txt dice al launcher che versione c'e'. La scrive il setup: il passo di GitHub che doveva crearla
// scambiava nome e contenuto, e le release 0.3.3, 0.5.0 e 0.5.1 si fermavano per il file mancante.
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    SaveStringToFile(ExpandConstant('{app}\version.txt'), 'v{#AppVersion}', False);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usPostUninstall) and (not UninstallSilent) then
    MsgBox('Quacher e'' stato rimosso. Impostazioni, profilo, statistiche e mappe create da te sono rimaste nella cartella di installazione: puoi cancellarla a mano.', mbInformation, MB_OK);
end;

