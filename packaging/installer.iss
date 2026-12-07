#ifndef AppVersion
  #error Supply /DAppVersion=x.y.z when compiling this script
#endif
#ifndef Variant
  #error Supply /DVariant=Intel-AMD, Intel-AMD-AVX2, Intel-AMD-AVX2-OpenMP, or ARM64
#endif
#if Variant == "ARM64"
  #define RuntimeArch "arm64"
#else
  #define RuntimeArch "x64"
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
OutputBaseFilename=OpenWispr-Setup-{#Variant}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
#if Variant == "ARM64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
#endif
MinVersion=10.0
CloseApplications=force
RestartApplications=no
UninstallDisplayIcon={app}\OpenWispr.exe

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.Avx2Required=This build requires AVX2. Use OpenWispr-Setup-Intel-AMD.exe on this PC.
ru.Avx2Required=Для этой сборки нужен AVX2. Используйте OpenWispr-Setup-Intel-AMD.exe.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "dist\OpenWispr-Portable-{#Variant}.exe"; DestDir: "{app}"; DestName: "OpenWispr.exe"; Flags: ignoreversion
Source: "dist\runtime-{#RuntimeArch}\*.dll"; DestDir: "{app}"; Flags: ignoreversion
#if Variant == "Intel-AMD-AVX2-OpenMP"
Source: "dist\runtime-openmp\vcomp140.dll"; DestDir: "{app}"; Flags: ignoreversion
#endif

[Icons]
Name: "{group}\OpenWispr"; Filename: "{app}\OpenWispr.exe"
Name: "{autodesktop}\OpenWispr"; Filename: "{app}\OpenWispr.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\OpenWispr.exe"; Description: "{cm:LaunchProgram,OpenWispr}"; Flags: nowait postinstall skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
#if Variant == "Intel-AMD-AVX2" || Variant == "Intel-AMD-AVX2-OpenMP"
  PF_AVX2_INSTRUCTIONS_AVAILABLE = 40;
#endif

var
  StartWithWindows: Boolean;

#if Variant == "Intel-AMD-AVX2" || Variant == "Intel-AMD-AVX2-OpenMP"
function IsProcessorFeaturePresent(Feature: Cardinal): Boolean;
  external 'IsProcessorFeaturePresent@kernel32.dll stdcall';
#endif

function InitializeSetup(): Boolean;
begin
#if Variant == "Intel-AMD-AVX2" || Variant == "Intel-AMD-AVX2-OpenMP"
  if not IsProcessorFeaturePresent(PF_AVX2_INSTRUCTIONS_AVAILABLE) then
  begin
    SuppressibleMsgBox(CustomMessage('Avx2Required'), mbError, MB_OK, IDOK);
    Result := False;
    Exit;
  end;
#endif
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
