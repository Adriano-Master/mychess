; MyChess: file associations for the NSIS installer (per user, no administrator).
; Spec: docs/specs/m9-4-distribuicao-e-primeira-execucao.md (D4021, D4041-D4050).
;
; How to use in the installer script (MUI2):
;   1. install the icon next to the executable:
;        File "..\assets\brand\icon\mychess.ico"        ; -> $INSTDIR\mychess.ico
;   2. after the `!insertmacro MUI_LANGUAGE` lines and after the main section:
;        !include "file-associations.nsh"
;      That adds three optional sections (check boxes on the components page:
;      .si4 and .epd checked, .pgn unchecked) and the macros below.
;   3. in the uninstaller section, call:
;        Call un.MyChess_RemoveAssociations
;      It removes everything the installer may have registered, whichever boxes
;      were checked, and leaves foreign keys alone.
;
; Everything lives under HKCU\Software, so the installer runs with
; `RequestExecutionLevel user` and `SetShellVarContext current`.
;
; Keys written per extension EXT (si4, pgn, epd), ProgID = MyChess.EXT:
;   Software\Classes\MyChess.EXT                          (Default) description, FriendlyTypeName
;   Software\Classes\MyChess.EXT\DefaultIcon              "$INSTDIR\mychess.ico"
;   Software\Classes\MyChess.EXT\shell\open\command       "$INSTDIR\mychess.exe" "%1"
;   Software\Classes\.EXT\OpenWithProgids                 MyChess.EXT = ""
;   Software\Classes\.EXT                                 (Default) = MyChess.EXT, only if it was empty
;   Software\Classes\Applications\mychess.exe             FriendlyAppName, shell\open\command,
;                                                         SupportedTypes\.EXT
;   Software\MyChess\Capabilities                         ApplicationName/Description,
;                                                         FileAssociations\.EXT = MyChess.EXT
;   Software\RegisteredApplications                       MyChess = Software\MyChess\Capabilities
; Windows 8 and later protect the user's default program (UserChoice), so the
; installer only offers MyChess; the user picks it in "Open with" or in
; Settings > Default apps (the Capabilities key puts MyChess in that list).

!ifndef MYCHESS_EXE
  !define MYCHESS_EXE "mychess.exe"
!endif
!ifndef MYCHESS_ICO
  !define MYCHESS_ICO "mychess.ico"
!endif

!define MYCHESS_CLASSES "Software\Classes"
!define MYCHESS_CAPS "Software\MyChess\Capabilities"

!ifndef LANG_ENGLISH
  !define LANG_ENGLISH 1033
!endif
LangString MYCHESS_DESC_SI4 ${LANG_ENGLISH} "Scid chess database"
LangString MYCHESS_DESC_PGN ${LANG_ENGLISH} "PGN chess games"
LangString MYCHESS_DESC_EPD ${LANG_ENGLISH} "EPD chess positions"
LangString MYCHESS_SEC_SI4 ${LANG_ENGLISH} "Associate .si4 files (chess databases)"
LangString MYCHESS_SEC_PGN ${LANG_ENGLISH} "Associate .pgn files (games)"
LangString MYCHESS_SEC_EPD ${LANG_ENGLISH} "Associate .epd files (positions)"
!ifdef LANG_PORTUGUESEBR
  LangString MYCHESS_DESC_SI4 ${LANG_PORTUGUESEBR} "Base de dados de xadrez do Scid"
  LangString MYCHESS_DESC_PGN ${LANG_PORTUGUESEBR} "Partidas de xadrez PGN"
  LangString MYCHESS_DESC_EPD ${LANG_PORTUGUESEBR} "Posições de xadrez EPD"
  LangString MYCHESS_SEC_SI4 ${LANG_PORTUGUESEBR} "Associar arquivos .si4 (bases de dados)"
  LangString MYCHESS_SEC_PGN ${LANG_PORTUGUESEBR} "Associar arquivos .pgn (partidas)"
  LangString MYCHESS_SEC_EPD ${LANG_PORTUGUESEBR} "Associar arquivos .epd (posições)"
!endif

; Tells Explorer that associations changed (SHCNE_ASSOCCHANGED, SHCNF_IDLIST).
!macro MyChess_NotifyShell
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

