; Magpie's local AI models take gigabytes in the local app data folder.
; They go whenever Magpie is uninstalled, even when the user keeps the rest
; of its data (the uninstaller's "Delete the application data" box removes
; everything). An update reinstalls Magpie and keeps them.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    RmDir /r "$LOCALAPPDATA\${BUNDLEID}\models"
  ${EndIf}
!macroend
