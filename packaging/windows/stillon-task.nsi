; StillOnTask — per-user Windows installer (NSIS 3, Unicode, Modern UI 2).
;
;   * No admin: RequestExecutionLevel user, installs under
;     %LOCALAPPDATA%\Programs\StillOnTask (the directory page can change it).
;   * Installs stillontask.exe, stillontask-nm.exe, LICENSE, README.md and
;     config.example.toml (when staged), plus a Start Menu shortcut.
;   * Writes the com.stillontask.host native-messaging manifest and points the
;     per-user Chrome, Edge and Brave NativeMessagingHosts keys at it. Only
;     that host name is touched; no other app's keys or files are modified.
;   * The uninstaller removes our files, shortcut, HKCU Run value, manifest and
;     registry keys. It asks before deleting %LOCALAPPDATA%\StillOnTask (config
;     and data); /KEEPDATA keeps that folder without asking. Uninstall is never
;     blocked.
;
; Compile-time defines (all optional; packaging/build-release.ps1 passes
; absolute paths and the version):
;   VERSION        version label (default 0.0.1)
;   SOURCE_DIR     staged folder with the binaries and docs
;   OUT_FILE       installer output path
;   EXTENSION_ID   pinned Chromium extension ID (32 chars, a-p)
;
; NOTE: EXTENSION_ID below is the pinned companion ID derived from the public
; manifest key in companion/scripts/extension-key.mjs and compiled into
; stillontask-nm.exe (crates/stillontask-nm/src/auth.rs PINNED_CHROMIUM_ORIGIN).
; Chrome, Edge and Brave derive the same ID from that key. If the pinned key is
; ever rotated, update all three places together. Only the bare 32-character ID
; belongs in the define; never use a wildcard or prefix.

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "WinMessages.nsh"

!ifndef VERSION
  !define VERSION "0.0.1"
!endif
!ifndef SOURCE_DIR
  !define SOURCE_DIR "..\..\dist\StillOnTask-${VERSION}-windows-x64"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "StillOnTask-${VERSION}-windows-x64-setup.exe"
!endif
!ifndef EXTENSION_ID
  !define EXTENSION_ID "gmhmgdaeinjaaajfejdjidgeclaemmjb"
!endif
!ifndef ICON_FILE
  !define ICON_FILE "assets\logo\stillon-task.ico"
!endif

!define APP_NAME "StillOnTask"
!define APP_EXE "stillontask.exe"
!define NM_EXE "stillontask-nm.exe"
!define HOST_NAME "com.stillontask.host"
!define HOST_MANIFEST "native-host\${HOST_NAME}.chromium.json"
!define REG_UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\StillOnTask"
!define REG_SETTINGS "Software\StillOnTask"
!define REG_RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define REG_CHROME_HOST "Software\Google\Chrome\NativeMessagingHosts\${HOST_NAME}"
!define REG_EDGE_HOST "Software\Microsoft\Edge\NativeMessagingHosts\${HOST_NAME}"
!define REG_BRAVE_HOST "Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\${HOST_NAME}"
!define DATA_DIR "$LOCALAPPDATA\StillOnTask"

Name "${APP_NAME} ${VERSION}"
BrandingText "${APP_NAME} ${VERSION} (unsigned build)"
OutFile "${OUT_FILE}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\StillOnTask"
InstallDirRegKey HKCU "${REG_SETTINGS}" "InstallDir"

!define MUI_ABORTWARNING
!if /FileExists "${ICON_FILE}"
  Icon "${ICON_FILE}"
  UninstallIcon "${ICON_FILE}"
  !define MUI_ICON "${ICON_FILE}"
  !define MUI_UNICON "${ICON_FILE}"
!endif
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE_DIR}\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Asks a running tray instance to exit (polite WM_CLOSE, retried once) so the
; installer can replace the executables.
Function CloseRunningTray
  FindWindow $0 "StillOnTask.HiddenWindow" "StillOnTask"
  StrCmp $0 0 close_tray_done
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    Sleep 1500
  FindWindow $0 "StillOnTask.HiddenWindow" "StillOnTask"
  StrCmp $0 0 close_tray_done
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    Sleep 1500
  close_tray_done:
FunctionEnd

; Writes the shared Chromium native-messaging manifest into
; $INSTDIR\native-host. The path value must be an absolute Windows path with
; backslashes escaped for JSON, so they are doubled here at runtime.
Function WriteNativeHostManifest
  StrCpy $R1 ""
  StrLen $R2 $INSTDIR
  StrCpy $R3 0

  manifest_escape_loop:
    IntCmp $R3 $R2 manifest_escape_done manifest_escape_body manifest_escape_done
  manifest_escape_body:
    StrCpy $R4 $INSTDIR 1 $R3
    StrCmp $R4 "\" manifest_escape_backslash
      StrCpy $R1 "$R1$R4"
      Goto manifest_escape_next
    manifest_escape_backslash:
      StrCpy $R1 "$R1\\"
    manifest_escape_next:
      IntOp $R3 $R3 + 1
      Goto manifest_escape_loop
  manifest_escape_done:

  ClearErrors
  FileOpen $R0 "$INSTDIR\${HOST_MANIFEST}" w
  IfErrors manifest_write_failed
    FileWrite $R0 "{$\n"
    FileWrite $R0 '  "name": "${HOST_NAME}",$\n'
    FileWrite $R0 '  "description": "StillOnTask companion bridge",$\n'
    FileWrite $R0 '  "path": "$R1\\${NM_EXE}",$\n'
    FileWrite $R0 '  "type": "stdio",$\n'
    FileWrite $R0 '  "allowed_origins": [$\n'
    FileWrite $R0 '    "chrome-extension://${EXTENSION_ID}/"$\n'
    FileWrite $R0 '  ]$\n'
    FileWrite $R0 "}$\n"
    FileClose $R0
    Return
  manifest_write_failed:
    DetailPrint "Warning: could not write $INSTDIR\${HOST_MANIFEST}"