; The application entry shared by all extensions (idempotent).
!macro MyChess_RegisterApplication
  WriteRegStr HKCU "${MYCHESS_CLASSES}\Applications\${MYCHESS_EXE}" "FriendlyAppName" "MyChess"
  WriteRegStr HKCU "${MYCHESS_CLASSES}\Applications\${MYCHESS_EXE}\shell\open\command" "" '"$INSTDIR\${MYCHESS_EXE}" "%1"'
  WriteRegStr HKCU "${MYCHESS_CAPS}" "ApplicationName" "MyChess"
  WriteRegStr HKCU "${MYCHESS_CAPS}" "ApplicationDescription" "MyChess chess database"
  WriteRegStr HKCU "Software\RegisteredApplications" "MyChess" "${MYCHESS_CAPS}"
!macroend

; MyChess_Associate EXT DESCRIPTION  (EXT without the dot; uses $0)
!macro MyChess_Associate EXT DESCRIPTION
  !insertmacro MyChess_RegisterApplication
  WriteRegStr HKCU "${MYCHESS_CLASSES}\MyChess.${EXT}" "" "${DESCRIPTION}"
  WriteRegStr HKCU "${MYCHESS_CLASSES}\MyChess.${EXT}" "FriendlyTypeName" "${DESCRIPTION}"
  WriteRegStr HKCU "${MYCHESS_CLASSES}\MyChess.${EXT}\DefaultIcon" "" '"$INSTDIR\${MYCHESS_ICO}"'
  WriteRegStr HKCU "${MYCHESS_CLASSES}\MyChess.${EXT}\shell\open\command" "" '"$INSTDIR\${MYCHESS_EXE}" "%1"'
  WriteRegStr HKCU "${MYCHESS_CLASSES}\.${EXT}\OpenWithProgids" "MyChess.${EXT}" ""
  WriteRegStr HKCU "${MYCHESS_CLASSES}\Applications\${MYCHESS_EXE}\SupportedTypes" ".${EXT}" ""
  WriteRegStr HKCU "${MYCHESS_CAPS}\FileAssociations" ".${EXT}" "MyChess.${EXT}"
  ReadRegStr $0 HKCU "${MYCHESS_CLASSES}\.${EXT}" ""
  StrCmp $0 "" 0 +2
    WriteRegStr HKCU "${MYCHESS_CLASSES}\.${EXT}" "" "MyChess.${EXT}"
  !insertmacro MyChess_NotifyShell
!macroend

; MyChess_Disassociate EXT  (removes only what MyChess_Associate wrote; uses $0)
!macro MyChess_Disassociate EXT
  DeleteRegValue HKCU "${MYCHESS_CLASSES}\.${EXT}\OpenWithProgids" "MyChess.${EXT}"
  DeleteRegKey /ifempty HKCU "${MYCHESS_CLASSES}\.${EXT}\OpenWithProgids"
  ReadRegStr $0 HKCU "${MYCHESS_CLASSES}\.${EXT}" ""
  StrCmp $0 "MyChess.${EXT}" 0 +2
    DeleteRegValue HKCU "${MYCHESS_CLASSES}\.${EXT}" ""
  DeleteRegKey /ifempty HKCU "${MYCHESS_CLASSES}\.${EXT}"
  DeleteRegKey HKCU "${MYCHESS_CLASSES}\MyChess.${EXT}"
  DeleteRegValue HKCU "${MYCHESS_CLASSES}\Applications\${MYCHESS_EXE}\SupportedTypes" ".${EXT}"
  DeleteRegValue HKCU "${MYCHESS_CAPS}\FileAssociations" ".${EXT}"
!macroend

; The three optional sections of the components page.
Section /o "$(MYCHESS_SEC_PGN)" SecAssocPgn
  !insertmacro MyChess_Associate "pgn" "$(MYCHESS_DESC_PGN)"
SectionEnd
Section "$(MYCHESS_SEC_SI4)" SecAssocSi4
  !insertmacro MyChess_Associate "si4" "$(MYCHESS_DESC_SI4)"
SectionEnd
Section "$(MYCHESS_SEC_EPD)" SecAssocEpd
  !insertmacro MyChess_Associate "epd" "$(MYCHESS_DESC_EPD)"
SectionEnd

; Call this from the uninstaller. Removes every key above, selected or not.
Function un.MyChess_RemoveAssociations
  !insertmacro MyChess_Disassociate "si4"
  !insertmacro MyChess_Disassociate "pgn"
  !insertmacro MyChess_Disassociate "epd"
  DeleteRegKey HKCU "${MYCHESS_CLASSES}\Applications\${MYCHESS_EXE}"
  DeleteRegKey HKCU "${MYCHESS_CAPS}"
  DeleteRegKey /ifempty HKCU "Software\MyChess"
  DeleteRegValue HKCU "Software\RegisteredApplications" "MyChess"
  !insertmacro MyChess_NotifyShell
FunctionEnd
