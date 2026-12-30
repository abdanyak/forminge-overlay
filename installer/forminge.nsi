!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "1.4.11"
!endif

Name "Forminge Overlay v${VERSION}"
OutFile "Forminge.Overlay_${VERSION}_x64-setup.exe"
InstallDir "$LOCALAPPDATA\Forminge Overlay"
InstallDirRegKey HKCU "Software\FormingeOverlay" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "${VERSION}.0"
VIFileVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "Forminge Overlay"
VIAddVersionKey /LANG=1033 "CompanyName" "abdanyak"
VIAddVersionKey /LANG=1033 "FileDescription" "Forminge Overlay Stream Studio Installer"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 abdanyak (MIT License)"
VIAddVersionKey /LANG=1033 "OriginalFilename" "Forminge.Overlay_${VERSION}_x64-setup.exe"

!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\FormingeOverlay.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Install"
  ; Close any running instance cleanly before replacing the executable
  nsExec::Exec 'taskkill /F /IM FormingeOverlay.exe'
  Sleep 400

  SetOutPath "$INSTDIR"
  ; Clean up stale bundled yt-dlp.exe from pre-v1.4.8 installs (now fetched on demand into %APPDATA%\FormingeOverlay\bin\)
  Delete "$INSTDIR\yt-dlp.exe"
  File "..\target\release\FormingeOverlay.exe"
  File "..\src-tauri\icons\icon.ico"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Start Menu & Desktop shortcuts
  CreateDirectory "$SMPROGRAMS\Forminge Overlay"
  CreateShortcut "$SMPROGRAMS\Forminge Overlay\Forminge Overlay.lnk" "$INSTDIR\FormingeOverlay.exe" "" "$INSTDIR\icon.ico"
  CreateShortcut "$SMPROGRAMS\Forminge Overlay\Uninstall Forminge Overlay.lnk" "$INSTDIR\uninstall.exe"
  CreateShortcut "$DESKTOP\Forminge Overlay.lnk" "$INSTDIR\FormingeOverlay.exe" "" "$INSTDIR\icon.ico"

  ; Registry metadata for Add/Remove Programs (no admin required)
  WriteRegStr HKCU "Software\FormingeOverlay" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "DisplayName" "Forminge Overlay"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "Publisher" "Forminge"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay" "NoRepair" 1

  ; In silent auto-update mode, relaunch immediately after install
  IfSilent 0 +2
    Exec '"$INSTDIR\FormingeOverlay.exe"'
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM FormingeOverlay.exe'
  Sleep 300
  Delete "$INSTDIR\FormingeOverlay.exe"
  Delete "$INSTDIR\yt-dlp.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\Forminge Overlay.lnk"
  Delete "$SMPROGRAMS\Forminge Overlay\Forminge Overlay.lnk"
  Delete "$SMPROGRAMS\Forminge Overlay\Uninstall Forminge Overlay.lnk"
  RMDir "$SMPROGRAMS\Forminge Overlay"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormingeOverlay"
  DeleteRegKey HKCU "Software\FormingeOverlay"
SectionEnd
