; ── 安装检测与维护
LangString alreadyInstalled ${LANG_SIMPCHINESE} "已检测到安装"
LangString alreadyInstalledLong ${LANG_SIMPCHINESE} "$(^Name) ${VERSION} 已经安装在这台电脑上。请选择要执行的操作，然后点击 [下一步] 继续。"
LangString newerVersionInstalled ${LANG_SIMPCHINESE} "这台电脑上已安装更新版本的 $(^Name)，不建议降级安装。如果确实需要安装这个旧版本，建议先卸载当前版本。请选择要执行的操作，然后点击 [下一步] 继续。"
LangString olderOrUnknownVersionInstalled ${LANG_SIMPCHINESE} "这台电脑上已安装的 $(^Name) 版本较旧或无法识别。建议先卸载当前版本，再重新安装。请选择要执行的操作，然后点击 [下一步] 继续。"
LangString older ${LANG_SIMPCHINESE} "较旧版本"
LangString unknown ${LANG_SIMPCHINESE} "未知"
LangString chooseMaintenanceOption ${LANG_SIMPCHINESE} "请选择要执行的维护操作。"
LangString addOrReinstall ${LANG_SIMPCHINESE} "添加或重新安装"
LangString uninstallApp ${LANG_SIMPCHINESE} "卸载 $(^Name)"
LangString uninstallBeforeInstalling ${LANG_SIMPCHINESE} "卸载旧版本，然后重新安装"
LangString dontUninstall ${LANG_SIMPCHINESE} "跳过"
LangString dontUninstallDowngrade ${LANG_SIMPCHINESE} "跳过（需先卸载才能降级）"
LangString silentDowngrades ${LANG_SIMPCHINESE} "本安装程序不支持静默降级，请改用图形界面安装。$\r$\n"
LangString unableToUninstall ${LANG_SIMPCHINESE} "无法卸载。请尝试重新运行卸载程序，或联系软件提供商获取帮助。"
LangString chooseHowToInstall ${LANG_SIMPCHINESE} "请选择安装方式。"

; ── 应用运行状态检测
LangString appRunning ${LANG_SIMPCHINESE} "检测到 $(^Name) 正在运行，请先关闭它再重试。"
LangString appRunningOkKill ${LANG_SIMPCHINESE} "检测到 $(^Name) 正在运行，$\r$\n点击 [确定] 将强制结束它。"
LangString failedToKillApp ${LANG_SIMPCHINESE} "无法结束正在运行的 $(^Name)，请手动关闭后再试。"
LangString noPermissionToCloseApp ${LANG_SIMPCHINESE} "权限不足，无法关闭 $(^Name)。请手动关闭后再试。"

; ── WebView2 运行时
LangString webview2Downloading ${LANG_SIMPCHINESE} "$(^Name) 依靠 WebView2 运行，而 WebView2 是 Microsoft 基于 Edge（Chromium）提供的嵌入式浏览器控件。你的电脑上还没有安装它，因此需要先下载并安装：$\r$\n$\r$\n正在下载 WebView2 引导程序...$\r$\n$\r$\nWebView2 只需安装一次即可长期使用；Windows 10 1809 及以上版本与 Windows 11 通常已预装。"
LangString webview2DownloadSuccess ${LANG_SIMPCHINESE} "WebView2 引导程序下载完成"
LangString webview2DownloadError ${LANG_SIMPCHINESE} "WebView2 运行时下载失败（$Webview2DownloadResult）。请重新运行安装程序，或联系软件提供商获取帮助。"
LangString installingWebview2 ${LANG_SIMPCHINESE} "$(^Name) 依靠 WebView2 运行，而 WebView2 是 Microsoft 基于 Edge（Chromium）提供的嵌入式浏览器控件。你的电脑上还没有安装它，因此需要先下载并安装：$\r$\n$\r$\n正在安装 WebView2 运行时...$\r$\n$\r$\nWebView2 只需安装一次即可长期使用；Windows 10 1809 及以上版本与 Windows 11 通常已预装。"
LangString webview2InstallSuccess ${LANG_SIMPCHINESE} "WebView2 运行时安装完成"
LangString webview2InstallError ${LANG_SIMPCHINESE} "WebView2 运行时安装失败，退出代码 $Webview2InstallExitCode。请重新运行安装程序，或联系软件提供商获取帮助。"
LangString webview2AbortError ${LANG_SIMPCHINESE} "WebView2 运行时安装失败，缺少它应用无法正常运行。请重新运行安装程序，或联系软件提供商获取帮助。"

; ── 快捷方式与个人数据
LangString createDesktop ${LANG_SIMPCHINESE} "创建桌面快捷方式"
LangString deleteAppData ${LANG_SIMPCHINESE} "同时删除个人数据，如学生名单、点名记录等。此操作不可恢复，请谨慎选择。"

