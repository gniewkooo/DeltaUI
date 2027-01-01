Target x86-unicode

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"
!include "x64.nsh"
!addplugindir "..\bin"

!ifndef APP_EXE
  !define APP_EXE "..\bin\DeltaUI_Redesign.exe"
!endif

!ifndef APP_VERSION
  !define APP_VERSION "1.1.0"
!endif

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DeltaUI_Redesign"

Name "DeltaUI Redesign"
OutFile "..\bin\DeltaUI_Redesign-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\DeltaUI_Redesign"
RequestExecutionLevel user

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey /LANG=1045 "ProductName" "DeltaUI Redesign"
VIAddVersionKey /LANG=1045 "FileDescription" "Instalator DeltaUI"
VIAddVersionKey /LANG=1045 "FileVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1045 "LegalCopyright" "Copyright (c) 2026 Gniewomir Makowski"

Var Installed
Var Action
Var RepairRadio
Var RemoveRadio
Var ReinstallRadio
Var KeepProfiles
Var KeepCheckbox

!define MUI_ABORTWARNING
!define MUI_ICON "..\bin\DeltaUI.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_LANGDLL_WINDOWTITLE "Język instalatora / Installer language"
!define MUI_LANGDLL_INFO "Wybierz język. / Select a language."

!define MUI_PAGE_CUSTOMFUNCTION_PRE FreshInstallOnly
!insertmacro MUI_PAGE_WELCOME
Page custom MaintenancePage MaintenanceLeave
!define MUI_PAGE_CUSTOMFUNCTION_PRE FinishInstallOnly
!define MUI_PAGE_CUSTOMFUNCTION_SHOW WatchLicense
!define MUI_LICENSEPAGE_TEXT_TOP "$(ScrollLicense)"
!define MUI_LICENSEPAGE_TEXT_BOTTOM "$(LicenseAcceptExplanation)"
!insertmacro MUI_PAGE_LICENSE "$(InstallerLicense)"
Page custom ProfilesPage ProfilesLeave
!insertmacro MUI_PAGE_INSTFILES
!define MUI_PAGE_CUSTOMFUNCTION_PRE FinishInstallOnly
!define MUI_FINISHPAGE_NOAUTOCLOSE
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "$(DesktopOption)"
!define MUI_FINISHPAGE_RUN_FUNCTION CreateDesktopShortcut
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(ReadmeOption)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION OpenReadme
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH

UninstPage custom un.ProfilesPage un.ProfilesLeave
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_RESERVEFILE_LANGDLL

LicenseLangString InstallerLicense ${LANG_POLISH} "licenses\LICENSE.pl.txt"
LicenseLangString InstallerLicense ${LANG_ENGLISH} "licenses\LicensePage.en.txt"
LicenseLangString InstallerLicense ${LANG_GERMAN} "licenses\LICENSE.de.txt"
LicenseLangString InstallerLicense ${LANG_FRENCH} "licenses\LICENSE.fr.txt"
LicenseLangString InstallerLicense ${LANG_RUSSIAN} "licenses\LICENSE.ru.txt"
LicenseLangString InstallerLicense ${LANG_SPANISH} "licenses\LICENSE.es.txt"

LangString Requires64BitWindows ${LANG_POLISH} "DeltaUI wymaga 64-bitowego systemu Windows."
LangString Requires64BitWindows ${LANG_ENGLISH} "DeltaUI requires 64-bit Windows."
LangString Requires64BitWindows ${LANG_GERMAN} "DeltaUI erfordert ein 64-Bit-Windows."
LangString Requires64BitWindows ${LANG_FRENCH} "DeltaUI nécessite Windows 64 bits."
LangString Requires64BitWindows ${LANG_RUSSIAN} "Для DeltaUI требуется 64-разрядная Windows."
LangString Requires64BitWindows ${LANG_SPANISH} "DeltaUI requiere Windows de 64 bits."

