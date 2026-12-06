#define MyAppName "Softfern Notes"
#define MyAppVersion GetEnv("SOFTFERN_VERSION")
#define MyAppPublisher "Softfern"
#define MyAppURL "https://github.com/Softfern/Softfern-Notes"
#define MyAppExeName "softfern-notes.exe"
#define MySourceExe GetEnv("SOFTFERN_EXE")

[Setup]
AppId={{6A5810DD-98B4-471B-960C-252205F259D5}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\Softfern Notes
DefaultGroupName=Softfern Notes
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=softfern-notes-windows-x86_64-setup
SetupIconFile=..\assets\logo\softfern-notes.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked

[Files]
Source: "{#MySourceExe}"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\logo\softfern-notes.svg"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Softfern Notes"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\Softfern Notes"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch Softfern Notes"; Flags: nowait postinstall skipifsilent
