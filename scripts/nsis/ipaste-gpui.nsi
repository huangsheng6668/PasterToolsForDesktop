; PasterToolsForDesktop Native GPUI Windows NSIS Installer
; 安装、升级和卸载只管理本产品的文件、快捷方式及注册表项。

Unicode True
RequestExecutionLevel user

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

!ifndef VERSION
  !define VERSION "1.0.1"
!endif
!ifndef GPUI_EXE
  !define GPUI_EXE "target\x86_64-pc-windows-msvc\release\PasterToolsForDesktop.exe"
!endif
!ifndef ICON_ICO
  !define ICON_ICO "assets\icons\icon.ico"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "dist\release\PasterToolsForDesktop_${VERSION}_x64-setup.exe"
!endif

Name "PasterToolsForDesktop ${VERSION}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\PasterToolsForDesktop"
InstallDirRegKey HKCU "Software\PasterToolsForDesktop" "InstallDir"
BrandingText "PasterToolsForDesktop ${VERSION}"

!define MUI_ICON "${ICON_ICO}"
!define MUI_UNICON "${ICON_ICO}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\PasterToolsForDesktop.exe"

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Var IsUpdateMode

Function .onInit
  StrCpy $IsUpdateMode "0"
  ${GetParameters} $R0
  ${GetOptions} $R0 "/P" $R1
  ${IfNot} ${Errors}
    StrCpy $IsUpdateMode "1"
    SetSilent silent
  ${EndIf}
  ${GetOptions} $R0 "/UPDATE" $R1
  ${IfNot} ${Errors}
    StrCpy $IsUpdateMode "1"
    SetSilent silent
  ${EndIf}
  ${If} ${Silent}
    StrCpy $IsUpdateMode "1"
  ${EndIf}
FunctionEnd

Section "Install"
  nsExec::ExecToStack 'taskkill /IM PasterToolsForDesktop.exe /F'
  Pop $0
  Pop $1
  Sleep 700

  SetOutPath "$INSTDIR"

  ; 旧进程可能还没完全退出（杀毒软件扫描、关闭较慢）。静默模式下 File 遇到被占用的
  ; 目标会直接跳过且不报错，随后启动的还是旧版本——表现为「更新后又提示更新」。
  ; 所以先把程序解压到临时名，确认旧文件可替换后再改名到位；替换不了就中止，
  ; 不去启动旧版本。
  File "/oname=PasterToolsForDesktop.exe.new" "${GPUI_EXE}"
  StrCpy $R2 "0"
  replace_loop:
    ClearErrors
    Delete "$INSTDIR\PasterToolsForDesktop.exe"
    Rename "$INSTDIR\PasterToolsForDesktop.exe.new" "$INSTDIR\PasterToolsForDesktop.exe"
    IfErrors 0 replace_done
    IntOp $R2 $R2 + 1
    ${If} $R2 < 10
      Sleep 500
      Goto replace_loop
    ${EndIf}
    Delete "$INSTDIR\PasterToolsForDesktop.exe.new"
    SetErrorLevel 2
    Abort "PasterToolsForDesktop is still running. Quit it and try again."
  replace_done:

  File "/oname=icon.ico" "${ICON_ICO}"
!ifdef MOCR_EXE
  File "/oname=mocr_engine.exe" "${MOCR_EXE}"
!endif

  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKCU "Software\PasterToolsForDesktop" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\PasterToolsForDesktop" "Version" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "DisplayName" "PasterToolsForDesktop"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "Publisher" "PasterToolsForDesktop"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop" "NoRepair" 1

  CreateDirectory "$SMPROGRAMS\PasterToolsForDesktop"
  CreateShortcut "$SMPROGRAMS\PasterToolsForDesktop\PasterToolsForDesktop.lnk" "$INSTDIR\PasterToolsForDesktop.exe" "" "$INSTDIR\icon.ico" 0
  CreateShortcut "$SMPROGRAMS\PasterToolsForDesktop\Uninstall PasterToolsForDesktop.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\icon.ico" 0
  CreateShortcut "$DESKTOP\PasterToolsForDesktop.lnk" "$INSTDIR\PasterToolsForDesktop.exe" "" "$INSTDIR\icon.ico" 0

  ; 静默/应用内被动升级结束后自动拉起新版 PasterToolsForDesktop
  ${If} $IsUpdateMode == "1"
    Exec '"$INSTDIR\PasterToolsForDesktop.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  nsExec::ExecToStack 'taskkill /IM PasterToolsForDesktop.exe /F'
  Pop $0
  Pop $1
  Sleep 500

  Delete "$DESKTOP\PasterToolsForDesktop.lnk"
  Delete "$SMPROGRAMS\PasterToolsForDesktop\PasterToolsForDesktop.lnk"
  Delete "$SMPROGRAMS\PasterToolsForDesktop\Uninstall PasterToolsForDesktop.lnk"
  RMDir "$SMPROGRAMS\PasterToolsForDesktop"

  Delete "$INSTDIR\PasterToolsForDesktop.exe"
  Delete "$INSTDIR\mocr_engine.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PasterToolsForDesktop"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "PasterToolsForDesktop"
  DeleteRegValue HKCU "Software\PasterToolsForDesktop" "InstallDir"
  DeleteRegValue HKCU "Software\PasterToolsForDesktop" "Version"
  DeleteRegKey /ifempty HKCU "Software\PasterToolsForDesktop"
SectionEnd
