; Noxil Client installer (per-user, no administrator rights needed)
!include "MUI2.nsh"

Name "Noxil Client"
OutFile "Noxil-Client-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Noxil Client"
InstallDirRegKey HKCU "Software\NoxilClient" "InstallDir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!define MUI_ICON "assets\noxil.ico"
!define MUI_UNICON "assets\noxil.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Italian"

Section "Noxil Client" SecMain
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "target\release\noxil-launcher.exe"

  WriteRegStr HKCU "Software\NoxilClient" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$DESKTOP\Noxil Client.lnk" "$INSTDIR\noxil-launcher.exe"
  CreateDirectory "$SMPROGRAMS\Noxil Client"
  CreateShortcut "$SMPROGRAMS\Noxil Client\Noxil Client.lnk" "$INSTDIR\noxil-launcher.exe"
  CreateShortcut "$SMPROGRAMS\Noxil Client\Uninstall.lnk" "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "DisplayName" "Noxil Client"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "DisplayVersion" "0.1.13"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "Publisher" "Noxil"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\noxil-launcher.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\Noxil Client.lnk"
  RMDir /r "$SMPROGRAMS\Noxil Client"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient"
  DeleteRegKey HKCU "Software\NoxilClient"
SectionEnd
