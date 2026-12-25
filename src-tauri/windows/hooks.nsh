; Uninstalling asks whether to remove the downloaded model too. Updates and silent
; uninstalls keep it, so it is never downloaded twice by accident.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\model\*.*"
    ${If} ${Cmd} `MessageBox MB_YESNO|MB_ICONQUESTION "Also remove the reading model (2.5 GB)?$\r$\n$\r$\nKeep it if you will install the app again. Your applications and documents are not touched either way." /SD IDNO IDYES`
      RMDir /r "$LOCALAPPDATA\${BUNDLEID}\model"
    ${EndIf}
  ${EndIf}
!macroend