; ── 欢迎页
LangString MUI_TEXT_WELCOME_INFO_TITLE ${LANG_SIMPCHINESE} "欢迎安装 $(^Name)"
LangString MUI_TEXT_WELCOME_INFO_TEXT ${LANG_SIMPCHINESE} "$(^Name) 是一款轻量、易用的课堂点名工具：从学生名单中随机抽取，自动记录考勤，并管理学生与考勤数据。$\r$\n$\r$\n安装只需几步。$_CLICK"
LangString MUI_UNTEXT_WELCOME_INFO_TITLE ${LANG_SIMPCHINESE} "欢迎卸载 $(^Name)"
LangString MUI_UNTEXT_WELCOME_INFO_TEXT ${LANG_SIMPCHINESE} "接下来将卸载 $(^Name)。$\r$\n$\r$\n继续之前，请确认 $(^Name) 已经关闭。$\r$\n$\r$\n$_CLICK"

; ── 安装许可协议页
LangString MUI_TEXT_LICENSE_TITLE ${LANG_SIMPCHINESE} "许可协议"
LangString MUI_TEXT_LICENSE_SUBTITLE ${LANG_SIMPCHINESE} "请阅读以下条款，同意后即可继续安装 $(^Name)。"
LangString MUI_INNERTEXT_LICENSE_BOTTOM ${LANG_SIMPCHINESE} "同意这些条款后，点击 [我同意(I)] 继续安装。"
LangString MUI_INNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_SIMPCHINESE} "同意这些条款，请勾选下方选项后继续安装。$_CLICK"
LangString MUI_INNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_SIMPCHINESE} "同意这些条款，请选择下方第一个选项后继续安装。$_CLICK"
LangString MUI_UNTEXT_LICENSE_TITLE ${LANG_SIMPCHINESE} "许可协议"
LangString MUI_UNTEXT_LICENSE_SUBTITLE ${LANG_SIMPCHINESE} "请阅读以下条款，同意后即可继续卸载 $(^Name)。"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM ${LANG_SIMPCHINESE} "同意这些条款后，点击 [我同意(I)] 继续卸载；点击 [取消(C)] 将退出卸载程序。"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_SIMPCHINESE} "同意这些条款，请勾选下方选项后继续卸载。$_CLICK"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_SIMPCHINESE} "同意这些条款，请选择下方第一个选项后继续卸载。$_CLICK"
LangString MUI_INNERTEXT_LICENSE_TOP ${LANG_SIMPCHINESE} "按 [PgDn] 向下翻页，或拖动右侧滚动条，阅读剩余条款。"

; ── 组件页
LangString MUI_TEXT_COMPONENTS_TITLE ${LANG_SIMPCHINESE} "组件"
LangString MUI_TEXT_COMPONENTS_SUBTITLE ${LANG_SIMPCHINESE} "选择要安装的 $(^Name) 组件。"
LangString MUI_UNTEXT_COMPONENTS_TITLE ${LANG_SIMPCHINESE} "组件"
LangString MUI_UNTEXT_COMPONENTS_SUBTITLE ${LANG_SIMPCHINESE} "选择要卸载的 $(^Name) 组件。"
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_TITLE ${LANG_SIMPCHINESE} "组件说明"
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO ${LANG_SIMPCHINESE} "将光标悬停在组件名称上，即可查看该组件的说明。"

; ── 安装目录页
LangString MUI_TEXT_DIRECTORY_TITLE ${LANG_SIMPCHINESE} "安装位置"
LangString MUI_TEXT_DIRECTORY_SUBTITLE ${LANG_SIMPCHINESE} "选择 $(^Name) 的安装文件夹；保持默认通常即可。"
LangString MUI_UNTEXT_DIRECTORY_TITLE ${LANG_SIMPCHINESE} "安装位置"
LangString MUI_UNTEXT_DIRECTORY_SUBTITLE ${LANG_SIMPCHINESE} "确认 $(^Name) 的安装文件夹。"

; ── 安装进度页
LangString MUI_TEXT_INSTALLING_TITLE ${LANG_SIMPCHINESE} "正在安装"
LangString MUI_TEXT_INSTALLING_SUBTITLE ${LANG_SIMPCHINESE} "正在安装 $(^Name)，请稍候。"
LangString MUI_TEXT_FINISH_TITLE ${LANG_SIMPCHINESE} "安装完成"
LangString MUI_TEXT_FINISH_SUBTITLE ${LANG_SIMPCHINESE} "$(^Name) 已安装完成。"
LangString MUI_TEXT_ABORT_TITLE ${LANG_SIMPCHINESE} "安装已中止"
LangString MUI_TEXT_ABORT_SUBTITLE ${LANG_SIMPCHINESE} "你可以稍后重新运行安装程序继续安装。"