LangString DesktopOption ${LANG_POLISH} "Utwórz skrót na pulpicie"
LangString DesktopOption ${LANG_ENGLISH} "Create a desktop shortcut"
LangString DesktopOption ${LANG_GERMAN} "Desktopverknüpfung erstellen"
LangString DesktopOption ${LANG_FRENCH} "Créer un raccourci sur le bureau"
LangString DesktopOption ${LANG_RUSSIAN} "Создать ярлык на рабочем столе"
LangString DesktopOption ${LANG_SPANISH} "Crear un acceso directo en el escritorio"
LangString ReadmeOption ${LANG_POLISH} "Otwórz README.md"
LangString ReadmeOption ${LANG_ENGLISH} "Open README.md"
LangString ReadmeOption ${LANG_GERMAN} "README.md öffnen"
LangString ReadmeOption ${LANG_FRENCH} "Ouvrir README.md"
LangString ReadmeOption ${LANG_RUSSIAN} "Открыть README.md"
LangString ReadmeOption ${LANG_SPANISH} "Abrir README.md"
LangString ScrollLicense ${LANG_POLISH} "Przewiń licencję do końca, aby móc ją zaakceptować."
LangString ScrollLicense ${LANG_ENGLISH} "Scroll to the end of the license to accept it."
LangString ScrollLicense ${LANG_GERMAN} "Scrollen Sie zum Ende der Lizenz, um sie anzunehmen."
LangString ScrollLicense ${LANG_FRENCH} "Faites défiler la licence jusqu’à la fin pour l’accepter."
LangString ScrollLicense ${LANG_RUSSIAN} "Прокрутите лицензию до конца, чтобы принять её."
LangString ScrollLicense ${LANG_SPANISH} "Desplázate hasta el final de la licencia para aceptarla."

LangString LicenseAcceptExplanation ${LANG_POLISH} "Klikając „Zgadzam się”, potwierdzasz, że zapoznałeś się z warunkami umowy. Ich nieprzeczytanie nie zwalnia z obowiązku przestrzegania warunków użytkowania."
LangString LicenseAcceptExplanation ${LANG_ENGLISH} "By clicking “I Agree”, you confirm that you have read the terms of this agreement. Failure to read them does not exempt you from complying with the terms of use."
LangString LicenseAcceptExplanation ${LANG_GERMAN} "Mit „Annehmen“ bestätigst du, dass du die Bedingungen gelesen hast. Auch ungelesene Nutzungsbedingungen sind einzuhalten."
LangString LicenseAcceptExplanation ${LANG_FRENCH} "En cliquant sur « J’accepte », vous confirmez avoir lu les conditions. Leur non-lecture ne vous dispense pas de les respecter."
LangString LicenseAcceptExplanation ${LANG_RUSSIAN} "Нажимая «Принимаю», вы подтверждаете, что прочитали условия. Если вы их не прочитали, это не освобождает вас от их соблюдения."
LangString LicenseAcceptExplanation ${LANG_SPANISH} "Al hacer clic en «Acepto», confirmas que has leído las condiciones. No leerlas no te exime de cumplir las condiciones de uso."

LangString MaintenanceTitle ${LANG_POLISH} "Konserwacja DeltaUI"
LangString MaintenanceTitle ${LANG_ENGLISH} "DeltaUI maintenance"
LangString MaintenanceTitle ${LANG_GERMAN} "DeltaUI-Wartung"
LangString MaintenanceTitle ${LANG_FRENCH} "Maintenance de DeltaUI"
LangString MaintenanceTitle ${LANG_RUSSIAN} "Обслуживание DeltaUI"
LangString MaintenanceTitle ${LANG_SPANISH} "Mantenimiento de DeltaUI"

LangString MaintenanceDescription ${LANG_POLISH} "Wybierz, co chcesz zrobić z istniejącą instalacją."
LangString MaintenanceDescription ${LANG_ENGLISH} "Choose what to do with the existing installation."
LangString MaintenanceDescription ${LANG_GERMAN} "Wählen Sie eine Aktion für die bestehende Installation."
LangString MaintenanceDescription ${LANG_FRENCH} "Choisissez une action pour l’installation existante."
LangString MaintenanceDescription ${LANG_RUSSIAN} "Выберите действие для текущей установки."
LangString MaintenanceDescription ${LANG_SPANISH} "Elige qué hacer con la instalación existente."

