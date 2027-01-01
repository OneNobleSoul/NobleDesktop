; Texts of our own steps. The installer has no other place for them.
!macro NOBLE_TEXTS
  ${If} $LANGUAGE = 1031
    StrCpy $1 "Nicht alles in Windows ließ sich zurücksetzen, zum Beispiel die Websperre und ihr Programm unter „Programme“. Dafür fragt Windows nach Administratorrechten.$\r$\n$\r$\nWiederholen: noch einmal versuchen$\r$\nIgnorieren: trotzdem entfernen"
  ${Else}
    StrCpy $1 "Not everything in Windows could be put back, for example the site blocker and its program in “Program Files”. Windows asks for administrator rights for it.$\r$\n$\r$\nRetry: try again$\r$\nIgnore: remove anyway"
  ${EndIf}
!macroend

; An update must not simply kill the running app, it still has to bring the taskbar back.
!macro NSIS_HOOK_PREINSTALL
  ${If} ${FileExists} "$INSTDIR\nobledesktop.exe"
    ExecWait '"$INSTDIR\nobledesktop.exe" --quit'
  ${EndIf}
!macroend

; Puts mouse pointer, power plan, taskbar, desktop icons, startup entry and hosts file back
; and takes the helper of the site blocker away, before the files are removed. Also
; ends the running app. Notes, settings and other data stay unless the user ticks
; the box of the uninstaller.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    Push $0
    Push $1
    !insertmacro NOBLE_TEXTS
    ${Do}
      ClearErrors
      ExecWait '"$INSTDIR\nobledesktop.exe" --restore --keep-settings' $0
      ${If} ${Errors}
      ${OrIf} $0 = 0
      ${OrIf} ${Silent}
      ${OrIf} $PassiveMode = 1
        ${ExitDo}
      ${EndIf}
      MessageBox MB_ABORTRETRYIGNORE|MB_ICONEXCLAMATION "$1" IDRETRY noble_retry IDIGNORE noble_ignore
      Abort
      noble_ignore:
        ${ExitDo}
      noble_retry:
    ${Loop}
    Pop $1
    Pop $0
  ${EndIf}
!macroend

; The template only knows the folder of the web views. Ours has another name.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\NobleDesktop"
  ${EndIf}
!macroend
