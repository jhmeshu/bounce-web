; Bounce Zero — Windows Single-File Installer (NSIS)
; Creates installation in %LOCALAPPDATA%\Programs\Bounce Zero (no UAC prompt needed),
; plus Desktop and Start Menu shortcuts and an Uninstaller.

!include "MUI2.nsh"

Name "Bounce Zero"
OutFile "..\..\dist-desktop\Bounce-Zero-Windows-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Bounce Zero"
InstallDirRegKey HKCU "Software\Bounce Zero" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\bounce-zero.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Bounce Zero"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Bounce Zero" SecMain
  SetOutPath "$INSTDIR"
  File "..\target\release\bounce-zero.exe"

  ; Store installation folder
  WriteRegStr HKCU "Software\Bounce Zero" "InstallDir" "$INSTDIR"

  ; Create Start Menu & Desktop shortcuts
  CreateDirectory "$SMPROGRAMS\Bounce Zero"
  CreateShortcut "$SMPROGRAMS\Bounce Zero\Bounce Zero.lnk" "$INSTDIR\bounce-zero.exe"
  CreateShortcut "$SMPROGRAMS\Bounce Zero\Uninstall Bounce Zero.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\Bounce Zero.lnk" "$INSTDIR\bounce-zero.exe"

  ; Add/Remove Programs entry
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BounceZero" "DisplayName" "Bounce Zero"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BounceZero" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BounceZero" "Publisher" "Bounce Zero"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BounceZero" "DisplayVersion" "1.0.0"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\bounce-zero.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\Bounce Zero.lnk"
  Delete "$SMPROGRAMS\Bounce Zero\Bounce Zero.lnk"
  Delete "$SMPROGRAMS\Bounce Zero\Uninstall Bounce Zero.lnk"
  RMDir "$SMPROGRAMS\Bounce Zero"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BounceZero"
  DeleteRegKey HKCU "Software\Bounce Zero"
SectionEnd
