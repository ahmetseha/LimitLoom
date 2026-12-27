; Earlier builds installed a second program. Nothing uses it any more.
!macro NSIS_HOOK_POSTINSTALL
  Delete "$INSTDIR\limitloom-claude-bridge.exe"
!macroend
