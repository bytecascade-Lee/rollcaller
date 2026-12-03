; ── Install detection and maintenance
LangString alreadyInstalled ${LANG_ENGLISH} "Already installed"
LangString alreadyInstalledLong ${LANG_ENGLISH} "$(^Name) ${VERSION} is already installed on this computer. Choose what you want to do, then click [Next] to continue."
LangString newerVersionInstalled ${LANG_ENGLISH} "A newer version of $(^Name) is already installed on this computer, so downgrading is not recommended. If you really need this older version, uninstall the current one first. Choose what you want to do, then click [Next] to continue."
LangString olderOrUnknownVersionInstalled ${LANG_ENGLISH} "The version of $(^Name) installed on this computer is older or could not be identified. It is recommended to uninstall it first, then install again. Choose what you want to do, then click [Next] to continue."
LangString older ${LANG_ENGLISH} "older"
LangString unknown ${LANG_ENGLISH} "unknown"
LangString chooseMaintenanceOption ${LANG_ENGLISH} "Choose the maintenance action to perform."
LangString addOrReinstall ${LANG_ENGLISH} "Add or reinstall"
LangString uninstallApp ${LANG_ENGLISH} "Uninstall $(^Name)"
LangString uninstallBeforeInstalling ${LANG_ENGLISH} "Uninstall the old version, then reinstall"
LangString dontUninstall ${LANG_ENGLISH} "Skip"
LangString dontUninstallDowngrade ${LANG_ENGLISH} "Skip (downgrading requires uninstalling first)"
LangString silentDowngrades ${LANG_ENGLISH} "This installer does not support silent downgrades. Please run the graphical installer instead.$\r$\n"
LangString unableToUninstall ${LANG_ENGLISH} "Unable to uninstall. Try running the uninstaller again, or contact the software vendor for help."
LangString chooseHowToInstall ${LANG_ENGLISH} "Choose how to install."

; ── Running application check
LangString appRunning ${LANG_ENGLISH} "$(^Name) is running. Please close it and try again."
LangString appRunningOkKill ${LANG_ENGLISH} "$(^Name) is running.$\r$\nClick [OK] to force it to close."
LangString failedToKillApp ${LANG_ENGLISH} "Could not close the running $(^Name). Please close it manually and try again."
LangString noPermissionToCloseApp ${LANG_ENGLISH} "Not enough permissions to close $(^Name). Please close it manually and try again."

; ── WebView2 runtime
LangString webview2Downloading ${LANG_ENGLISH} "$(^Name) runs on WebView2, the embedded browser control Microsoft provides as part of Edge (Chromium). It is not installed on this computer yet, so it needs to be downloaded and installed first:$\r$\n$\r$\nDownloading the WebView2 bootstrapper...$\r$\n$\r$\nWebView2 only needs to be installed once. Windows 10 1809 and later, and Windows 11, usually ship with it."
LangString webview2DownloadSuccess ${LANG_ENGLISH} "WebView2 bootstrapper downloaded"
LangString webview2DownloadError ${LANG_ENGLISH} "Failed to download the WebView2 runtime ($Webview2DownloadResult). Run the installer again, or contact the software vendor for help."
LangString installingWebview2 ${LANG_ENGLISH} "$(^Name) runs on WebView2, the embedded browser control Microsoft provides as part of Edge (Chromium). It is not installed on this computer yet, so it needs to be downloaded and installed first:$\r$\n$\r$\nInstalling the WebView2 runtime...$\r$\n$\r$\nWebView2 only needs to be installed once. Windows 10 1809 and later, and Windows 11, usually ship with it."
LangString webview2InstallSuccess ${LANG_ENGLISH} "WebView2 runtime installed"
LangString webview2InstallError ${LANG_ENGLISH} "Failed to install the WebView2 runtime, exit code $Webview2InstallExitCode. Run the installer again, or contact the software vendor for help."
LangString webview2AbortError ${LANG_ENGLISH} "Failed to install the WebView2 runtime. The application cannot run without it. Run the installer again, or contact the software vendor for help."

; ── Shortcuts and personal data
LangString createDesktop ${LANG_ENGLISH} "Create a desktop shortcut"
LangString deleteAppData ${LANG_ENGLISH} "Also delete personal data such as the student list and roll-call records. This cannot be undone, so choose carefully."

