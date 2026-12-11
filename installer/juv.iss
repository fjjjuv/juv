; Juv — installateur Windows GUI (Inno Setup 6)
; La version vient de Cargo.toml ([workspace.package] version =
; source unique) — compiler via : sh installer/build_iss.sh
; (ou manuellement : ISCC /DJuvVersion=x.y.z installer\juv.iss)
; Assistant : licence -> dossier -> taches -> install -> fin.
; Installateur par utilisateur (pas d'admin requis, %LOCALAPPDATA%).

#ifndef JuvVersion
  #error "JuvVersion non defini — compiler via installer/build_iss.sh"
#endif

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
MinVersion=10.0
ChangesEnvironment=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french";  MessagesFile: "compiler:Languages\French.isl"

[CustomMessages]
french.GroupTasks=Integration :
english.GroupTasks=Integration:
french.TaskPath=Ajouter Juv au PATH utilisateur
english.TaskPath=Add Juv to the user PATH
french.TaskIde=Icone + coloration .juv dans les IDE detectes (juv ide)
english.TaskIde=Icon + .juv syntax highlighting in detected IDEs (juv ide)
french.TaskAssoc=Associer les .juv a Juv (double-clic = executer)
english.TaskAssoc=Associate .juv files with Juv (double-click = run)
french.RunIde=Configurer les IDE detectes (icone + coloration .juv)
english.RunIde=Configure detected IDEs (icon + .juv highlighting)
french.IconDoc=Documentation Juv (FR)
english.IconDoc=Juv Documentation (FR)
french.IconWiki=Juv Wiki (EN)
english.IconWiki=Juv Wiki (EN)
french.IconTry=Essayer Juv (hello.juv)
english.IconTry=Try Juv (hello.juv)
french.IconUninst=Desinstaller Juv
english.IconUninst=Uninstall Juv

[Tasks]
Name: "addpath";  Description: "{cm:TaskPath}"; \
      GroupDescription: "{cm:GroupTasks}"; Flags: checkedonce
Name: "idesetup"; Description: "{cm:TaskIde}"; \
      GroupDescription: "{cm:GroupTasks}"; Flags: checkedonce
Name: "fileassoc"; Description: "{cm:TaskAssoc}"; \
      GroupDescription: "{cm:GroupTasks}"

[Files]
Source: "..\target\release\juv.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\README_FR.md"; DestDir: "{app}"; DestName: "LISEZMOI.md"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\WIKI_FR.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\WIKI.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\editors\vscode\icons\juv-icon.svg"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{group}\{cm:IconDoc}";  Filename: "{app}\LISEZMOI.md"
Name: "{group}\{cm:IconWiki}"; Filename: "{app}\WIKI.md"
Name: "{group}\{cm:IconTry}";  Filename: "{cmd}"; \
  Parameters: "/c ""{app}\juv.exe"" run ""{app}\examples\01-premiers-pas\hello.juv"" & pause"; \
  IconFilename: "{app}\juv.exe"
Name: "{group}\{cm:IconUninst}"; Filename: "{uninstallexe}"

[Registry]
; Association .juv -> juv.exe — seulement si la tache est cochee.
Root: HKCU; Subkey: "Software\Classes\.juv"; \
  ValueType: string; ValueData: "Juv.File"; Flags: uninsdeletekey; Tasks: fileassoc
Root: HKCU; Subkey: "Software\Classes\Juv.File"; \
  ValueData: "Fichier source Juv"; Flags: uninsdeletekey; Tasks: fileassoc
Root: HKCU; Subkey: "Software\Classes\Juv.File\DefaultIcon"; \
  ValueData: "{app}\juv.exe,0"; Tasks: fileassoc
Root: HKCU; Subkey: "Software\Classes\Juv.File\shell\open\command"; \
  ValueData: """{app}\juv.exe"" run ""%1"""; Tasks: fileassoc

[Run]
Filename: "{app}\juv.exe"; Parameters: "ide"; \
  Description: "{cm:RunIde}"; \
  Flags: postinstall nowait skipifsilent; Tasks: idesetup

[UninstallRun]
; Retire l'extension des IDE detectes avant la suppression des fichiers.
Filename: "{app}\juv.exe"; Parameters: "ide --remove"; Flags: runhidden

[Code]
{ Toutes les taches cochees par defaut a CHAQUE affichage de la
  page — Inno restaurerait sinon l'etat decoche de l'install
  precedente. L'utilisateur peut toujours decocher ensuite. }
procedure CurPageChanged(CurPageID: Integer);
var
  I: Integer;
begin
  if CurPageID = wpSelectTasks then
    for I := 0 to WizardForm.TasksList.Items.Count - 1 do
      WizardForm.TasksList.Checked[I] := True;
end;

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
var
  Code: Integer;
begin
  if CurStep = ssPostInstall then begin
    if WizardIsTaskSelected('addpath') then
      AddToUserPath(ExpandConstant('{app}'));
    { Installe silencieuse : la page [Run] est sautée — on lance
      `juv ide` ici pour que la config IDE soit faite quand même. }
    if WizardSilent and WizardIsTaskSelected('idesetup') then
      Exec(ExpandConstant('{app}\juv.exe'), 'ide', '',
           SW_HIDE, ewNoWait, Code);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromUserPath(ExpandConstant('{app}'));
end;
