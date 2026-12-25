; Version 1.0.0 came with the official runner, which has files this one does not. Left behind
; by an update, the server would load them. Only these files of the app's own folder go.
!macro NSIS_HOOK_PREINSTALL
  ; The installer asks about a running app only after this: ask first, so that Cancel leaves
  ; the old version whole.
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  Delete "$INSTDIR\runner\ggml-cpu-*.dll"
  Delete "$INSTDIR\runner\libomp.dll"
  Delete "$INSTDIR\runner\LICENSE-LLVM-OpenMP"
  Delete "$INSTDIR\runner\release-b13689"
!macroend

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