; ── Welcome page
LangString MUI_TEXT_WELCOME_INFO_TITLE ${LANG_ENGLISH} "Welcome to $(^Name) Setup"
LangString MUI_TEXT_WELCOME_INFO_TEXT ${LANG_ENGLISH} "$(^Name) is a lightweight, easy-to-use classroom roll-call tool: pick a student at random from the class list, record attendance automatically, and manage students and attendance data.$\r$\n$\r$\nSetup takes just a few steps. $_CLICK"
LangString MUI_UNTEXT_WELCOME_INFO_TITLE ${LANG_ENGLISH} "Welcome to $(^Name) Uninstall"
LangString MUI_UNTEXT_WELCOME_INFO_TEXT ${LANG_ENGLISH} "This wizard will remove $(^Name) from your computer.$\r$\n$\r$\nMake sure $(^Name) is not running before you continue.$\r$\n$\r$\n$_CLICK"

; ── Install license page
LangString MUI_TEXT_LICENSE_TITLE ${LANG_ENGLISH} "License Agreement"
LangString MUI_TEXT_LICENSE_SUBTITLE ${LANG_ENGLISH} "Please read the following terms. Agree to them to continue installing $(^Name)."
LangString MUI_INNERTEXT_LICENSE_BOTTOM ${LANG_ENGLISH} "If you accept the terms, click [I Agree(I)] to continue."
LangString MUI_INNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_ENGLISH} "If you accept the terms, select the check box below to continue. $_CLICK"
LangString MUI_INNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_ENGLISH} "If you accept the terms, select the first option below to continue. $_CLICK"
LangString MUI_UNTEXT_LICENSE_TITLE ${LANG_ENGLISH} "License Agreement"
LangString MUI_UNTEXT_LICENSE_SUBTITLE ${LANG_ENGLISH} "Please read the following terms. Agree to them to continue uninstalling $(^Name)."
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM ${LANG_ENGLISH} "If you accept the terms, click [I Agree(I)] to continue uninstalling; click [Cancel(C)] to quit the uninstaller."
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_CHECKBOX ${LANG_ENGLISH} "If you accept the terms, select the check box below to continue uninstalling. $_CLICK"
LangString MUI_UNINNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS ${LANG_ENGLISH} "If you accept the terms, select the first option below to continue uninstalling. $_CLICK"
LangString MUI_INNERTEXT_LICENSE_TOP ${LANG_ENGLISH} "Press [PgDn] to scroll down, or drag the scroll bar, to read the rest of the terms."

; ── Components page
LangString MUI_TEXT_COMPONENTS_TITLE ${LANG_ENGLISH} "Components"
LangString MUI_TEXT_COMPONENTS_SUBTITLE ${LANG_ENGLISH} "Select the $(^Name) components to install."
LangString MUI_UNTEXT_COMPONENTS_TITLE ${LANG_ENGLISH} "Components"
LangString MUI_UNTEXT_COMPONENTS_SUBTITLE ${LANG_ENGLISH} "Select the $(^Name) components to uninstall."
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_TITLE ${LANG_ENGLISH} "Component description"
LangString MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO ${LANG_ENGLISH} "Hover over a component name to see its description."

; ── Install directory page
LangString MUI_TEXT_DIRECTORY_TITLE ${LANG_ENGLISH} "Install location"
LangString MUI_TEXT_DIRECTORY_SUBTITLE ${LANG_ENGLISH} "Choose the folder to install $(^Name) into; the default is usually fine."
LangString MUI_UNTEXT_DIRECTORY_TITLE ${LANG_ENGLISH} "Install location"
LangString MUI_UNTEXT_DIRECTORY_SUBTITLE ${LANG_ENGLISH} "Confirm the folder $(^Name) is installed in."

; ── Installing page
LangString MUI_TEXT_INSTALLING_TITLE ${LANG_ENGLISH} "Installing"
LangString MUI_TEXT_INSTALLING_SUBTITLE ${LANG_ENGLISH} "Installing $(^Name), please wait."
LangString MUI_TEXT_FINISH_TITLE ${LANG_ENGLISH} "Installation complete"
LangString MUI_TEXT_FINISH_SUBTITLE ${LANG_ENGLISH} "$(^Name) has been installed."
LangString MUI_TEXT_ABORT_TITLE ${LANG_ENGLISH} "Installation aborted"
LangString MUI_TEXT_ABORT_SUBTITLE ${LANG_ENGLISH} "You can run the installer again later to finish installing."

