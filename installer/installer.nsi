; Installer Smart Download Manager (NSIS). Dibuat otomatis oleh GitHub Actions.
; Pemakaian: makensis /DVERSION=1.5.0 /DEXE=..\dist\SmartDownloadManager.exe installer\installer.nsi
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef EXE
  !define EXE "..\dist\SmartDownloadManager.exe"
!endif

!define APPNAME "Smart Download Manager"
!define APPEXE "SmartDownloadManager.exe"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SmartDownloadManager"

Name "${APPNAME}"
OutFile "..\dist\SmartDownloadManager-Setup.exe"
InstallDir "$PROGRAMFILES32\${APPNAME}"
InstallDirRegKey HKLM "Software\SmartDownloadManager" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "${APPNAME} ${VERSION}"

!define MUI_ICON "..\icons\icon.ico"
!define MUI_UNICON "..\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APPEXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Jalankan ${APPNAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Indonesian"

; Pemasangan senyap (/S) dipakai pembaruan otomatis: jalankan lagi aplikasinya setelah selesai.
; Lewat explorer.exe supaya aplikasi berjalan sebagai pengguna biasa, bukan sebagai administrator.
Function .onInstSuccess
  IfSilent 0 skiprun
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\${APPEXE}"'
  skiprun:
FunctionEnd

Section "Install"
  ; tutup aplikasi yang sedang berjalan agar berkasnya bisa diganti
  nsExec::Exec 'taskkill /F /IM ${APPEXE}'
  Sleep 500

  SetOutPath "$INSTDIR"
  File "/oname=${APPEXE}" "${EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\${APPEXE}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\Hapus ${APPNAME}.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\${APPEXE}"

  WriteRegStr HKLM "Software\SmartDownloadManager" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "${UNKEY}" "DisplayName" "${APPNAME}"
  WriteRegStr HKLM "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNKEY}" "Publisher" "Rama"
  WriteRegStr HKLM "${UNKEY}" "DisplayIcon" "$INSTDIR\${APPEXE}"
  WriteRegStr HKLM "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM ${APPEXE}'
  Sleep 500
  Delete "$INSTDIR\${APPEXE}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\${APPNAME}.lnk"
  Delete "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk"
  Delete "$SMPROGRAMS\${APPNAME}\Hapus ${APPNAME}.lnk"
  RMDir "$SMPROGRAMS\${APPNAME}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APPNAME}"
  DeleteRegKey HKLM "${UNKEY}"
  DeleteRegKey HKLM "Software\SmartDownloadManager"
  ; data pengguna (daftar unduhan, pengaturan) di %LOCALAPPDATA%\Smart Download Manager sengaja dibiarkan
SectionEnd
