; Puts mouse pointer, power plan, taskbar, startup entry and hosts file back
; before the files are removed. Notes and other data stay unless the user
; ticks the box of the uninstaller.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\nobledesktop.exe" --quit'
    ExecWait '"$INSTDIR\nobledesktop.exe" --restore'
  ${EndIf}
!macroend
