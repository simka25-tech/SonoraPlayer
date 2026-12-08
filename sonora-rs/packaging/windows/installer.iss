; Inno Setup — установщик Sonora для Windows
#define AppVersion "1.4.3"

[Setup]
AppId={{8F3C2A1E-9B4D-4E5F-A1C2-7D8E9F0A1B2C}
AppName=Sonora
AppVersion={#AppVersion}
AppPublisher=simka25-tech
AppPublisherURL=https://github.com/simka25-tech/SonoraPlayer
DefaultDirName={localappdata}\Programs\Sonora
DefaultGroupName=Sonora
PrivilegesRequired=lowest
OutputDir=..\..\dist
OutputBaseFilename=sonora-{#AppVersion}-windows-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallMode=x64compatible
UninstallDisplayIcon={app}\sonora.exe
SetupIconFile=compiler:SetupClassicIcon.ico

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\sonora.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Sonora"; Filename: "{app}\sonora.exe"
Name: "{group}\Удалить Sonora"; Filename: "{uninstallexe}"
Name: "{userdesktop}\Sonora"; Filename: "{app}\sonora.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\sonora.exe"; Description: "Запустить Sonora"; Flags: nowait postinstall skipifsilent
