; Juv — installateur Windows GUI (Inno Setup 6)
; Compile : "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\juv.iss
; Assistant : licence -> dossier -> taches -> install -> fin.
; Installateur par utilisateur (pas d'admin requis, %LOCALAPPDATA%).

#define JuvVersion "0.1.0"

[Setup]
AppId={{8F3E2A91-4B7D-4C1E-9A5F-2D6E8B1C7F03}
AppName=Juv
AppVersion={#JuvVersion}
AppVerName=Juv {#JuvVersion}
AppPublisher=fjjjuv
AppPublisherURL=https://github.com/fjjjuv/juv
DefaultDirName={localappdata}\Programs\Juv
DefaultGroupName=Juv
LicenseFile=..\LICENSE
OutputBaseFilename=Juv-Setup-{#JuvVersion}
OutputDir=..\dist
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
UninstallDisplayName=Juv {#JuvVersion}
UninstallDisplayIcon={app}\juv.exe
ArchitecturesAllowed=x64compatible
CloseApplications=no

[Languages]
Name: "french";  MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addpath";  Description: "Ajouter Juv au PATH utilisateur"; \
      GroupDescription: "Integration :"; Flags: checkedonce
Name: "idesetup"; Description: "Icone + coloration .juv dans les IDE detectes (juv ide)"; \
      GroupDescription: "Integration :"; Flags: checkedonce

[Files]
Source: "..\target\release\juv.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\README_FR.md"; DestDir: "{app}"; DestName: "LISEZMOI.md"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\WIKI_FR.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\WIKI.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\editors\vscode\icons\juv-icon.svg"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Documentation Juv (FR)"; Filename: "{app}\LISEZMOI.md"
Name: "{group}\Juv Wiki (EN)";        Filename: "{app}\WIKI.md"
Name: "{group}\Desinstaller Juv";     Filename: "{uninstallexe}"

[Run]
Filename: "{app}\juv.exe"; Parameters: "ide"; \
  Description: "Configurer les IDE detectes (icone + coloration .juv)"; \
  Flags: postinstall nowait skipifsilent; Tasks: idesetup

[Code]
{ PATH utilisateur via registre HKCU — REG_EXPAND_SZ, sans troncature. }
procedure AddToUserPath(Dir: string);
var
  P: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', P) then
    P := '';
  if Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(P) + ';') = 0 then begin
    if (Length(P) > 0) and (P[Length(P)] <> ';') then
      P := P + ';';
    RegWriteExpandStringValue(HKCU, 'Environment', 'Path', P + Dir);
  end;
end;

procedure RemoveFromUserPath(Dir: string);
var
  P: string;
begin
  if RegQueryStringValue(HKCU, 'Environment', 'Path', P) then begin
    P := ';' + P + ';';
    StringChangeEx(P, ';' + Dir + ';', ';', True);
    StringChangeEx(P, ';;', ';', True);
    if (Length(P) > 0) and (P[1] = ';') then Delete(P, 1, 1);
    if (Length(P) > 0) and (P[Length(P)] = ';') then Delete(P, Length(P), 1);
    RegWriteExpandStringValue(HKCU, 'Environment', 'Path', P);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addpath') then
    AddToUserPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromUserPath(ExpandConstant('{app}'));
end;
