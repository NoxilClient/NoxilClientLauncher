; Noxil Client installer
!include "MUI2.nsh"

Name "Noxil Client"
OutFile "Noxil-Client-Setup.exe"
InstallDir "$PROGRAMFILES64\Noxil Client"
InstallDirRegKey HKLM "Software\NoxilClient" "InstallDir"
RequestExecutionLevel admin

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
  SetOutPath "$INSTDIR"
  File "target\x86_64-pc-windows-gnu\release\noxil-launcher.exe"

  WriteRegStr HKLM "Software\NoxilClient" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$DESKTOP\Noxil Client.lnk" "$INSTDIR\noxil-launcher.exe"
  CreateDirectory "$SMPROGRAMS\Noxil Client"
  CreateShortcut "$SMPROGRAMS\Noxil Client\Noxil Client.lnk" "$INSTDIR\noxil-launcher.exe"
  CreateShortcut "$SMPROGRAMS\Noxil Client\Uninstall.lnk" "$INSTDIR\Uninstall.exe"

  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "DisplayName" "Noxil Client"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "DisplayVersion" "0.1.0"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "Publisher" "Noxil"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\noxil-launcher.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\Noxil Client.lnk"
  RMDir /r "$SMPROGRAMS\Noxil Client"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\NoxilClient"
  DeleteRegKey HKLM "Software\NoxilClient"
SectionEnd
