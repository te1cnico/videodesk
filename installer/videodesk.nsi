; Instalador do VideoDesk (por usuario, sem pedir administrador).
; Compilar a partir desta pasta:  makensis videodesk.nsi
Unicode true
!include "MUI2.nsh"

!define NAME "VideoDesk"
!ifndef VERSION
  !define VERSION "1.6.2"
!endif
!define AUTHOR "Ezequiel Schuster"
!define SITE "https://informatica-ezequiel.web.app"
!define EXE "VideoDesk.exe"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\VideoDesk"
!ifndef SOURCE
  !define SOURCE "..\target\release\videodesk.exe"
!endif

Name "${NAME}"
OutFile "VideoDesk-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\VideoDesk"
SetCompressor /SOLID lzma
BrandingText "${NAME} - ${AUTHOR}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1046 "ProductName" "${NAME}"
VIAddVersionKey /LANG=1046 "CompanyName" "${AUTHOR}"
VIAddVersionKey /LANG=1046 "FileDescription" "Instalador do ${NAME}"
VIAddVersionKey /LANG=1046 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1046 "LegalCopyright" "${AUTHOR} - ${SITE}"

!define MUI_ICON "..\res\app.ico"
!define MUI_UNICON "..\res\app.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "$(FINISH_RUN)"
!define MUI_FINISHPAGE_LINK "$(FINISH_LINK)"
!define MUI_FINISHPAGE_LINK_LOCATION "${SITE}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; O instalador usa o idioma do Windows; se nao houver traducao, fica em ingles (o primeiro da lista).
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"

LangString FINISH_RUN ${LANG_ENGLISH} "Open VideoDesk"
LangString FINISH_RUN ${LANG_PORTUGUESEBR} "Abrir o VideoDesk"
LangString FINISH_RUN ${LANG_SPANISH} "Abrir VideoDesk"
LangString FINISH_RUN ${LANG_FRENCH} "Ouvrir VideoDesk"
LangString FINISH_RUN ${LANG_GERMAN} "VideoDesk öffnen"

LangString FINISH_LINK ${LANG_ENGLISH} "Creator's website: ${AUTHOR}"
LangString FINISH_LINK ${LANG_PORTUGUESEBR} "Site do criador: ${AUTHOR}"
LangString FINISH_LINK ${LANG_SPANISH} "Sitio del creador: ${AUTHOR}"
LangString FINISH_LINK ${LANG_FRENCH} "Site du créateur : ${AUTHOR}"
LangString FINISH_LINK ${LANG_GERMAN} "Website des Entwicklers: ${AUTHOR}"

Section "Install"
  ; Fecha uma copia aberta para poder substituir o arquivo.
  nsExec::Exec 'taskkill /F /IM ${EXE}'
  Sleep 800
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${SOURCE}"
  File "..\LEIA-ME.md"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"

  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${EXE}"
  CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\${EXE}"

  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "${AUTHOR}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTALL}" "URLInfoAbout" "${SITE}"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM ${EXE}'
  Sleep 800
  ; Remove o inicio automatico (tarefa agendada e registro).
  ExecWait '"$INSTDIR\${EXE}" --cleanup'

  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\LEIA-ME.md"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"
  Delete "$DESKTOP\${NAME}.lnk"
  Delete "$APPDATA\VideoDesk\config.txt"
  Delete "$APPDATA\VideoDesk\diagnostico.txt"
  Delete "$APPDATA\VideoDesk\padrao.mp4"
  Delete "$APPDATA\VideoDesk\capuz-amarelo.mp4"
  Delete "$APPDATA\VideoDesk\capuz-branco.mp4"
  Delete "$APPDATA\VideoDesk\luffy.mp4"
  Delete "$APPDATA\VideoDesk\coelho-verde.mp4"
  Delete "$APPDATA\VideoDesk\samurai.mp4"
  Delete "$APPDATA\VideoDesk\hinatas.mp4"
  RMDir "$APPDATA\VideoDesk"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