LangString RepairAction ${LANG_POLISH} "Napraw"
LangString RepairAction ${LANG_ENGLISH} "Repair"
LangString RepairAction ${LANG_GERMAN} "Reparieren"
LangString RepairAction ${LANG_FRENCH} "Réparer"
LangString RepairAction ${LANG_RUSSIAN} "Восстановить"
LangString RepairAction ${LANG_SPANISH} "Reparar"

LangString RepairDescription ${LANG_POLISH} "Przywróć pliki programu, skrót i wpis na liście aplikacji."
LangString RepairDescription ${LANG_ENGLISH} "Restore the program files, shortcut, and installed apps entry."
LangString RepairDescription ${LANG_GERMAN} "Stellen Sie Programmdateien, Verknüpfung und App-Eintrag wieder her."
LangString RepairDescription ${LANG_FRENCH} "Restaurez les fichiers du programme, le raccourci et l’entrée dans la liste des applications."
LangString RepairDescription ${LANG_RUSSIAN} "Восстановите файлы программы, ярлык и запись в списке приложений."
LangString RepairDescription ${LANG_SPANISH} "Restaura los archivos del programa, el acceso directo y la entrada en la lista de aplicaciones."

LangString RemoveAction ${LANG_POLISH} "Odinstaluj"
LangString RemoveAction ${LANG_ENGLISH} "Uninstall"
LangString RemoveAction ${LANG_GERMAN} "Deinstallieren"
LangString RemoveAction ${LANG_FRENCH} "Désinstaller"
LangString RemoveAction ${LANG_RUSSIAN} "Удалить"
LangString RemoveAction ${LANG_SPANISH} "Desinstalar"

LangString RemoveDescription ${LANG_POLISH} "Usuń DeltaUI z komputera."
LangString RemoveDescription ${LANG_ENGLISH} "Remove DeltaUI from this computer."
LangString RemoveDescription ${LANG_GERMAN} "Entfernen Sie DeltaUI von diesem Computer."
LangString RemoveDescription ${LANG_FRENCH} "Supprimez DeltaUI de cet ordinateur."
LangString RemoveDescription ${LANG_RUSSIAN} "Удалите DeltaUI с этого компьютера."
LangString RemoveDescription ${LANG_SPANISH} "Elimina DeltaUI de este equipo."

LangString ReinstallAction ${LANG_POLISH} "Reinstaluj"
LangString ReinstallAction ${LANG_ENGLISH} "Reinstall"
LangString ReinstallAction ${LANG_GERMAN} "Neu installieren"
LangString ReinstallAction ${LANG_FRENCH} "Réinstaller"
LangString ReinstallAction ${LANG_RUSSIAN} "Переустановить"
LangString ReinstallAction ${LANG_SPANISH} "Reinstalar"

LangString ReinstallDescription ${LANG_POLISH} "Usuń plik programu i zainstaluj go ponownie."
LangString ReinstallDescription ${LANG_ENGLISH} "Remove the program file and install it again."
LangString ReinstallDescription ${LANG_GERMAN} "Löschen Sie die Programmdatei und installieren Sie sie erneut."
LangString ReinstallDescription ${LANG_FRENCH} "Supprimez le fichier du programme et réinstallez-le."
LangString ReinstallDescription ${LANG_RUSSIAN} "Удалите файл программы и установите его заново."
LangString ReinstallDescription ${LANG_SPANISH} "Elimina el archivo del programa y vuelve a instalarlo."

LangString RemoveTitle ${LANG_POLISH} "Odinstaluj DeltaUI"
LangString RemoveTitle ${LANG_ENGLISH} "Uninstall DeltaUI"
LangString RemoveTitle ${LANG_GERMAN} "DeltaUI deinstallieren"
LangString RemoveTitle ${LANG_FRENCH} "Désinstaller DeltaUI"
LangString RemoveTitle ${LANG_RUSSIAN} "Удаление DeltaUI"
LangString RemoveTitle ${LANG_SPANISH} "Desinstalar DeltaUI"

LangString ReinstallTitle ${LANG_POLISH} "Reinstaluj DeltaUI"
LangString ReinstallTitle ${LANG_ENGLISH} "Reinstall DeltaUI"
LangString ReinstallTitle ${LANG_GERMAN} "DeltaUI neu installieren"
LangString ReinstallTitle ${LANG_FRENCH} "Réinstaller DeltaUI"
LangString ReinstallTitle ${LANG_RUSSIAN} "Переустановка DeltaUI"
LangString ReinstallTitle ${LANG_SPANISH} "Reinstalar DeltaUI"

