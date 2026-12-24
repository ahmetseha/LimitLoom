; Removes the status line entry that starts a program which is about to disappear.
; Updates keep it, and an entry written by the user is never touched.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$INSTDIR\limitloom-claude-bridge.exe" --uninstall'
    Pop $0
  ${EndIf}
!macroend
