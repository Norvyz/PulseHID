Unicode true
!include "MUI2.nsh"
Name "PulsoHID"
OutFile "..\dist\PulsoHID-0.4.0-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\PulsoHID"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "0.4.0.0"
VIAddVersionKey /LANG=1034 "ProductName" "PulsoHID"
VIAddVersionKey /LANG=1034 "FileDescription" "Instalador de PulsoHID para Windows x64"
VIAddVersionKey /LANG=1034 "FileVersion" "0.4.0"
VIAddVersionKey /LANG=1034 "ProductVersion" "0.4.0"
VIAddVersionKey /LANG=1034 "LegalCopyright" "PulsoHID"
!define MUI_ICON "..\assets\pulsohid.ico"
!define MUI_UNICON "..\assets\pulsohid.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\PulsoHID.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Function .onInit
  !include "x64.nsh"
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Esta versión requiere Windows x64."
    Abort
  ${EndIf}
FunctionEnd

Section "PulsoHID"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "/oname=PulsoHID.exe" "..\target\x86_64-pc-windows-gnu\release\pulsohid.exe"
  File "/oname=PulsoHID.ico" "..\assets\pulsohid.ico"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\PulsoHID.lnk" "$INSTDIR\PulsoHID.exe" "" "$INSTDIR\PulsoHID.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "DisplayName" "PulsoHID"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "DisplayVersion" "0.4.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "DisplayIcon" "$INSTDIR\PulsoHID.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "UninstallString" '$\"$INSTDIR\Desinstalar.exe$\"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\PulsoHID.lnk"
  Delete "$INSTDIR\PulsoHID.exe"
  Delete "$INSTDIR\PulsoHID.ico"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PulsoHID"
SectionEnd