LangString ProfilesDescription ${LANG_POLISH} "Zdecyduj, czy zachować eksporty w folderze programu."
LangString ProfilesDescription ${LANG_ENGLISH} "Choose whether to keep exports in the program folder."
LangString ProfilesDescription ${LANG_GERMAN} "Legen Sie fest, ob Exporte im Programmordner erhalten bleiben."
LangString ProfilesDescription ${LANG_FRENCH} "Choisissez si vous souhaitez conserver les exports dans le dossier du programme."
LangString ProfilesDescription ${LANG_RUSSIAN} "Укажите, нужно ли сохранить экспортированные профили в папке программы."
LangString ProfilesDescription ${LANG_SPANISH} "Elige si quieres conservar las exportaciones en la carpeta del programa."

LangString KeepProfilesOption ${LANG_POLISH} "Zachowaj eksportowane profile (.delta)"
LangString KeepProfilesOption ${LANG_ENGLISH} "Keep exported profiles (.delta)"
LangString KeepProfilesOption ${LANG_GERMAN} "Exportierte Profile behalten (.delta)"
LangString KeepProfilesOption ${LANG_FRENCH} "Conserver les profils exportés (.delta)"
LangString KeepProfilesOption ${LANG_RUSSIAN} "Сохранить экспортированные профили (.delta)"
LangString KeepProfilesOption ${LANG_SPANISH} "Conservar los perfiles exportados (.delta)"

LangString RemoveProfilesDescription ${LANG_POLISH} "Odznaczenie usunie pliki .delta zapisane bezpośrednio w folderze:$\r$\n$INSTDIR"
LangString RemoveProfilesDescription ${LANG_ENGLISH} "Clearing this checkbox deletes .delta files saved directly in:$\r$\n$INSTDIR"
LangString RemoveProfilesDescription ${LANG_GERMAN} "Wenn Sie das Häkchen entfernen, werden .delta-Dateien direkt in diesem Ordner gelöscht:$\r$\n$INSTDIR"
LangString RemoveProfilesDescription ${LANG_FRENCH} "Décochez cette case pour supprimer les fichiers .delta enregistrés directement dans :$\r$\n$INSTDIR"
LangString RemoveProfilesDescription ${LANG_RUSSIAN} "Если снять флажок, файлы .delta в этой папке будут удалены:$\r$\n$INSTDIR"
LangString RemoveProfilesDescription ${LANG_SPANISH} "Al desmarcar la casilla se eliminan los archivos .delta guardados directamente en:$\r$\n$INSTDIR"

LangString OtherExportsDescription ${LANG_POLISH} "Eksporty w podfolderach i innych lokalizacjach pozostaną na miejscu."
LangString OtherExportsDescription ${LANG_ENGLISH} "Exports in subfolders and other locations will be kept."
LangString OtherExportsDescription ${LANG_GERMAN} "Exporte in Unterordnern und an anderen Speicherorten bleiben erhalten."
LangString OtherExportsDescription ${LANG_FRENCH} "Les exports des sous-dossiers et des autres emplacements sont conservés."
LangString OtherExportsDescription ${LANG_RUSSIAN} "Экспортированные профили во вложенных папках и других местах сохранятся."
LangString OtherExportsDescription ${LANG_SPANISH} "Se conservarán las exportaciones de las subcarpetas y otras ubicaciones."

LangString RemoveProfilesError ${LANG_POLISH} "Nie można usunąć wszystkich eksportowanych profili z folderu programu."
LangString RemoveProfilesError ${LANG_ENGLISH} "Some exported profiles could not be deleted from the program folder."
LangString RemoveProfilesError ${LANG_GERMAN} "Einige exportierte Profile konnten nicht aus dem Programmordner gelöscht werden."
LangString RemoveProfilesError ${LANG_FRENCH} "Certains profils exportés n’ont pas pu être supprimés du dossier du programme."
LangString RemoveProfilesError ${LANG_RUSSIAN} "Не удалось удалить некоторые экспортированные профили из папки программы."
LangString RemoveProfilesError ${LANG_SPANISH} "No se pudieron eliminar todos los perfiles exportados de la carpeta del programa."

