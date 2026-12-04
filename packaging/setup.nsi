Unicode true
RequestExecutionLevel user
Name "KAIROX MANIA"
Caption "KAIROX MANIA — Instalator"
Icon "..\assets\kairox.ico"
OutFile "..\dist\KAIROX_MANIA_Setup.exe"
SetCompressor /SOLID lzma
SetOverwrite on
ShowInstDetails show
!include "MUI2.nsh"
!include "x64.nsh"
!define MUI_ICON "..\assets\kairox.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Zainstaluj KAIROX MANIA"
!define MUI_WELCOMEPAGE_TEXT "Kreator zainstaluje KAIROX MANIA i doda skrót do menu Start."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Polish"
VIProductVersion "1.6.0.0"
VIAddVersionKey /LANG=1045 "ProductName" "KAIROX MANIA"
VIAddVersionKey /LANG=1045 "CompanyName" "Kairox Mania"
VIAddVersionKey /LANG=1045 "FileDescription" "Instalator KAIROX MANIA"
VIAddVersionKey /LANG=1045 "FileVersion" "1.6.0"
VIAddVersionKey /LANG=1045 "LegalCopyright" "Kairox Mania"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Ta wersja gry wymaga 64-bitowego systemu Windows."
    Abort
  ${EndIf}
FunctionEnd

Section "KAIROX MANIA"
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "..\dist\KAIROX_MANIA.msi"
  IfSilent silent normal
  silent:
    ExecWait '"$WINDIR\Sysnative\msiexec.exe" /i "$PLUGINSDIR\KAIROX_MANIA.msi" /quiet /norestart' $0
    Goto result
  normal:
    ExecWait '"$WINDIR\Sysnative\msiexec.exe" /i "$PLUGINSDIR\KAIROX_MANIA.msi" /qb /norestart' $0
  result:
  ${If} $0 != 0
    ${AndIf} $0 != 3010
    SetErrorLevel $0
    IfSilent +2
    MessageBox MB_ICONSTOP "Instalacja nie powiodła się. Kod instalatora Windows: $0."
    Abort
  ${EndIf}
  DetailPrint "KAIROX MANIA zainstalowano. Gra jest dostępna w menu Start."
SectionEnd
