; LitePlay Windows Installer (NSIS MUI2)
; Build with:
;   makensis -DVERSION=5.1.3 -DVARIANT="" -DEXE_PATH="LitePlay-5.1.3-x64.exe" -DOUT_FILE="LitePlay-5.1.3-Setup-x64.exe" windows/installer.nsi
;   makensis -DVERSION=5.1.3 -DVARIANT=" (With Codecs)" -DEXE_PATH="LitePlay-5.1.3-with-codecs-x64.exe" -DOUT_FILE="LitePlay-5.1.3-with-codecs-Setup-x64.exe" windows/installer.nsi

!include "MUI2.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "5.1.3"
!endif
!ifndef VARIANT
  !define VARIANT ""
!endif
!ifndef EXE_PATH
  !define EXE_PATH "LitePlay-${VERSION}-x64.exe"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "LitePlay-${VERSION}-Setup-x64.exe"
!endif

!define APP_AUTHOR "Ahmed Ali (احمد)"
!define APP_URL "https://github.com/Ahmad-Ali-AK/LitePlay"

Name "LitePlay ${VERSION}${VARIANT}"
OutFile "${OUT_FILE}"
InstallDir "$PROGRAMFILES64\LitePlay"
InstallDirRegKey HKLM "Software\LitePlay" "InstallDir"
RequestExecutionLevel admin
Unicode True
SetCompressor /SOLID lzma

Icon "liteplay.ico"
UninstallIcon "liteplay.ico"
BrandingText "LitePlay by ${APP_AUTHOR} — ${APP_URL}"

!define MUI_ICON "liteplay.ico"
!define MUI_UNICON "liteplay.ico"
!define MUI_ABORTWARNING

!define MUI_WELCOMEPAGE_TITLE "Welcome to LitePlay ${VERSION}${VARIANT}"
!define MUI_WELCOMEPAGE_TEXT "Lightweight, fast, bloat-free media player built in Rust with GDI+ HD vector UI and libmpv.$\r$\n$\r$\nCreated by: ${APP_AUTHOR}$\r$\nGitHub: ${APP_URL}$\r$\n$\r$\nFeatures: hardware decoding, 9 heritage themes & 5 fonts, audio/subtitle tracks, A-B loop, screenshots, playlists, network streams, drag-and-drop, and classic hotkeys.$\r$\n$\r$\nClick Next to continue."

!define MUI_FINISHPAGE_RUN "$INSTDIR\liteplay.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch LitePlay"
!define MUI_FINISHPAGE_LINK "Visit GitHub: ${APP_URL}"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "LitePlay (Required)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "/oname=liteplay.exe" "${EXE_PATH}"
  File "liteplay.ico"

  WriteRegStr HKLM "Software\LitePlay" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\LitePlay" "Version" "${VERSION}"
  WriteRegStr HKLM "Software\LitePlay" "Author" "${APP_AUTHOR}"
  WriteRegStr HKLM "Software\LitePlay" "URL" "${APP_URL}"

  ; Start Menu & Desktop shortcuts with explicit icon
  CreateDirectory "$SMPROGRAMS\LitePlay"
  CreateShortcut "$SMPROGRAMS\LitePlay\LitePlay.lnk" "$INSTDIR\liteplay.exe" "" "$INSTDIR\liteplay.exe" 0
  CreateShortcut "$SMPROGRAMS\LitePlay\Uninstall LitePlay.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\liteplay.ico" 0
  CreateShortcut "$DESKTOP\LitePlay.lnk" "$INSTDIR\liteplay.exe" "" "$INSTDIR\liteplay.exe" 0

  ; Register "Open With" application + icon for common media formats
  WriteRegStr HKCR "Applications\liteplay.exe" "FriendlyAppName" "LitePlay"
  WriteRegStr HKCR "Applications\liteplay.exe\DefaultIcon" "" '"$INSTDIR\liteplay.ico",0'
  WriteRegStr HKCR "Applications\liteplay.exe\shell\open\command" "" '"$INSTDIR\liteplay.exe" "%1"'
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".mp4" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".mkv" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".avi" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".mov" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".webm" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".wmv" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".flv" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".m4v" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".ts" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".mp3" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".flac" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".wav" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".ogg" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".opus" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".m4a" ""
  WriteRegStr HKCR "Applications\liteplay.exe\SupportedTypes" ".aac" ""

  ; Add/Remove Programs metadata
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "DisplayName" "LitePlay ${VERSION}${VARIANT}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "Publisher" "${APP_AUTHOR}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "HelpLink" "${APP_URL}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "DisplayIcon" "$INSTDIR\liteplay.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\liteplay.exe"
  Delete "$INSTDIR\liteplay.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\LitePlay\LitePlay.lnk"
  Delete "$SMPROGRAMS\LitePlay\Uninstall LitePlay.lnk"
  RMDir "$SMPROGRAMS\LitePlay"
  Delete "$DESKTOP\LitePlay.lnk"

  DeleteRegKey HKCR "Applications\liteplay.exe"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay"
  DeleteRegKey HKLM "Software\LitePlay"
SectionEnd