FunctionEnd

Section "StillOnTask" SEC_APP
  SectionIn RO
  SetShellVarContext current
  SetOverwrite on
  SetOutPath "$INSTDIR"

  ; Upgrade path: warn that browser-connected companion hosts can keep
  ; stillontask-nm.exe in use, then ask the tray to exit before replacing files.
  IfSilent upgrade_notice_done
  IfFileExists "$INSTDIR\${NM_EXE}" upgrade_notice upgrade_notice_done
  upgrade_notice:
    MessageBox MB_OK|MB_ICONINFORMATION "Setup will close a running StillOnTask tray.$\n$\nIf a browser is connected to the StillOnTask Companion, close that browser window first: it can keep stillontask-nm.exe in use and make the upgrade fail." IDOK
  upgrade_notice_done:
  Call CloseRunningTray

  File /oname=${APP_EXE} "${SOURCE_DIR}\${APP_EXE}"
  File /oname=${NM_EXE} "${SOURCE_DIR}\${NM_EXE}"
  File /oname=LICENSE "${SOURCE_DIR}\LICENSE"
  File /oname=README.md "${SOURCE_DIR}\README.md"
  !if /FileExists "${SOURCE_DIR}\config.example.toml"
    File /oname=config.example.toml "${SOURCE_DIR}\config.example.toml"
  !endif

  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Start Menu shortcut for the current user.
  CreateDirectory "$SMPROGRAMS"
  CreateShortCut "$SMPROGRAMS\StillOnTask.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0 SW_SHOWNORMAL "" "StillOnTask"

  ; Add or Remove Programs entry and remembered install location (HKCU only).
  WriteRegStr HKCU "${REG_SETTINGS}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${REG_SETTINGS}" "Version" "${VERSION}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "Publisher" "Arudchayan"
  WriteRegStr HKCU "${REG_UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${REG_UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoRepair" 1

  ; Native-messaging host registration (per user, one shared manifest file).
  CreateDirectory "$INSTDIR\native-host"
  Call WriteNativeHostManifest
  WriteRegStr HKCU "${REG_CHROME_HOST}" "" "$INSTDIR\${HOST_MANIFEST}"
  WriteRegStr HKCU "${REG_EDGE_HOST}" "" "$INSTDIR\${HOST_MANIFEST}"
  WriteRegStr HKCU "${REG_BRAVE_HOST}" "" "$INSTDIR\${HOST_MANIFEST}"

  DetailPrint "StillOnTask ${VERSION} installed for the current user."
  DetailPrint "Unsigned build: no code signature; SHA-256 checksums accompany every release."
SectionEnd

Section "Uninstall"
  SetShellVarContext current

  ; Ask a running tray instance to exit so its executables can be removed.
  ; This is a polite WM_CLOSE, not a forced kill; uninstall is never blocked.
  FindWindow $0 "StillOnTask.HiddenWindow" "StillOnTask"
  StrCmp $0 0 uninstall_no_window
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    Sleep 500
  uninstall_no_window:

  Delete "$SMPROGRAMS\StillOnTask.lnk"

  ; Remove only files this installer owns.
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\${NM_EXE}"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\config.example.toml"
  Delete "$INSTDIR\${HOST_MANIFEST}"
  RMDir "$INSTDIR\native-host"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  ; Only our own Run value, native-host keys and app keys. A browser host key
  ; is removed only when its default value still points at our manifest
  ; (matches companion/scripts/uninstall-host.ps1); keys pointing at another
  ; install or a dev registration are left untouched.
  DeleteRegValue HKCU "${REG_RUN}" "StillOnTask"
  StrCpy $R0 "$INSTDIR\${HOST_MANIFEST}"
  ReadRegStr $1 HKCU "${REG_CHROME_HOST}" ""
  StrCmp $1 $R0 0 uninstall_chrome_host_done
    DeleteRegKey HKCU "${REG_CHROME_HOST}"
  uninstall_chrome_host_done:
  ReadRegStr $1 HKCU "${REG_EDGE_HOST}" ""
  StrCmp $1 $R0 0 uninstall_edge_host_done
    DeleteRegKey HKCU "${REG_EDGE_HOST}"
  uninstall_edge_host_done:
  ReadRegStr $1 HKCU "${REG_BRAVE_HOST}" ""
  StrCmp $1 $R0 0 uninstall_brave_host_done
    DeleteRegKey HKCU "${REG_BRAVE_HOST}"
  uninstall_brave_host_done:
  DeleteRegKey HKCU "${REG_UNINSTALL}"
  DeleteRegKey HKCU "${REG_SETTINGS}"

  ; Data folder: %LOCALAPPDATA%\StillOnTask (config.toml, data\, logs).
  ; /KEEPDATA keeps it silently. Otherwise a silent uninstall deletes it, and
  ; an interactive uninstall asks with Delete as the default button.
  StrCpy $R8 0
  ${GetOptions} $CMDLINE "/KEEPDATA" $R0
  IfErrors uninstall_keepparse_done
    StrCpy $R8 1
  uninstall_keepparse_done:

  StrCmp $R8 1 uninstall_data_keep
  IfSilent uninstall_data_delete
    MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON1 "Also delete your StillOnTask data?$\n$\nYes removes $LOCALAPPDATA\StillOnTask (config.toml, saved usage data and logs).$\nChoose No to keep it for a future install." IDYES uninstall_data_delete IDNO uninstall_data_keep
  uninstall_data_delete:
    RMDir /r "${DATA_DIR}"
  uninstall_data_keep:
SectionEnd