LangString RemoveProgramError ${LANG_POLISH} "Nie można usunąć DeltaUI_Redesign.exe. Zamknij DeltaUI i spróbuj ponownie."
LangString RemoveProgramError ${LANG_ENGLISH} "DeltaUI_Redesign.exe could not be deleted. Close DeltaUI and try again."
LangString RemoveProgramError ${LANG_GERMAN} "DeltaUI_Redesign.exe konnte nicht gelöscht werden. Schließen Sie DeltaUI und versuchen Sie es erneut."
LangString RemoveProgramError ${LANG_FRENCH} "Impossible de supprimer DeltaUI_Redesign.exe. Fermez DeltaUI et réessayez."
LangString RemoveProgramError ${LANG_RUSSIAN} "Не удалось удалить DeltaUI_Redesign.exe. Закройте DeltaUI и повторите попытку."
LangString RemoveProgramError ${LANG_SPANISH} "No se pudo eliminar DeltaUI_Redesign.exe. Cierra DeltaUI y vuelve a intentarlo."

LangString RemoveLicenseError ${LANG_POLISH} "Nie można usunąć pliku licencji DeltaUI."
LangString RemoveLicenseError ${LANG_ENGLISH} "The DeltaUI license file could not be deleted."
LangString RemoveLicenseError ${LANG_GERMAN} "Die DeltaUI-Lizenzdatei konnte nicht gelöscht werden."
LangString RemoveLicenseError ${LANG_FRENCH} "Impossible de supprimer le fichier de licence de DeltaUI."
LangString RemoveLicenseError ${LANG_RUSSIAN} "Не удалось удалить файл лицензии DeltaUI."
LangString RemoveLicenseError ${LANG_SPANISH} "No se pudo eliminar el archivo de licencia de DeltaUI."

LangString RemoveShortcutError ${LANG_POLISH} "Nie można usunąć skrótu DeltaUI z menu Start."
LangString RemoveShortcutError ${LANG_ENGLISH} "The DeltaUI Start menu shortcut could not be removed."
LangString RemoveShortcutError ${LANG_GERMAN} "Die DeltaUI-Verknüpfung im Startmenü konnte nicht entfernt werden."
LangString RemoveShortcutError ${LANG_FRENCH} "Impossible de supprimer le raccourci DeltaUI du menu Démarrer."
LangString RemoveShortcutError ${LANG_RUSSIAN} "Не удалось удалить ярлык DeltaUI из меню «Пуск»."
LangString RemoveShortcutError ${LANG_SPANISH} "No se pudo eliminar el acceso directo de DeltaUI del menú Inicio."

LangString RemoveUninstallerError ${LANG_POLISH} "Nie można usunąć deinstalatora DeltaUI."
LangString RemoveUninstallerError ${LANG_ENGLISH} "The DeltaUI uninstaller could not be deleted."
LangString RemoveUninstallerError ${LANG_GERMAN} "Das Deinstallationsprogramm von DeltaUI konnte nicht gelöscht werden."
LangString RemoveUninstallerError ${LANG_FRENCH} "Impossible de supprimer le programme de désinstallation de DeltaUI."
LangString RemoveUninstallerError ${LANG_RUSSIAN} "Не удалось удалить программу удаления DeltaUI."
LangString RemoveUninstallerError ${LANG_SPANISH} "No se pudo eliminar el desinstalador de DeltaUI."

LangString RemoveRegistrationError ${LANG_POLISH} "Nie można usunąć wpisu DeltaUI z listy aplikacji."
LangString RemoveRegistrationError ${LANG_ENGLISH} "The DeltaUI entry could not be removed from the installed apps list."
LangString RemoveRegistrationError ${LANG_GERMAN} "DeltaUI konnte nicht aus der Liste der installierten Apps entfernt werden."
LangString RemoveRegistrationError ${LANG_FRENCH} "Impossible de retirer DeltaUI de la liste des applications installées."
LangString RemoveRegistrationError ${LANG_RUSSIAN} "Не удалось удалить DeltaUI из списка установленных приложений."
LangString RemoveRegistrationError ${LANG_SPANISH} "No se pudo quitar DeltaUI de la lista de aplicaciones instaladas."

