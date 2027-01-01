; Lets a person choose Foldwing for mail links in the Windows settings. It does not take over by itself.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\Foldwing.mailto" "" "Foldwing"
  WriteRegStr SHCTX "Software\Classes\Foldwing.mailto" "URL Protocol" ""
  WriteRegStr SHCTX "Software\Classes\Foldwing.mailto\DefaultIcon" "" "$INSTDIR\foldwing.exe,0"
  WriteRegStr SHCTX "Software\Classes\Foldwing.mailto\shell\open\command" "" '"$INSTDIR\foldwing.exe" "%1"'
  WriteRegStr SHCTX "Software\Clients\Mail\Foldwing" "" "Foldwing"
  WriteRegStr SHCTX "Software\Clients\Mail\Foldwing\Capabilities" "ApplicationName" "Foldwing"
  WriteRegStr SHCTX "Software\Clients\Mail\Foldwing\Capabilities" "ApplicationDescription" "A calm mail app for your own computer"
  WriteRegStr SHCTX "Software\Clients\Mail\Foldwing\Capabilities\URLAssociations" "mailto" "Foldwing.mailto"
  WriteRegStr SHCTX "Software\RegisteredApplications" "Foldwing" "Software\Clients\Mail\Foldwing\Capabilities"
!macroend
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
  DeleteRegKey SHCTX "Software\Classes\Foldwing.mailto"
  DeleteRegKey SHCTX "Software\Clients\Mail\Foldwing"
  DeleteRegValue SHCTX "Software\RegisteredApplications" "Foldwing"
!macroend
