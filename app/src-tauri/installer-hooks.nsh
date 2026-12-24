; Bis v2.3.0 stand der aus der alten App-Kennung abgeleitete Herausgeber "thw" in der Registry.
; Beim Installieren und Deinstallieren den alten Schluessel entfernen.
!macro ALTEN_HERAUSGEBER_ENTFERNEN
  DeleteRegKey HKCU "Software\thw\${PRODUCTNAME}"
  DeleteRegKey /ifempty HKCU "Software\thw"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro ALTEN_HERAUSGEBER_ENTFERNEN
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro ALTEN_HERAUSGEBER_ENTFERNEN
!macroend
