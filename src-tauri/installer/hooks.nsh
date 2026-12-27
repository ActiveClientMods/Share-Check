; Adds the entry "Check with Share Check" to the menu of Explorer and removes it again.
; Windows 11 shows it under "Show more options". Tauri includes this file before the pages of the
; installer and calls the macros named NSIS_HOOK.

; Lets Windows scale the window on a screen with another scaling. Tauri sets PerMonitorV2, but then the
; titles of the first and the last page keep the wrong size there and are cut off
ManifestDPIAwareness System

; Calls a macro with the extension of each kind of file that Share Check can check
!macro ForEachFileType Action
  !insertmacro ${Action} ".pdf"
  !insertmacro ${Action} ".docx"
  !insertmacro ${Action} ".docm"
  !insertmacro ${Action} ".xlsx"
  !insertmacro ${Action} ".xlsm"
  !insertmacro ${Action} ".pptx"
  !insertmacro ${Action} ".pptm"
  !insertmacro ${Action} ".ppsx"
  !insertmacro ${Action} ".jpg"
  !insertmacro ${Action} ".jpeg"
  !insertmacro ${Action} ".png"
  !insertmacro ${Action} ".heic"
  !insertmacro ${Action} ".heif"
  !insertmacro ${Action} ".avif"
  !insertmacro ${Action} ".har"
  !insertmacro ${Action} ".log"
  !insertmacro ${Action} ".txt"
!macroend

!define EXPLORER_ENTRY "Software\Classes\SystemFileAssociations"

!macro AddExplorerEntry Extension
  WriteRegStr SHCTX "${EXPLORER_ENTRY}\${Extension}\shell\ShareCheck" "MUIVerb" "$R0"
  WriteRegStr SHCTX "${EXPLORER_ENTRY}\${Extension}\shell\ShareCheck" "Icon" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ; Shows the entry for up to 100 selected files instead of 15
  WriteRegStr SHCTX "${EXPLORER_ENTRY}\${Extension}\shell\ShareCheck" "MultiSelectModel" "Player"
  WriteRegStr SHCTX "${EXPLORER_ENTRY}\${Extension}\shell\ShareCheck\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
!macroend

!macro RemoveExplorerEntry Extension
  DeleteRegKey SHCTX "${EXPLORER_ENTRY}\${Extension}\shell\ShareCheck"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Push $R0
  StrCpy $R0 "Check with Share Check"
  ${If} $LANGUAGE == 1031 ; German
    StrCpy $R0 "Mit Share Check pr${U+00FC}fen"
  ${EndIf}
  !insertmacro ForEachFileType AddExplorerEntry
  Pop $R0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro ForEachFileType RemoveExplorerEntry
!macroend
