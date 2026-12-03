; ── 安裝偵測與維護
LangString alreadyInstalled ${LANG_TRADCHINESE} "已偵測到安裝"
LangString alreadyInstalledLong ${LANG_TRADCHINESE} "$(^Name) ${VERSION} 已經安裝在這台電腦上。請選擇要執行的操作，然後點選 [下一步] 繼續。"
LangString newerVersionInstalled ${LANG_TRADCHINESE} "這台電腦上已安裝較新版本的 $(^Name)，不建議降級安裝。如果確實需要安裝這個舊版本，建議先解除安裝目前版本。請選擇要執行的操作，然後點選 [下一步] 繼續。"
LangString olderOrUnknownVersionInstalled ${LANG_TRADCHINESE} "這台電腦上已安裝的 $(^Name) 版本較舊或無法辨識。建議先解除安裝目前版本，再重新安裝。請選擇要執行的操作，然後點選 [下一步] 繼續。"
LangString older ${LANG_TRADCHINESE} "較舊版本"
LangString unknown ${LANG_TRADCHINESE} "未知"
LangString chooseMaintenanceOption ${LANG_TRADCHINESE} "請選擇要執行的維護操作。"
LangString addOrReinstall ${LANG_TRADCHINESE} "新增或重新安裝"
LangString uninstallApp ${LANG_TRADCHINESE} "解除安裝 $(^Name)"
LangString uninstallBeforeInstalling ${LANG_TRADCHINESE} "先解除安裝舊版本，再重新安裝"
LangString dontUninstall ${LANG_TRADCHINESE} "略過"
LangString dontUninstallDowngrade ${LANG_TRADCHINESE} "略過（需先解除安裝才能降級）"
LangString silentDowngrades ${LANG_TRADCHINESE} "本安裝程式不支援無訊息降級，請改用圖形介面安裝。$\r$\n"
LangString unableToUninstall ${LANG_TRADCHINESE} "無法解除安裝。請嘗試重新執行解除安裝程式，或聯絡軟體供應商尋求協助。"
LangString chooseHowToInstall ${LANG_TRADCHINESE} "請選擇安裝方式。"

; ── 應用程式執行狀態偵測
LangString appRunning ${LANG_TRADCHINESE} "偵測到 $(^Name) 正在執行，請先關閉它再重試。"
LangString appRunningOkKill ${LANG_TRADCHINESE} "偵測到 $(^Name) 正在執行，$\r$\n點選 [確定] 將強制結束它。"
LangString failedToKillApp ${LANG_TRADCHINESE} "無法結束正在執行的 $(^Name)，請手動關閉後再試。"
LangString noPermissionToCloseApp ${LANG_TRADCHINESE} "權限不足，無法關閉 $(^Name)。請手動關閉後再試。"

; ── WebView2 執行階段
LangString webview2Downloading ${LANG_TRADCHINESE} "$(^Name) 需要 WebView2 才能執行，而 WebView2 是 Microsoft 以 Edge（Chromium）為基礎提供的內嵌瀏覽器控制項。這台電腦尚未安裝它，因此需要先下載並安裝：$\r$\n$\r$\n正在下載 WebView2 啟動載入器...$\r$\n$\r$\nWebView2 只需安裝一次即可長期使用；Windows 10 1809 以上版本與 Windows 11 通常已預先安裝。"
LangString webview2DownloadSuccess ${LANG_TRADCHINESE} "WebView2 啟動載入器下載完成"
LangString webview2DownloadError ${LANG_TRADCHINESE} "WebView2 執行階段下載失敗（$Webview2DownloadResult）。請重新執行安裝程式，或聯絡軟體供應商尋求協助。"
LangString installingWebview2 ${LANG_TRADCHINESE} "$(^Name) 需要 WebView2 才能執行，而 WebView2 是 Microsoft 以 Edge（Chromium）為基礎提供的內嵌瀏覽器控制項。這台電腦尚未安裝它，因此需要先下載並安裝：$\r$\n$\r$\n正在安裝 WebView2 執行階段...$\r$\n$\r$\nWebView2 只需安裝一次即可長期使用；Windows 10 1809 以上版本與 Windows 11 通常已預先安裝。"
LangString webview2InstallSuccess ${LANG_TRADCHINESE} "WebView2 執行階段安裝完成"
LangString webview2InstallError ${LANG_TRADCHINESE} "WebView2 執行階段安裝失敗，結束代碼 $Webview2InstallExitCode。請重新執行安裝程式，或聯絡軟體供應商尋求協助。"
LangString webview2AbortError ${LANG_TRADCHINESE} "WebView2 執行階段安裝失敗，缺少它應用程式無法正常執行。請重新執行安裝程式，或聯絡軟體供應商尋求協助。"

; ── 捷徑與個人資料
LangString createDesktop ${LANG_TRADCHINESE} "建立桌面捷徑"
LangString deleteAppData ${LANG_TRADCHINESE} "同時刪除個人資料，例如學生名單、點名紀錄等。此操作無法復原，請謹慎選擇。"

