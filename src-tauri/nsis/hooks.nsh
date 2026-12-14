; Windows 10/11 File Associations, Default Handler & Open With capability registration for all Vistra formats

!macro NSIS_HOOK_POSTINSTALL
  ; Remove legacy PhotoPeak and MediaPeak registrations if present
  DeleteRegValue SHCTX "Software\RegisteredApplications" "PhotoPeak"
  DeleteRegKey SHCTX "Software\PhotoPeak\Capabilities"
  DeleteRegValue SHCTX "Software\RegisteredApplications" "MediaPeak"
  DeleteRegKey SHCTX "Software\MediaPeak\Capabilities"
  DeleteRegKey SHCTX "Software\Classes\MediaPeak Media"

  ; Register Vistra ProgId & Open Command
  WriteRegStr SHCTX "Software\Classes\Vistra Media" "" "Vistra Media File"
  WriteRegStr SHCTX "Software\Classes\Vistra Media\DefaultIcon" "" "$INSTDIR\${MAINBINARYNAME}.exe,0"
  WriteRegStr SHCTX "Software\Classes\Vistra Media\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""

  ; Register Vistra Capabilities for Windows Default Apps
  WriteRegStr SHCTX "Software\Vistra\Capabilities" "ApplicationName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "Software\Vistra\Capabilities" "ApplicationDescription" "Fast photo, video & audio viewer, advanced media player, and non-destructive photo editor for Windows."
  WriteRegStr SHCTX "Software\RegisteredApplications" "Vistra" "Software\Vistra\Capabilities"

  ${ForEach} $R0 0 84 + 1
    ${Switch} $R0
      ${Case} 0
        StrCpy $R1 ".jpg"
      ${Case} 1
        StrCpy $R1 ".jpeg"
      ${Case} 2
        StrCpy $R1 ".jpe"
      ${Case} 3
        StrCpy $R1 ".jfif"
      ${Case} 4
        StrCpy $R1 ".png"
      ${Case} 5
        StrCpy $R1 ".apng"
      ${Case} 6
        StrCpy $R1 ".webp"
      ${Case} 7
        StrCpy $R1 ".avif"
      ${Case} 8
        StrCpy $R1 ".aviv"
      ${Case} 9
        StrCpy $R1 ".gif"
      ${Case} 10
        StrCpy $R1 ".bmp"
      ${Case} 11
        StrCpy $R1 ".dib"
      ${Case} 12
        StrCpy $R1 ".tif"
      ${Case} 13
        StrCpy $R1 ".tiff"
      ${Case} 14
        StrCpy $R1 ".ico"
      ${Case} 15
        StrCpy $R1 ".svg"
      ${Case} 16
        StrCpy $R1 ".tga"
      ${Case} 17
        StrCpy $R1 ".qoi"
      ${Case} 18
        StrCpy $R1 ".mp4"
      ${Case} 19
        StrCpy $R1 ".m4v"
      ${Case} 20
        StrCpy $R1 ".webm"
      ${Case} 21
        StrCpy $R1 ".mkv"
      ${Case} 22
        StrCpy $R1 ".mov"
      ${Case} 23
        StrCpy $R1 ".avi"
      ${Case} 24
        StrCpy $R1 ".wmv"
      ${Case} 25
        StrCpy $R1 ".flv"
      ${Case} 26
        StrCpy $R1 ".ogv"
      ${Case} 27
        StrCpy $R1 ".3gp"
      ${Case} 28
        StrCpy $R1 ".ts"
      ${Case} 29
        StrCpy $R1 ".mts"
      ${Case} 30
        StrCpy $R1 ".m2ts"
      ${Case} 31
        StrCpy $R1 ".mpg"
      ${Case} 32
        StrCpy $R1 ".mpeg"
      ${Case} 33
        StrCpy $R1 ".mp3"
      ${Case} 34
        StrCpy $R1 ".wav"
      ${Case} 35
        StrCpy $R1 ".flac"
      ${Case} 36
        StrCpy $R1 ".aac"
      ${Case} 37
        StrCpy $R1 ".m4a"
      ${Case} 38
        StrCpy $R1 ".m4b"
      ${Case} 39
        StrCpy $R1 ".m4p"
      ${Case} 40
        StrCpy $R1 ".m4r"
      ${Case} 41
        StrCpy $R1 ".ogg"
      ${Case} 42
        StrCpy $R1 ".oga"
      ${Case} 43
        StrCpy $R1 ".opus"
      ${Case} 44
        StrCpy $R1 ".wma"
      ${Case} 45
        StrCpy $R1 ".weba"
      ${Case} 46
        StrCpy $R1 ".mka"
      ${Case} 47
        StrCpy $R1 ".aiff"
      ${Case} 48
        StrCpy $R1 ".aif"
      ${Case} 49
        StrCpy $R1 ".aifc"
      ${Case} 50
        StrCpy $R1 ".alac"
      ${Case} 51
        StrCpy $R1 ".ape"
      ${Case} 52
        StrCpy $R1 ".wv"
      ${Case} 53
        StrCpy $R1 ".wvc"
      ${Case} 54
        StrCpy $R1 ".mpc"
      ${Case} 55
        StrCpy $R1 ".dsf"
      ${Case} 56
        StrCpy $R1 ".dff"
      ${Case} 57
        StrCpy $R1 ".ac3"
      ${Case} 58
        StrCpy $R1 ".eac3"
      ${Case} 59
        StrCpy $R1 ".dts"
      ${Case} 60
        StrCpy $R1 ".dtshd"
      ${Case} 61
        StrCpy $R1 ".tta"
      ${Case} 62
        StrCpy $R1 ".tak"
      ${Case} 63
        StrCpy $R1 ".spx"
      ${Case} 64
        StrCpy $R1 ".ra"
      ${Case} 65
        StrCpy $R1 ".ram"
      ${Case} 66
        StrCpy $R1 ".amr"
      ${Case} 67
        StrCpy $R1 ".awb"
      ${Case} 68
        StrCpy $R1 ".caf"
      ${Case} 69
        StrCpy $R1 ".au"
      ${Case} 70
        StrCpy $R1 ".snd"
      ${Case} 71
        StrCpy $R1 ".voc"
      ${Case} 72
        StrCpy $R1 ".gsm"
      ${Case} 73
        StrCpy $R1 ".3ga"
      ${Case} 74
        StrCpy $R1 ".mp1"
      ${Case} 75
        StrCpy $R1 ".mp2"
      ${Case} 76
        StrCpy $R1 ".mpa"
      ${Case} 77
        StrCpy $R1 ".mid"
      ${Case} 78
        StrCpy $R1 ".midi"
      ${Case} 79
        StrCpy $R1 ".rmi"
      ${Case} 80
        StrCpy $R1 ".mod"
      ${Case} 81
        StrCpy $R1 ".xm"
      ${Case} 82
        StrCpy $R1 ".it"
      ${Case} 83
        StrCpy $R1 ".s3m"
      ${Case} 84
        StrCpy $R1 ".kar"
    ${EndSwitch}
    ; Set Vistra as default handler for this extension
    WriteRegStr SHCTX "Software\Classes\$R1" "" "Vistra Media"
    WriteRegStr SHCTX "Software\Vistra\Capabilities\FileAssociations" "$R1" "Vistra Media"
    WriteRegStr SHCTX "Software\Classes\$R1\OpenWithProgids" "Vistra Media" ""
    WriteRegStr SHCTX "Software\Classes\Applications\${MAINBINARYNAME}.exe\SupportedTypes" "$R1" ""
  ${Next}

  WriteRegStr SHCTX "Software\Classes\Applications\${MAINBINARYNAME}.exe\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""

  ; Notify Windows Shell to refresh file associations & icons immediately
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue SHCTX "Software\RegisteredApplications" "Vistra"
  DeleteRegKey SHCTX "Software\Vistra\Capabilities"
  DeleteRegKey SHCTX "Software\Classes\Vistra Media"
  DeleteRegKey SHCTX "Software\Classes\Applications\${MAINBINARYNAME}.exe"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
!macroend