; ── Uninstalling page
LangString MUI_UNTEXT_UNINSTALLING_TITLE ${LANG_ENGLISH} "Uninstalling"
LangString MUI_UNTEXT_UNINSTALLING_SUBTITLE ${LANG_ENGLISH} "Uninstalling $(^Name), please wait."
LangString MUI_UNTEXT_FINISH_TITLE ${LANG_ENGLISH} "Uninstall complete"
LangString MUI_UNTEXT_FINISH_SUBTITLE ${LANG_ENGLISH} "$(^Name) has been uninstalled."
LangString MUI_UNTEXT_ABORT_TITLE ${LANG_ENGLISH} "Uninstall aborted"
LangString MUI_UNTEXT_ABORT_SUBTITLE ${LANG_ENGLISH} "You can run the uninstaller again later."

; ── Install finish page
LangString MUI_TEXT_FINISH_INFO_TITLE ${LANG_ENGLISH} "$(^Name) installed"
LangString MUI_TEXT_FINISH_INFO_TEXT ${LANG_ENGLISH} "$(^Name) has been installed on this computer.$\r$\nSelect the options below if you want a desktop shortcut or to start it now.$\r$\n$\r$\nClick [Finish(F)] to close Setup."
LangString MUI_TEXT_FINISH_INFO_REBOOT ${LANG_ENGLISH} "A restart is required to finish installing $(^Name). Restart now?"

; ── Uninstall finish page
LangString MUI_UNTEXT_FINISH_INFO_TITLE ${LANG_ENGLISH} "$(^Name) uninstalled"
LangString MUI_UNTEXT_FINISH_INFO_TEXT ${LANG_ENGLISH} "$(^Name) has been removed from this computer.$\r$\nClick [Finish] to close the uninstaller.$\r$\n$\r$\nThanks for having used $(^Name); feedback is always welcome."
LangString MUI_UNTEXT_FINISH_INFO_REBOOT ${LANG_ENGLISH} "A restart is required to finish uninstalling $(^Name). Restart now?"

; ── Shared finish page
LangString MUI_TEXT_FINISH_REBOOTNOW ${LANG_ENGLISH} "Yes, restart now(&Y)"
LangString MUI_TEXT_FINISH_REBOOTLATER ${LANG_ENGLISH} "No, I will restart later(&N)"
LangString MUI_TEXT_FINISH_RUN ${LANG_ENGLISH} "Run $(^Name)(&R)"
LangString MUI_TEXT_FINISH_SHOWREADME ${LANG_ENGLISH} "Show Readme(&M)"
LangString MUI_BUTTONTEXT_FINISH ${LANG_ENGLISH} "Finish(&F)"

; ── Start Menu page
LangString MUI_TEXT_STARTMENU_TITLE ${LANG_ENGLISH} "Choose Start Menu folder"
LangString MUI_TEXT_STARTMENU_SUBTITLE ${LANG_ENGLISH} "Choose where the shortcuts are placed."
LangString MUI_INNERTEXT_STARTMENU_TOP ${LANG_ENGLISH} "Choose a Start Menu folder, or type a new name to create one."
LangString MUI_INNERTEXT_STARTMENU_CHECKBOX ${LANG_ENGLISH} "Don't create shortcuts(&N)"

; ── Uninstall confirmation page
LangString MUI_UNTEXT_CONFIRM_TITLE ${LANG_ENGLISH} "Uninstall $(^Name)"
LangString MUI_UNTEXT_CONFIRM_SUBTITLE ${LANG_ENGLISH} "$(^Name) is about to be removed from this computer."

; ── Abort warnings
LangString MUI_TEXT_ABORTWARNING ${LANG_ENGLISH} "Are you sure you want to quit $(^Name) Setup?"
LangString MUI_UNTEXT_ABORTWARNING ${LANG_ENGLISH} "Are you sure you want to quit the $(^Name) uninstaller?"

; ── Install scope page
LangString MULTIUSER_TEXT_INSTALLMODE_TITLE ${LANG_ENGLISH} "Choose install scope"
LangString MULTIUSER_TEXT_INSTALLMODE_SUBTITLE ${LANG_ENGLISH} "Choose whether to install $(^Name) for the current user only or for all users of this computer."
LangString MULTIUSER_INNERTEXT_INSTALLMODE_TOP ${LANG_ENGLISH} "Choose the install scope. Installing for all users requires administrator rights. $_CLICK"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS ${LANG_ENGLISH} "Install for all users of this computer(&A)"
LangString MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER ${LANG_ENGLISH} "Install for me only(&M)"

; ── Product display name (the default is derived from the Name command; override it here)
LangString ^Name ${LANG_ENGLISH} "rollcaller"