LangString WriteProgramError ${LANG_POLISH} "Nie można zapisać DeltaUI_Redesign.exe. Zamknij DeltaUI i spróbuj ponownie."
LangString WriteProgramError ${LANG_ENGLISH} "DeltaUI_Redesign.exe could not be saved. Close DeltaUI and try again."
LangString WriteProgramError ${LANG_GERMAN} "DeltaUI_Redesign.exe konnte nicht gespeichert werden. Schließen Sie DeltaUI und versuchen Sie es erneut."
LangString WriteProgramError ${LANG_FRENCH} "Impossible d’enregistrer DeltaUI_Redesign.exe. Fermez DeltaUI et réessayez."
LangString WriteProgramError ${LANG_RUSSIAN} "Не удалось сохранить DeltaUI_Redesign.exe. Закройте DeltaUI и повторите попытку."
LangString WriteProgramError ${LANG_SPANISH} "No se pudo guardar DeltaUI_Redesign.exe. Cierra DeltaUI y vuelve a intentarlo."

LangString WriteRegistrationError ${LANG_POLISH} "Nie można ukończyć rejestracji DeltaUI. Uruchom instalator i wybierz Napraw."
LangString WriteRegistrationError ${LANG_ENGLISH} "DeltaUI registration could not be completed. Run Setup and choose Repair."
LangString WriteRegistrationError ${LANG_GERMAN} "Die Registrierung von DeltaUI konnte nicht abgeschlossen werden. Starten Sie das Setup und wählen Sie „Reparieren“."
LangString WriteRegistrationError ${LANG_FRENCH} "L’enregistrement de DeltaUI a échoué. Lancez l’installateur et choisissez Réparer."
LangString WriteRegistrationError ${LANG_RUSSIAN} "Не удалось зарегистрировать DeltaUI. Запустите установщик и выберите «Восстановить»."
LangString WriteRegistrationError ${LANG_SPANISH} "No se pudo completar el registro de DeltaUI. Ejecuta el instalador y elige Reparar."


Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(Requires64BitWindows)" /SD IDOK
    SetErrorLevel 1
    Quit
  ${EndIf}
  SetRegView 64
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\DeltaUI_Redesign"
  StrCpy $KeepProfiles ${BST_CHECKED}
  StrCpy $Action "install"
  StrCpy $Installed 0
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ${If} $0 == $INSTDIR
  ${OrIf} ${FileExists} "$INSTDIR\Uninstall.exe"
  ${OrIf} ${FileExists} "$INSTDIR\DeltaUI_Redesign.exe"
    StrCpy $Installed 1
    StrCpy $Action "repair"
  ${EndIf}
FunctionEnd

Function WatchLicense
  LicenseScroll::Watch /NOUNLOAD
FunctionEnd

Function FinishInstallOnly
  ${If} $Action == "remove"
    Abort
  ${EndIf}
FunctionEnd

Function CreateDesktopShortcut
  ${IfNot} ${FileExists} "$DESKTOP\DeltaUI Redesign.lnk"
    ClearErrors
    SetOutPath "$INSTDIR"
    CreateShortCut "$DESKTOP\DeltaUI Redesign.lnk" "$INSTDIR\DeltaUI_Redesign.exe"
    ${IfNot} ${Errors}
      WriteRegDWORD HKCU "${UNINSTALL_KEY}" "DesktopShortcut" 1
    ${EndIf}
  ${EndIf}
FunctionEnd

Function OpenReadme
  ClearErrors
  ExecShell "open" "$INSTDIR\README.md"
  ${If} ${Errors}
    Exec '"$SYSDIR\notepad.exe" "$INSTDIR\README.md"'
  ${EndIf}
FunctionEnd

Function FreshInstallOnly
  ${If} $Installed == 1
    Abort
  ${EndIf}
FunctionEnd

Function un.onInit
  SetRegView 64
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallerLanguage"
  ${If} $0 == ${LANG_POLISH}
  ${OrIf} $0 == ${LANG_ENGLISH}
  ${OrIf} $0 == ${LANG_GERMAN}
  ${OrIf} $0 == ${LANG_FRENCH}
  ${OrIf} $0 == ${LANG_RUSSIAN}
  ${OrIf} $0 == ${LANG_SPANISH}
    StrCpy $LANGUAGE $0
  ${EndIf}
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\DeltaUI_Redesign"
  StrCpy $KeepProfiles ${BST_CHECKED}
  StrCpy $Action "remove"
