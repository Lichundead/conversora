; Instalador de Windows (Inno Setup). Lo compila ci.yml con /DVersion=X.Y.Z
; a partir de dist\CalculadoraDineroCOP, la carpeta que genera PyInstaller.

[Setup]
; No cambiar nunca: es lo que hace que una version nueva actualice la anterior.
AppId={{D2988233-998F-43A2-9B4E-12CE4AB020F8}
AppName=Calculadora de Dinero COP
AppVersion={#Version}
AppPublisher=Lichundead
DefaultDirName={autopf}\CalculadoraDineroCOP
DisableProgramGroupPage=yes
; Se instala solo para el usuario actual, sin pedir permisos de administrador.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir=dist
OutputBaseFilename=CalculadoraDineroCOP-windows-instalador
SolidCompression=yes
UninstallDisplayIcon={app}\CalculadoraDineroCOP.exe

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[InstallDelete]
; Al actualizar, que no queden bibliotecas de la version anterior.
Type: filesandordirs; Name: "{app}\_internal"

[Files]
Source: "dist\CalculadoraDineroCOP\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Calculadora de Dinero COP"; Filename: "{app}\CalculadoraDineroCOP.exe"

[Run]
Filename: "{app}\CalculadoraDineroCOP.exe"; Description: "{cm:LaunchProgram,Calculadora de Dinero COP}"; Flags: nowait postinstall skipifsilent
