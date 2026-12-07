#ifndef AppVersion
  #error Supply /DAppVersion=x.y.z when compiling this script
#endif

[Setup]
AppId={{8F2A1C7E-4B3D-4E9A-9C21-1A2B3C4D5E6F}
AppName=OpenWispr
AppVersion={#AppVersion}
AppPublisher=OpenWispr
AppPublisherURL=https://github.com/Kinolog76/OpenWispr
DefaultDirName={autopf}\OpenWispr
DefaultGroupName=OpenWispr
UsePreviousAppDir=yes
DisableProgramGroupPage=yes
SourceDir=..
OutputDir=dist
OutputBaseFilename=OpenWispr-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64os or arm64
ArchitecturesInstallIn64BitMode=x64os or arm64
MinVersion=10.0
CloseApplications=force
RestartApplications=no
UninstallDisplayIcon={app}\OpenWispr.exe

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "dist\OpenWispr-Portable-Intel-AMD.exe"; DestDir: "{app}"; DestName: "OpenWispr.exe"; Check: not IsArm64; Flags: ignoreversion
Source: "dist\OpenWispr-Portable-ARM64.exe"; DestDir: "{app}"; DestName: "OpenWispr.exe"; Check: IsArm64; Flags: ignoreversion
Source: "dist\runtime-x64\*.dll"; DestDir: "{app}"; Check: not IsArm64; Flags: ignoreversion
Source: "dist\runtime-arm64\*.dll"; DestDir: "{app}"; Check: IsArm64; Flags: ignoreversion

[Icons]
Name: "{group}\OpenWispr"; Filename: "{app}\OpenWispr.exe"
Name: "{autodesktop}\OpenWispr"; Filename: "{app}\OpenWispr.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\OpenWispr.exe"; Description: "{cm:LaunchProgram,OpenWispr}"; Flags: nowait postinstall skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

var
  StartWithWindows: Boolean;

function InitializeSetup(): Boolean;
begin
  StartWithWindows := RegValueExists(HKCU, RunKey, 'OpenWispr') or
    FileExists(ExpandConstant('{userstartup}\OpenWispr.lnk'));
  Result := True;
end;

procedure RegisterExtraCloseApplicationsResources();
var
  Wmi, Processes, Process: Variant;
  Index: Integer;
  ImagePath: String;
begin
  { Also stop a running portable build that would hold the tray mutex. }
  try
    Wmi := CreateOleObject('WbemScripting.SWbemLocator');
    Wmi := Wmi.ConnectServer('.', 'root\CIMV2');
    Processes := Wmi.ExecQuery(
      'SELECT ExecutablePath FROM Win32_Process WHERE Name = "OpenWispr.exe" ' +
      'OR Name LIKE "OpenWispr-Portable-%.exe" OR Name LIKE "OpenWispr-v%-win-%.exe"');
    for Index := 0 to Processes.Count - 1 do
    begin
      Process := Processes.ItemIndex(Index);
      if not VarIsNull(Process.ExecutablePath) then
      begin
        ImagePath := Process.ExecutablePath;
        RegisterExtraCloseApplicationsResource(False, ImagePath);
      end;
    end;
  except
    Log('Could not enumerate portable OpenWispr processes: ' + GetExceptionMessage);
  end;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if (Step = ssPostInstall) and StartWithWindows then
  begin
    if RegWriteStringValue(HKCU, RunKey, 'OpenWispr', ExpandConstant('"{app}\OpenWispr.exe"')) then
      DeleteFile(ExpandConstant('{userstartup}\OpenWispr.lnk'))
    else
      Log('Could not update the OpenWispr startup command.');
  end;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Command: String;
begin
  if (Step = usPostUninstall) and RegQueryStringValue(HKCU, RunKey, 'OpenWispr', Command) then
    if CompareText(Command, ExpandConstant('"{app}\OpenWispr.exe"')) = 0 then
      RegDeleteValue(HKCU, RunKey, 'OpenWispr');
end;