FunctionEnd

Function MaintenancePage
  ${If} $Installed == 0
    Abort
  ${EndIf}

  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(MaintenanceTitle)" "$(MaintenanceDescription)"

  ${NSD_CreateRadioButton} 0 0 100% 14u "$(RepairAction)"
  Pop $RepairRadio
  ${NSD_CreateLabel} 12u 17u 90% 16u "$(RepairDescription)"
  Pop $0

  ${NSD_CreateRadioButton} 0 39u 100% 14u "$(RemoveAction)"
  Pop $RemoveRadio
  ${NSD_CreateLabel} 12u 56u 90% 16u "$(RemoveDescription)"
  Pop $0

  ${NSD_CreateRadioButton} 0 78u 100% 14u "$(ReinstallAction)"
  Pop $ReinstallRadio
  ${NSD_CreateLabel} 12u 95u 90% 16u "$(ReinstallDescription)"
  Pop $0

  ${Select} $Action
    ${Case} "remove"
      ${NSD_Check} $RemoveRadio
    ${Case} "reinstall"
      ${NSD_Check} $ReinstallRadio
    ${CaseElse}
      ${NSD_Check} $RepairRadio
  ${EndSelect}

  nsDialogs::Show
FunctionEnd

Function MaintenanceLeave
  StrCpy $1 $Action
  ${NSD_GetState} $RemoveRadio $0
  ${If} $0 == ${BST_CHECKED}
    StrCpy $Action "remove"
  ${Else}
    ${NSD_GetState} $ReinstallRadio $0
    ${If} $0 == ${BST_CHECKED}
      StrCpy $Action "reinstall"
    ${Else}
      StrCpy $Action "repair"
    ${EndIf}
  ${EndIf}
  ${If} $Action != $1
    StrCpy $KeepProfiles ${BST_CHECKED}
  ${EndIf}
FunctionEnd

!macro ProfilesFunctions PREFIX
Function ${PREFIX}ProfilesPage
  ${If} $Action != "remove"
  ${AndIf} $Action != "reinstall"
    Abort
  ${EndIf}

  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}

  ${If} $Action == "remove"
    !insertmacro MUI_HEADER_TEXT "$(RemoveTitle)" "$(ProfilesDescription)"
    StrCpy $1 "$(RemoveAction)"
  ${Else}
    !insertmacro MUI_HEADER_TEXT "$(ReinstallTitle)" "$(ProfilesDescription)"
    StrCpy $1 "$(ReinstallAction)"
  ${EndIf}
  GetDlgItem $0 $HWNDPARENT 1
  ${NSD_SetText} $0 "$1"

  ${NSD_CreateCheckbox} 0 0 100% 14u "$(KeepProfilesOption)"
  Pop $KeepCheckbox
  ${NSD_SetState} $KeepCheckbox $KeepProfiles
  ${NSD_CreateLabel} 0 24u 100% 52u "$(RemoveProfilesDescription)"
  Pop $0
  ${NSD_CreateLabel} 0 82u 100% 32u "$(OtherExportsDescription)"
  Pop $0
  nsDialogs::Show
FunctionEnd

Function ${PREFIX}ProfilesLeave
  ${NSD_GetState} $KeepCheckbox $KeepProfiles
FunctionEnd
!macroend

!insertmacro ProfilesFunctions ""
!insertmacro ProfilesFunctions "un."

!macro CheckError MESSAGE
  ${If} ${Errors}
    SetErrorLevel 1
    MessageBox MB_OK|MB_ICONSTOP "${MESSAGE}" /SD IDOK
    Abort
  ${EndIf}
!macroend

!macro DeleteFile FILE MESSAGE
  ${If} ${FileExists} "${FILE}"
    ClearErrors
    Delete "${FILE}"
    !insertmacro CheckError "${MESSAGE}"
  ${EndIf}
!macroend

!macro RemoveExports
  ${If} $KeepProfiles == ${BST_UNCHECKED}
    !insertmacro DeleteFile "$INSTDIR\*.delta" "$(RemoveProfilesError)"
  ${EndIf}
