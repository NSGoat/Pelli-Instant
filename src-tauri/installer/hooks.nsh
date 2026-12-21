; Hooks of the NSIS installer (bundle > windows > nsis > installerHooks).

; The advisor's helpers (pelli-advisor.exe, pelli-advisor-cpu.exe) run beside
; the app. The installer closes the app, whose helpers quit with it, but one
; still finishing could keep its program from being replaced: end them first.
; $0 is kept as it was (taskkill's exit code, 128 when none runs, is not
; needed).
!macro PELLI_KILL_ADVISOR
  Push $0
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM pelli-advisor.exe'
  Pop $0
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM pelli-advisor-cpu.exe'
  Pop $0
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro PELLI_KILL_ADVISOR
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro PELLI_KILL_ADVISOR
!macroend
