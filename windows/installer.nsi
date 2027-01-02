; LitePlay Windows Installer (NSIS MUI2)
; Build with:
;   makensis -DVERSION=4.9.8 -DVARIANT="" -DEXE_PATH="LitePlay-4.9.8-x64.exe" -DOUT_FILE="LitePlay-4.9.8-Setup-x64.exe" windows/installer.nsi
;   makensis -DVERSION=4.9.8 -DVARIANT=" (With Codecs)" -DEXE_PATH="LitePlay-4.9.8-with-codecs-x64.exe" -DOUT_FILE="LitePlay-4.9.8-with-codecs-Setup-x64.exe" windows/installer.nsi

!include "MUI2.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "4.9.8"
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

Name "LitePlay ${VERSION}${VARIANT}"
OutFile "${OUT_FILE}"
InstallDir "$PROGRAMFILES64\LitePlay"
InstallDirRegKey HKLM "Software\LitePlay" "InstallDir"
RequestExecutionLevel admin
Unicode True
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\liteplay.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch LitePlay"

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

  WriteRegStr HKLM "Software\LitePlay" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\LitePlay" "Version" "${VERSION}"

  ; Start Menu & Desktop shortcuts
  CreateDirectory "$SMPROGRAMS\LitePlay"
  CreateShortcut "$SMPROGRAMS\LitePlay\LitePlay.lnk" "$INSTDIR\liteplay.exe"
  CreateShortcut "$SMPROGRAMS\LitePlay\Uninstall LitePlay.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\LitePlay.lnk" "$INSTDIR\liteplay.exe"

  ; Register "Open With" application for common media formats
  WriteRegStr HKCR "Applications\liteplay.exe" "FriendlyAppName" "LitePlay"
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
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "Publisher" "LitePlay Contributors"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "URLInfoAbout" "https://github.com/Ahmad-Ali-AK/LitePlay"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "DisplayIcon" "$INSTDIR\liteplay.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\LitePlay" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\liteplay.exe"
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