!macroend

!macro WaitForProgramFile
  ${While} ${FileExists} "$INSTDIR\DeltaUI_Redesign.exe"
    System::Call 'kernel32::CreateFileW(w "$INSTDIR\DeltaUI_Redesign.exe", i 0x40000000, i 0, p 0, i 3, i 0x80, p 0) p.r0'
    ${If} $0 != -1
      System::Call 'kernel32::CloseHandle(p r0)'
      ${ExitWhile}
    ${EndIf}

    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(WriteProgramError)" /SD IDCANCEL IDRETRY +3
    SetErrorLevel 1
    Abort
  ${EndWhile}
!macroend

!macro RemoveProgram
  !insertmacro DeleteFile "$INSTDIR\DeltaUI_Redesign.exe" "$(RemoveProgramError)"
  !insertmacro RemoveExports
  !insertmacro DeleteFile "$INSTDIR\LICENSE" "$(RemoveLicenseError)"
  !insertmacro DeleteFile "$INSTDIR\README.md" "$(RemoveLicenseError)"
  !insertmacro DeleteFile "$INSTDIR\licenses\Community.md" "$(RemoveLicenseError)"
  !insertmacro DeleteFile "$INSTDIR\licenses\Developers.md" "$(RemoveLicenseError)"
  !insertmacro DeleteFile "$INSTDIR\licenses\CLA.md" "$(RemoveLicenseError)"
  !insertmacro DeleteFile "$INSTDIR\licenses\OEM.md" "$(RemoveLicenseError)"
  RMDir "$INSTDIR\licenses"
  ClearErrors
  ReadRegDWORD $0 HKCU "${UNINSTALL_KEY}" "DesktopShortcut"
  ${If} $0 == 1
    !insertmacro DeleteFile "$DESKTOP\DeltaUI Redesign.lnk" "$(RemoveShortcutError)"
  ${EndIf}
  !insertmacro DeleteFile "$SMPROGRAMS\DeltaUI Redesign.lnk" "$(RemoveShortcutError)"
  !insertmacro DeleteFile "$INSTDIR\Uninstall.exe" "$(RemoveUninstallerError)"
  EnumRegValue $0 HKCU "${UNINSTALL_KEY}" 0
  ${If} $0 != ""
    ClearErrors
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    !insertmacro CheckError "$(RemoveRegistrationError)"
  ${EndIf}
  SetOutPath "$TEMP"
  RMDir "$INSTDIR"
  ClearErrors
!macroend

Section
  !insertmacro WaitForProgramFile
  ${If} $Action == "remove"
    !insertmacro RemoveProgram
  ${Else}
    SetOutPath "$INSTDIR"
    ${If} $Action == "reinstall"
      !insertmacro DeleteFile "$INSTDIR\DeltaUI_Redesign.exe" "$(RemoveProgramError)"
    ${EndIf}

    AllowSkipFiles off
    SetOverwrite on
    ClearErrors
    File /oname=DeltaUI_Redesign.exe "${APP_EXE}"
    !insertmacro CheckError "$(WriteProgramError)"

    ClearErrors
    File /oname=LICENSE "..\LICENSE"
    File /oname=README.md "..\README.md"
    !insertmacro CheckError "$(WriteRegistrationError)"
    SetOutPath "$INSTDIR\licenses"
    ClearErrors
    File /oname=Community.md "..\licenses\Community.md"
    File /oname=Developers.md "..\licenses\Developers.md"
    File /oname=CLA.md "..\licenses\CLA.md"
    File /oname=OEM.md "..\licenses\OEM.md"
    !insertmacro CheckError "$(WriteRegistrationError)"
    SetOutPath "$INSTDIR"
    ClearErrors
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortCut "$SMPROGRAMS\DeltaUI Redesign.lnk" "$INSTDIR\DeltaUI_Redesign.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "DeltaUI Redesign"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\DeltaUI_Redesign.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallerLanguage" $LANGUAGE
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
    !insertmacro CheckError "$(WriteRegistrationError)"

    ${If} $Action == "reinstall"
      !insertmacro RemoveExports
    ${EndIf}
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro WaitForProgramFile
  !insertmacro RemoveProgram
SectionEnd