; ── 歡迎頁
LangString MUI_TEXT_WELCOME_INFO_TITLE ${LANG_TRADCHINESE} "歡迎安裝 $(^Name)"
LangString MUI_TEXT_WELCOME_INFO_TEXT ${LANG_TRADCHINESE} "$(^Name) 是一款輕巧、易用的課堂點名工具：從學生名單中隨機抽籤，自動記錄出缺席，並管理學生與出缺席資料。$\r$\n$\r$\n安裝只需幾個步驟。$_CLICK"
LangString MUI_UNTEXT_WELCOME_INFO_TITLE ${LANG_TRADCHINESE} "歡迎解除安裝 $(^Name)"
LangString MUI_UNTEXT_WELCOME_INFO_TEXT ${LANG_TRADCHINESE} "接下來將解除安裝 $(^Name)。$\r$\n$\r$\n繼續之前，請確認 $(^Name) 已經關閉。$\r$\n$\r$\n$_CLICK"

; ── 安裝授權條款頁
LangString MUI_TEXT_LICENSE_TITLE ${LANG_TRADCHINESE} "授權條款"
LangString MUI_TEXT_LICENSE_SUBTITLE ${LANG_TRADCHINESE} "請閱讀以下條款，同意後即可繼續安裝 $(^Name)。"
LangString MUI_INNERTEXT_LICENSE_BOTTOM ${LANG_TRADCHINESE} "同意這些條款後，點選 [我同意(I)] 繼續安裝。"
LangString MUI_INNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_TRADCHINESE} "同意這些條款，請勾選下方選項後繼續安裝。$_CLICK"
LangString MUI_INNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_TRADCHINESE} "同意這些條款，請選擇下方第一個選項後繼續安裝。$_CLICK"
LangString MUI_UNTEXT_LICENSE_TITLE ${LANG_TRADCHINESE} "授權條款"
LangString MUI_UNTEXT_LICENSE_SUBTITLE ${LANG_TRADCHINESE} "請閱讀以下條款，同意後即可繼續解除安裝 $(^Name)。"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM ${LANG_TRADCHINESE} "同意這些條款後，點選 [我同意(I)] 繼續解除安裝；點選 [取消(C)] 將結束解除安裝程式。"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_TRADCHINESE} "同意這些條款，請勾選下方選項後繼續解除安裝。$_CLICK"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_TRADCHINESE} "同意這些條款，請選擇下方第一個選項後繼續解除安裝。$_CLICK"
LangString MUI_INNERTEXT_LICENSE_TOP ${LANG_TRADCHINESE} "按 [PgDn] 向下換頁，或拖曳右側捲軸，閱讀其餘條款。"

; ── 元件頁
LangString MUI_TEXT_COMPONENTS_TITLE ${LANG_TRADCHINESE} "元件"
LangString MUI_TEXT_COMPONENTS_SUBTITLE ${LANG_TRADCHINESE} "選擇要安裝的 $(^Name) 元件。"
LangString MUI_UNTEXT_COMPONENTS_TITLE ${LANG_TRADCHINESE} "元件"
LangString MUI_UNTEXT_COMPONENTS_SUBTITLE ${LANG_TRADCHINESE} "選擇要解除安裝的 $(^Name) 元件。"
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_TITLE ${LANG_TRADCHINESE} "元件說明"
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO ${LANG_TRADCHINESE} "將游標停留在元件名稱上，即可查看該元件的說明。"

; ── 安裝目錄頁
LangString MUI_TEXT_DIRECTORY_TITLE ${LANG_TRADCHINESE} "安裝位置"
LangString MUI_TEXT_DIRECTORY_SUBTITLE ${LANG_TRADCHINESE} "選擇 $(^Name) 的安裝資料夾；維持預設通常即可。"
LangString MUI_UNTEXT_DIRECTORY_TITLE ${LANG_TRADCHINESE} "安裝位置"
LangString MUI_UNTEXT_DIRECTORY_SUBTITLE ${LANG_TRADCHINESE} "確認 $(^Name) 的安裝資料夾。"

; ── 安裝進度頁
LangString MUI_TEXT_INSTALLING_TITLE ${LANG_TRADCHINESE} "正在安裝"
LangString MUI_TEXT_INSTALLING_SUBTITLE ${LANG_TRADCHINESE} "正在安裝 $(^Name)，請稍候。"
LangString MUI_TEXT_FINISH_TITLE ${LANG_TRADCHINESE} "安裝完成"
LangString MUI_TEXT_FINISH_SUBTITLE ${LANG_TRADCHINESE} "$(^Name) 已安裝完成。"
LangString MUI_TEXT_ABORT_TITLE ${LANG_TRADCHINESE} "安裝已中止"
LangString MUI_TEXT_ABORT_SUBTITLE ${LANG_TRADCHINESE} "你可以稍後重新執行安裝程式繼續安裝。"

