; The installer for Windows, made on any system with NSIS 3:
;   makensis -DFROM=FOLDER -DOUT=Tabard-Setup.exe -DVERSION=0.1.0 packaging/windows/tabard.nsi
; FROM holds tabard.exe and tabard-cli.exe. It installs for the current user, so Windows asks for
; no administrator. Designs and settings lie elsewhere and stay when Tabard is removed.

Target amd64-unicode
!include MUI2.nsh
!include FileFunc.nsh

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tabard"

Name "Tabard"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Tabard"
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText " "

VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "Tabard"
VIAddVersionKey FileDescription "Tabard setup"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey LegalCopyright ""

!define MUI_ICON "../icon.ico"
!define MUI_UNICON "../icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_WELCOMEPAGE_TITLE "Tabard"
!define MUI_WELCOMEPAGE_TEXT "A studio for coats of arms, flags, seals and badges.$\r$\n$\r$\nThis puts Tabard on your computer, with an entry in the Start menu and an icon on the desktop. If an older Tabard is there, it is replaced; your designs and settings stay.$\r$\n$\r$\nPress Install to begin."
!define MUI_FINISHPAGE_TITLE "Tabard is ready"
!define MUI_FINISHPAGE_TEXT "You will find it in the Start menu and on the desktop. Designs saved as .tabard files open with a double click."
!define MUI_FINISHPAGE_RUN "$INSTDIR\Tabard.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Tabard now"

!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes Tabard from your computer. Your designs and settings stay, in case you come back."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; A running program cannot be replaced or deleted.
!macro NOT_RUNNING
  retry:
    ClearErrors
    IfFileExists "$INSTDIR\Tabard.exe" 0 free
    FileOpen $0 "$INSTDIR\Tabard.exe" a
    IfErrors 0 close
      MessageBox MB_RETRYCANCEL|MB_ICONINFORMATION "Tabard is still open. Close it, then press Retry." /SD IDCANCEL IDRETRY retry
      Abort
  close:
    FileClose $0
  free:
!macroend

Section
  !insertmacro NOT_RUNNING
  SetOutPath "$INSTDIR"
  File "/oname=Tabard.exe" "${FROM}/tabard.exe"
  File "${FROM}/tabard-cli.exe"
  File "../../docs/CREDITS.md"
  File "../../docs/FONTS.md"
  WriteUninstaller "$INSTDIR\Remove Tabard.exe"

  CreateShortcut "$SMPROGRAMS\Tabard.lnk" "$INSTDIR\Tabard.exe"
  ; Whoever has thrown away the icon on the desktop does not want it back with every update.
  ReadRegStr $1 HKCU "${KEY}" "InstallLocation"
  StrCmp $1 "" 0 +2
    CreateShortcut "$DESKTOP\Tabard.lnk" "$INSTDIR\Tabard.exe"

  WriteRegStr HKCU "Software\Classes\.tabard" "" "Tabard.Design"
  WriteRegStr HKCU "Software\Classes\Tabard.Design" "" "Tabard design"
  WriteRegStr HKCU "Software\Classes\Tabard.Design\DefaultIcon" "" "$INSTDIR\Tabard.exe,0"
  WriteRegStr HKCU "Software\Classes\Tabard.Design\shell\open\command" "" '"$INSTDIR\Tabard.exe" "%1"'
  ${RefreshShellIcons}

  WriteRegStr HKCU "${KEY}" "DisplayName" "Tabard"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Tabard.exe"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Remove Tabard.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Remove Tabard.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
SectionEnd

Section Uninstall
  !insertmacro NOT_RUNNING
  Delete "$INSTDIR\Tabard.exe"
  Delete "$INSTDIR\tabard-cli.exe"
  Delete "$INSTDIR\CREDITS.md"
  Delete "$INSTDIR\FONTS.md"
  Delete "$INSTDIR\Remove Tabard.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Tabard.lnk"
  Delete "$DESKTOP\Tabard.lnk"
  DeleteRegKey HKCU "Software\Classes\Tabard.Design"
  DeleteRegKey HKCU "Software\Classes\.tabard"
  DeleteRegKey HKCU "${KEY}"
  ${RefreshShellIcons}
SectionEnd
