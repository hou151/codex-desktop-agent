Unicode true
ManifestDPIAware true

!ifndef ROOT
  !define ROOT "..\.."
!endif
!ifndef OUT
  !define OUT "${ROOT}\dist\codex-desktop_0.1.0_windows-x64_setup.exe"
!endif

Name "Codex Desktop"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\Codex Desktop"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
Icon "${ROOT}\packaging\windows\codex-desktop.ico"
UninstallIcon "${ROOT}\packaging\windows\codex-desktop.ico"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "${ROOT}\build\windows\CodexDesktop\*.*"
  CreateDirectory "$SMPROGRAMS\Codex Desktop"
  CreateShortcut "$SMPROGRAMS\Codex Desktop\Codex Desktop.lnk" "$INSTDIR\codex-desktop.exe" "" "$INSTDIR\codex-desktop.ico" 0
  CreateShortcut "$DESKTOP\Codex Desktop.lnk" "$INSTDIR\codex-desktop.exe" "" "$INSTDIR\codex-desktop.ico" 0
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop" "DisplayName" "Codex Desktop"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop" "Publisher" "Local Builder"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop" "DisplayVersion" "0.1.0"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop" "DisplayIcon" "$INSTDIR\codex-desktop.ico"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\Codex Desktop.lnk"
  Delete "$SMPROGRAMS\Codex Desktop\Codex Desktop.lnk"
  RMDir "$SMPROGRAMS\Codex Desktop"
  Delete "$INSTDIR\codex-desktop.exe"
  Delete "$INSTDIR\codex-desktop.ico"
  Delete "$INSTDIR\codex.exe"
  Delete "$INSTDIR\libgcc_s_seh-1.dll"
  Delete "$INSTDIR\libstdc++-6.dll"
  Delete "$INSTDIR\libwinpthread-1.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE.txt"
  RMDir /r "$INSTDIR\bin"
  RMDir /r "$INSTDIR\default-skills"
  RMDir /r "$INSTDIR\fonts"
  RMDir /r "$INSTDIR\vendor"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\CodexDesktop"
SectionEnd