; ── 卸载进度页
LangString MUI_UNTEXT_UNINSTALLING_TITLE ${LANG_SIMPCHINESE} "正在卸载"
LangString MUI_UNTEXT_UNINSTALLING_SUBTITLE ${LANG_SIMPCHINESE} "正在卸载 $(^Name)，请稍候。"
LangString MUI_UNTEXT_FINISH_TITLE ${LANG_SIMPCHINESE} "卸载完成"
LangString MUI_UNTEXT_FINISH_SUBTITLE ${LANG_SIMPCHINESE} "$(^Name) 已卸载完成。"
LangString MUI_UNTEXT_ABORT_TITLE ${LANG_SIMPCHINESE} "卸载已中止"
LangString MUI_UNTEXT_ABORT_SUBTITLE ${LANG_SIMPCHINESE} "你可以稍后重新运行卸载程序。"

; ── 安装完成页
LangString MUI_TEXT_FINISH_INFO_TITLE ${LANG_SIMPCHINESE} "$(^Name) 安装完成"
LangString MUI_TEXT_FINISH_INFO_TEXT ${LANG_SIMPCHINESE} "$(^Name) 已安装到这台电脑。$\r$\n如需创建桌面快捷方式或立即运行，请勾选下方的选项。$\r$\n$\r$\n点击 [完成(F)] 关闭安装程序。"
LangString MUI_TEXT_FINISH_INFO_REBOOT ${LANG_SIMPCHINESE} "需要重新启动才能完成 $(^Name) 的安装。是否立即重新启动？"

; ── 卸载完成页
LangString MUI_UNTEXT_FINISH_INFO_TITLE ${LANG_SIMPCHINESE} "$(^Name) 卸载完成"
LangString MUI_UNTEXT_FINISH_INFO_TEXT ${LANG_SIMPCHINESE} "$(^Name) 已从这台电脑卸载。$\r$\n点击 [完成] 关闭卸载程序。$\r$\n$\r$\n感谢你曾经使用 $(^Name)，欢迎把建议和想法反馈给我们。"
LangString MUI_UNTEXT_FINISH_INFO_REBOOT ${LANG_SIMPCHINESE} "需要重新启动才能完成 $(^Name) 的卸载。是否立即重新启动？"

; ── 安装/卸载共用完成页
LangString MUI_TEXT_FINISH_REBOOTNOW ${LANG_SIMPCHINESE} "是，立即重新启动(&Y)"
LangString MUI_TEXT_FINISH_REBOOTLATER ${LANG_SIMPCHINESE} "否，稍后我自己重新启动(&N)"
LangString MUI_TEXT_FINISH_RUN ${LANG_SIMPCHINESE} "运行 $(^Name)(&R)"
LangString MUI_TEXT_FINISH_SHOWREADME ${LANG_SIMPCHINESE} "查看自述文件(&M)"
LangString MUI_BUTTONTEXT_FINISH ${LANG_SIMPCHINESE} "完成(&F)"

; ── 开始菜单页
LangString MUI_TEXT_STARTMENU_TITLE ${LANG_SIMPCHINESE} "选择开始菜单文件夹"
LangString MUI_TEXT_STARTMENU_SUBTITLE ${LANG_SIMPCHINESE} "选择快捷方式的存放位置。"
LangString MUI_INNERTEXT_STARTMENU_TOP ${LANG_SIMPCHINESE} "选择开始菜单文件夹，也可以输入新名称创建文件夹。"
LangString MUI_INNERTEXT_STARTMENU_CHECKBOX ${LANG_SIMPCHINESE} "不创建快捷方式(&N)"

; ── 卸载确认页
LangString MUI_UNTEXT_CONFIRM_TITLE ${LANG_SIMPCHINESE} "卸载 $(^Name)"
LangString MUI_UNTEXT_CONFIRM_SUBTITLE ${LANG_SIMPCHINESE} "即将从这台电脑移除 $(^Name)。"

; ── 中止提示
LangString MUI_TEXT_ABORTWARNING ${LANG_SIMPCHINESE} "确定要退出 $(^Name) 安装程序吗？"
LangString MUI_UNTEXT_ABORTWARNING ${LANG_SIMPCHINESE} "确定要退出 $(^Name) 卸载程序吗？"

; ── 安装范围页
LangString MULTIUSER_TEXT_INSTALLMODE_TITLE ${LANG_SIMPCHINESE} "选择安装范围"
LangString MULTIUSER_TEXT_INSTALLMODE_SUBTITLE ${LANG_SIMPCHINESE} "选择为当前用户还是这台电脑的所有用户安装 $(^Name)。"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_TOP ${LANG_SIMPCHINESE} "选择安装范围。为所有用户安装需要管理员权限。$_CLICK"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS ${LANG_SIMPCHINESE} "为这台电脑的所有用户安装(&A)"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER ${LANG_SIMPCHINESE} "仅为我安装(&M)"

; ── 产品显示名（内核默认派生自 Name 指令，这里覆盖为中文名）
LangString ^Name ${LANG_SIMPCHINESE} "自动点名软件"
