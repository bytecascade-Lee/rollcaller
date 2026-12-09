; 模板内置的「删除应用程序数据」删的是 $APPDATA\$BUNDLEID 与 $LOCALAPPDATA\$BUNDLEID，
; 即 com.serene.client.rollcaller，而本应用的数据根目录是 $LOCALAPPDATA\serene\rollcaller，
; 两者不一致 => 内置复选框是空操作，学生名单与点名记录会永久残留。
;
; 这里补删真实目录。

!macro NSIS_HOOK_POSTUNINSTALL
  ; 用户勾了「删除应用程序数据」，且不是更新流程
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current

    RMDir /r /REBOOTOK "$LOCALAPPDATA\serene\rollcaller"

    ; 组织目录只在已空时才被移除，同一目录下可能还有其他产品，非递归不会误删
    RMDir "$LOCALAPPDATA\serene"
  ${EndIf}
!macroend