; ── 解除安裝進度頁
LangString MUI_UNTEXT_UNINSTALLING_TITLE ${LANG_TRADCHINESE} "正在解除安裝"
LangString MUI_UNTEXT_UNINSTALLING_SUBTITLE ${LANG_TRADCHINESE} "正在解除安裝 $(^Name)，請稍候。"
LangString MUI_UNTEXT_FINISH_TITLE ${LANG_TRADCHINESE} "解除安裝完成"
LangString MUI_UNTEXT_FINISH_SUBTITLE ${LANG_TRADCHINESE} "$(^Name) 已解除安裝完成。"
LangString MUI_UNTEXT_ABORT_TITLE ${LANG_TRADCHINESE} "解除安裝已中止"
LangString MUI_UNTEXT_ABORT_SUBTITLE ${LANG_TRADCHINESE} "你可以稍後重新執行解除安裝程式。"

; ── 安裝完成頁
LangString MUI_TEXT_FINISH_INFO_TITLE ${LANG_TRADCHINESE} "$(^Name) 安裝完成"
LangString MUI_TEXT_FINISH_INFO_TEXT ${LANG_TRADCHINESE} "$(^Name) 已安裝到這台電腦。$\r$\n如需建立桌面捷徑或立即執行，請勾選下方的選項。$\r$\n$\r$\n點選 [完成(F)] 關閉安裝程式。"
LangString MUI_TEXT_FINISH_INFO_REBOOT ${LANG_TRADCHINESE} "需要重新啟動才能完成 $(^Name) 的安裝。是否立即重新啟動？"

; ── 解除安裝完成頁
LangString MUI_UNTEXT_FINISH_INFO_TITLE ${LANG_TRADCHINESE} "$(^Name) 解除安裝完成"
LangString MUI_UNTEXT_FINISH_INFO_TEXT ${LANG_TRADCHINESE} "$(^Name) 已從這台電腦解除安裝。$\r$\n點選 [完成] 關閉解除安裝程式。$\r$\n$\r$\n感謝你曾經使用 $(^Name)，歡迎提供建議與想法。"
LangString MUI_UNTEXT_FINISH_INFO_REBOOT ${LANG_TRADCHINESE} "需要重新啟動才能完成 $(^Name) 的解除安裝。是否立即重新啟動？"

; ── 安裝/解除安裝共用完成頁
LangString MUI_TEXT_FINISH_REBOOTNOW ${LANG_TRADCHINESE} "是，立即重新啟動(&Y)"
LangString MUI_TEXT_FINISH_REBOOTLATER ${LANG_TRADCHINESE} "否，稍後自行重新啟動(&N)"
LangString MUI_TEXT_FINISH_RUN ${LANG_TRADCHINESE} "執行 $(^Name)(&R)"
LangString MUI_TEXT_FINISH_SHOWREADME ${LANG_TRADCHINESE} "檢視讀我檔案(&M)"
LangString MUI_BUTTONTEXT_FINISH ${LANG_TRADCHINESE} "完成(&F)"

; ── 開始功能表頁
LangString MUI_TEXT_STARTMENU_TITLE ${LANG_TRADCHINESE} "選擇開始功能表資料夾"
LangString MUI_TEXT_STARTMENU_SUBTITLE ${LANG_TRADCHINESE} "選擇捷徑的存放位置。"
LangString MUI_INNERTEXT_STARTMENU_TOP ${LANG_TRADCHINESE} "選擇開始功能表資料夾，也可以輸入新名稱建立資料夾。"
LangString MUI_INNERTEXT_STARTMENU_CHECKBOX ${LANG_TRADCHINESE} "不要建立捷徑(&N)"

; ── 解除安裝確認頁
LangString MUI_UNTEXT_CONFIRM_TITLE ${LANG_TRADCHINESE} "解除安裝 $(^Name)"
LangString MUI_UNTEXT_CONFIRM_SUBTITLE ${LANG_TRADCHINESE} "即將從這台電腦移除 $(^Name)。"

; ── 中止提示
LangString MUI_TEXT_ABORTWARNING ${LANG_TRADCHINESE} "確定要結束 $(^Name) 安裝程式嗎？"
LangString MUI_UNTEXT_ABORTWARNING ${LANG_TRADCHINESE} "確定要結束 $(^Name) 解除安裝程式嗎？"

; ── 安裝範圍頁
LangString MULTIUSER_TEXT_INSTALLMODE_TITLE ${LANG_TRADCHINESE} "選擇安裝範圍"
LangString MULTIUSER_TEXT_INSTALLMODE_SUBTITLE ${LANG_TRADCHINESE} "選擇要為目前使用者，還是為這台電腦的所有使用者安裝 $(^Name)。"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_TOP ${LANG_TRADCHINESE} "選擇安裝範圍。為所有使用者安裝需要系統管理員權限。$_CLICK"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS ${LANG_TRADCHINESE} "為這台電腦的所有使用者安裝(&A)"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER ${LANG_TRADCHINESE} "僅為我安裝(&M)"

; ── 產品顯示名稱（核心預設派生自 Name 指令，這裡覆寫為中文名稱）
LangString ^Name ${LANG_TRADCHINESE} "自動點名軟體"
