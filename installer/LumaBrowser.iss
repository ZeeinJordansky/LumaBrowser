#define MyAppName "LumaBrowser"
#define MyAppVersion "0.2.0"
#define MyAppPublisher "Jordansky"
#define MyAppURL "https://github.com/ZeeinJordansky/LumaBrowser"
#define MyAppExeName "LumaBrowser.exe"
#define MyAppId "A42A7D33-8EC4-4AF3-9A2D-5B0AE431C3D7"
#define WebView2RuntimeId "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

[Setup]
AppId={{#MyAppId}}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\LumaBrowser
DefaultGroupName=LumaBrowser
DisableProgramGroupPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=no
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0.19041
OutputDir=..\dist
OutputBaseFilename=LumaBrowser-Setup-x64
SetupLogging=yes
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName=LumaBrowser
LicenseFile=EULA.txt
InfoBeforeFile=PRIVACY.txt
CloseApplications=yes
CloseApplicationsFilter=LumaBrowser.exe
RestartApplications=no
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
ExtraDiskSpaceRequired=104857600
UseSetupLdr=yes
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=LumaBrowser Setup
VersionInfoProductName=LumaBrowser
VersionInfoProductVersion={#MyAppVersion}
VersionInfoVersion=0.2.0.0

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
russian.DataPageTitle=Папка пользовательских данных
russian.DataPageDescription=Выберите расположение профиля браузера.
russian.DataPageSubCaption=Здесь будут храниться закладки, история, настройки, cookies, кэш и данные сайтов.
russian.ProfileModeTitle=Режим хранения
russian.ProfileModeDescription=Выберите стандартный или портативный профиль.
russian.ProfileModeSubCaption=Портативный режим хранит данные рядом с браузером и не создаёт пользовательские записи LumaBrowser в реестре.
russian.ProfileStandard=Стандартный режим — хранить данные в выбранной папке
russian.ProfilePortable=Портативный режим — хранить данные в папке приложения (Data)
russian.ExistingTitle=Найден существующий LumaBrowser
russian.ExistingDescription=Выберите, как выполнить установку поверх найденной версии.
russian.KeepData=Обновить браузер и сохранить профиль и настройки
russian.CleanData=Чистая переустановка — удалить профиль LumaBrowser
russian.DataDirectoryRequired=Укажите корректную папку для пользовательских данных.
russian.PortablePerUser=Портативный режим доступен только при установке для текущего пользователя. Вернитесь назад и выберите установку для текущего пользователя.
russian.RunningBrowser=LumaBrowser сейчас запущен. Закрыть его и продолжить установку?
russian.RunningBrowserCloseFailed=Не удалось закрыть LumaBrowser. Закройте браузер вручную и запустите установщик снова.
russian.DiskCheckFailed=Не удалось проверить свободное место на выбранном диске.
russian.DiskSpaceLow=На выбранном диске недостаточно свободного места. Требуется не менее 100 МБ.
russian.RuntimeMissing=Microsoft Edge WebView2 Runtime не обнаружен. Установщик установит Evergreen Runtime перед запуском LumaBrowser.
russian.CleanWarning=Чистая переустановка удалит папку профиля и все локальные данные LumaBrowser. Продолжить?
russian.PostInstallPin=Чтобы закрепить LumaBrowser на панели задач, запустите браузер, щёлкните его значок на панели задач правой кнопкой мыши и выберите «Закрепить на панели задач».
russian.PostInstallPortable=Портативный режим включён. Все данные браузера будут храниться в папке Data рядом с приложением. Для удаления просто удалите папку приложения.
russian.PostInstallStandard=Профиль сохранён отдельно от файлов браузера. Обычное удаление программы не удаляет ваши закладки и историю.
english.DataPageTitle=Browser data directory
english.DataPageDescription=Choose where LumaBrowser stores your browser profile.
english.DataPageSubCaption=Bookmarks, history, settings, cookies, cache and website data are stored here.
english.ProfileModeTitle=Storage mode
english.ProfileModeDescription=Choose standard or portable profile storage.
english.ProfileModeSubCaption=Portable mode stores browser data beside the application and removes LumaBrowser-specific registry entries.
english.ProfileStandard=Standard mode — store data in the selected folder
english.ProfilePortable=Portable mode — store data inside the application folder (Data)
english.ExistingTitle=Existing LumaBrowser installation found
english.ExistingDescription=Choose how Setup should handle the existing installation.
english.KeepData=Update LumaBrowser and keep the existing profile and settings
english.CleanData=Clean reinstall — delete the LumaBrowser profile
english.DataDirectoryRequired=Please select a valid browser data directory.
english.PortablePerUser=Portable mode is available only for the current-user installation. Go back and choose current-user installation.
english.RunningBrowser=LumaBrowser is running. Close it and continue Setup?
english.RunningBrowserCloseFailed=Could not close LumaBrowser. Close it manually and run Setup again.
english.DiskCheckFailed=Could not check the free disk space on the selected drive.
english.DiskSpaceLow=There is not enough free disk space. At least 100 MB is required.
english.RuntimeMissing=Microsoft Edge WebView2 Runtime was not detected. Setup will install the Evergreen Runtime before launching LumaBrowser.
english.CleanWarning=Clean reinstall deletes the LumaBrowser profile and all local browser data. Continue?
english.PostInstallPin=To pin LumaBrowser to the taskbar, start the browser, right-click its taskbar icon and choose "Pin to taskbar".
english.PostInstallPortable=Portable mode is enabled. Browser data is stored in the Data folder beside the application. Delete the application folder to remove it.
english.PostInstallStandard=Your profile is stored separately from application files. Uninstalling the application normally preserves bookmarks and history.

[Tasks]
Name: "startmenu"; Description: "Добавить папку LumaBrowser в меню «Пуск» / Add LumaBrowser to Start Menu"; GroupDescription: "Ярлыки / Shortcuts:"; Flags: checkedonce; Check: not IsPortableMode
Name: "desktopicon"; Description: "Создать значок на рабочем столе / Create a desktop icon"; GroupDescription: "Ярлыки / Shortcuts:"; Flags: unchecked; Check: not IsPortableMode
Name: "startup"; Description: "Запускать LumaBrowser при входе в Windows / Start LumaBrowser when Windows starts"; GroupDescription: "Дополнительно / Additional options:"; Flags: unchecked; Check: not IsPortableMode
Name: "defaultbrowser"; Description: "Открыть настройки Windows для выбора браузера по умолчанию / Open Windows settings to choose the default browser"; GroupDescription: "Дополнительно / Additional options:"; Flags: unchecked; Check: not IsPortableMode

[Files]
Source: "..\target\release\LumaBrowser.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "MicrosoftEdgeWebView2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: not IsWebView2Installed

[Dirs]
Name: "{code:GetDataDirectoryForCreate}"; Permissions: users-modify; Flags: uninsneveruninstall; Check: not IsPortableMode

[Icons]
Name: "{group}\LumaBrowser"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: startmenu; Check: not IsPortableMode
Name: "{autodesktop}\LumaBrowser"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon; Check: not IsPortableMode

[Registry]
; Data path selected in the wizard. Per-user installs use HKCU; all-users installs use HKLM.
Root: HKCU; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "DataDirectory"; ValueData: "{code:GetInstalledDataDirectory}"; Flags: uninsdeletevalue; Check: (not IsAdminInstallMode) and (not IsPortableMode)
Root: HKLM; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "DataDirectory"; ValueData: "{code:GetInstalledDataDirectory}"; Flags: uninsdeletevalue; Check: IsAdminInstallMode and (not IsPortableMode)
; Startup is always per-user, including on all-users installations.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "LumaBrowser"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: startup
; Register a browser capability. Windows still requires the user to select it in Settings.
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser"; ValueType: string; ValueName: ""; ValueData: "LumaBrowser"; Flags: uninsdeletekey; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "LumaBrowser"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "LumaBrowser web browser"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "LumaBrowserHTML"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "LumaBrowserHTML"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "LumaBrowserHTML"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "LumaBrowserHTML"; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "LumaBrowser"; ValueData: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; Flags: uninsdeletevalue; Check: not IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser"; ValueType: string; ValueName: ""; ValueData: "LumaBrowser"; Flags: uninsdeletekey; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "LumaBrowser"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "LumaBrowser web browser"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "LumaBrowserHTML"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "LumaBrowserHTML"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "LumaBrowserHTML"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "LumaBrowserHTML"; Check: IsAdminInstallMode and not IsPortableMode
Root: HKLM; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "LumaBrowser"; ValueData: "Software\Clients\StartMenuInternet\LumaBrowser\Capabilities"; Flags: uninsdeletevalue; Check: IsAdminInstallMode and not IsPortableMode

[Run]
Filename: "{tmp}\MicrosoftEdgeWebView2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "Installing Microsoft Edge WebView2 Runtime..."; Flags: runhidden waituntilterminated; Check: not IsWebView2Installed
Filename: "{app}\{#MyAppExeName}"; Description: "Запустить LumaBrowser / Launch LumaBrowser"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent unchecked; Check: not IsPortableMode

[Code]
var
  DataDirPage: TInputDirWizardPage;
  ProfileModePage: TInputOptionWizardPage;
  ExistingInstallPage: TInputOptionWizardPage;
  ExistingInstall: Boolean;
  PreviousDataDirectory: String;
  PreviousInstallDirectory: String;
  AppUninstallKey: String;

function IsRussian: Boolean;
begin
  Result := ActiveLanguage = 'russian';
end;

function Cm(const RussianText, EnglishText: String): String;
begin
  if IsRussian then Result := RussianText else Result := EnglishText;
end;

function IsPortableMode: Boolean;
begin
  Result := (ProfileModePage <> nil) and (ProfileModePage.SelectedValueIndex = 1);
end;

function GetInstalledDataDirectory(Param: String): String;
var
  SelectedPath, CommonPath: String;
begin
  if IsPortableMode then
    Result := ExpandConstant('{app}\Data')
  else if (DataDirPage <> nil) and (DataDirPage.Values[0] <> '') then
  begin
    SelectedPath := RemoveBackslashUnlessRoot(ExpandConstant(DataDirPage.Values[0]));
    CommonPath := RemoveBackslashUnlessRoot(ExpandConstant('{commonappdata}\Jordansky\LumaBrowser'));
    if IsAdminInstallMode and (CompareText(SelectedPath, CommonPath) = 0) then
      Result := '@PROGRAMDATA@\Jordansky\LumaBrowser\@USERNAME@'
    else
      Result := SelectedPath;
  end
  else
    Result := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');
end;

function GetDataDirectoryForCreate(Param: String): String;
begin
  if IsPortableMode then
    Result := ExpandConstant('{app}\Data')
  else if (DataDirPage <> nil) and (DataDirPage.Values[0] <> '') then
    Result := RemoveBackslashUnlessRoot(ExpandConstant(DataDirPage.Values[0]))
  else
    Result := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');
end;

function IsWebView2Installed: Boolean;
var
  Version: String;
  KeyName: String;
begin
  KeyName := 'Software\Microsoft\EdgeUpdate\Clients\{#WebView2RuntimeId}';
  Result := RegQueryStringValue(HKCU, KeyName, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
  if not Result then
  begin
    Result := RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\' + KeyName, 'pv', Version)
      and (Version <> '') and (Version <> '0.0.0.0');
  end;
  if not Result then
    Result := RegQueryStringValue(HKLM, KeyName, 'pv', Version)
      and (Version <> '') and (Version <> '0.0.0.0');
end;

function FindExistingInstallation: Boolean;
var
  UninstallString: String;
  DataDirectory: String;
begin
  AppUninstallKey := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppId}_is1';
  Result := False;

  if RegQueryStringValue(HKLM, AppUninstallKey, 'UninstallString', UninstallString) then
  begin
    RegQueryStringValue(HKLM, AppUninstallKey, 'InstallLocation', PreviousInstallDirectory);
    RegQueryStringValue(HKLM, 'Software\Jordansky\LumaBrowser', 'DataDirectory', PreviousDataDirectory);
    Result := True;
  end;

  if (not Result) and RegQueryStringValue(HKCU, AppUninstallKey, 'UninstallString', UninstallString) then
  begin
    RegQueryStringValue(HKCU, AppUninstallKey, 'InstallLocation', PreviousInstallDirectory);
    RegQueryStringValue(HKCU, 'Software\Jordansky\LumaBrowser', 'DataDirectory', PreviousDataDirectory);
    Result := True;
  end;
end;

procedure InitializeWizard;
var
  ProfileCaption, ProfileDescription, ProfileSubCaption: String;
begin
  ExistingInstall := FindExistingInstallation;

  DataDirPage := CreateInputDirPage(
    wpSelectDir,
    ExpandConstant('{cm:DataPageTitle}'),
    ExpandConstant('{cm:DataPageDescription}'),
    ExpandConstant('{cm:DataPageSubCaption}'),
    False,
    SetupMessage(msgNewFolderName));
  DataDirPage.Add('');
  if PreviousDataDirectory <> '' then
    DataDirPage.Values[0] := PreviousDataDirectory
  else
    DataDirPage.Values[0] := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');

  ProfileCaption := ExpandConstant('{cm:ProfileModeTitle}');
  ProfileDescription := ExpandConstant('{cm:ProfileModeDescription}');
  ProfileSubCaption := ExpandConstant('{cm:ProfileModeSubCaption}');
  ProfileModePage := CreateInputOptionPage(
    DataDirPage.ID,
    ProfileCaption,
    ProfileDescription,
    ProfileSubCaption,
    True,
    False);
  ProfileModePage.Add(ExpandConstant('{cm:ProfileStandard}'));
  ProfileModePage.Add(ExpandConstant('{cm:ProfilePortable}'));
  ProfileModePage.SelectedValueIndex := 0;

  ExistingInstallPage := CreateInputOptionPage(
    ProfileModePage.ID,
    ExpandConstant('{cm:ExistingTitle}'),
    ExpandConstant('{cm:ExistingDescription}'),
    '',
    True,
    False);
  ExistingInstallPage.Add(ExpandConstant('{cm:KeepData}'));
  ExistingInstallPage.Add(ExpandConstant('{cm:CleanData}'));
  ExistingInstallPage.SelectedValueIndex := 0;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = ExistingInstallPage.ID) and (not ExistingInstall);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  FreeBytes, TotalBytes: Int64;
  DirectoryName: String;
begin
  Result := True;

  if CurPageID = DataDirPage.ID then
  begin
    DirectoryName := Trim(DataDirPage.Values[0]);
    if DirectoryName = '' then
    begin
      MsgBox(ExpandConstant('{cm:DataDirectoryRequired}'), mbError, MB_OK);
      Result := False;
      Exit;
    end;
  end;

  if CurPageID = ProfileModePage.ID then
  begin
    if IsPortableMode and IsAdminInstallMode then
    begin
      MsgBox(ExpandConstant('{cm:PortablePerUser}'), mbError, MB_OK);
      Result := False;
      Exit;
    end;
  end;

  if CurPageID = ExistingInstallPage.ID then
  begin
    if ExistingInstallPage.SelectedValueIndex = 1 then
    begin
      if MsgBox(ExpandConstant('{cm:CleanWarning}'), mbConfirmation, MB_YESNO) <> IDYES then
      begin
        Result := False;
        Exit;
      end;
    end;
  end;

  if CurPageID = DataDirPage.ID then
  begin
    if not GetSpaceOnDisk64(ExtractFileDrive(ExpandConstant(DataDirPage.Values[0])), FreeBytes, TotalBytes) then
    begin
      MsgBox(ExpandConstant('{cm:DiskCheckFailed}'), mbError, MB_OK);
      Result := False;
      Exit;
    end;
    if FreeBytes < 104857600 then
    begin
      MsgBox(ExpandConstant('{cm:DiskSpaceLow}'), mbError, MB_OK);
      Result := False;
      Exit;
    end;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  WindowHandle: HWND;
  Attempt: Integer;
begin
  Result := '';
  NeedsRestart := False;

  if CheckForMutexes('LumaBrowserRunning') then
  begin
    if MsgBox(ExpandConstant('{cm:RunningBrowser}'), mbConfirmation, MB_YESNO) <> IDYES then
    begin
      Result := ExpandConstant('{cm:RunningBrowserCloseFailed}');
      Exit;
    end;

    WindowHandle := FindWindowByWindowName('LumaBrowser');
    if WindowHandle <> 0 then
      PostMessage(WindowHandle, $0010, 0, 0);

    for Attempt := 1 to 50 do
    begin
      if not CheckForMutexes('LumaBrowserRunning') then Break;
      Sleep(200);
    end;

    if CheckForMutexes('LumaBrowserRunning') then
      Result := ExpandConstant('{cm:RunningBrowserCloseFailed}');
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  SearchRec: TFindRec;
  DataPath: String;
  PortableText: AnsiString;
  ShellResult: Integer;
begin
  if CurStep = ssInstall then
  begin
    if ExistingInstall and (ExistingInstallPage.SelectedValueIndex = 1) then
    begin
      DataPath := PreviousDataDirectory;
      if (DataPath <> '') and (Pos('lumabrowser', Lowercase(DataPath)) > 0) then
        DelTree(DataPath, True, True, True);
    end;
  end;

  if CurStep = ssPostInstall then
  begin
    if IsPortableMode then
    begin
      PortableText := 'portable profile';
      ForceDirectories(ExpandConstant('{app}\Data'));
      SaveStringToFile(ExpandConstant('{app}\portable.flag'), PortableText, False);

      RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Jordansky\LumaBrowser');
      RegDeleteKeyIncludingSubkeys(HKLM, 'Software\Jordansky\LumaBrowser');
      RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Clients\StartMenuInternet\LumaBrowser');
      RegDeleteKeyIncludingSubkeys(HKLM, 'Software\Clients\StartMenuInternet\LumaBrowser');
      RegDeleteValue(HKCU, 'Software\RegisteredApplications', 'LumaBrowser');
      RegDeleteValue(HKLM, 'Software\RegisteredApplications', 'LumaBrowser');

      RegDeleteKeyIncludingSubkeys(HKCU, AppUninstallKey);
      RegDeleteKeyIncludingSubkeys(HKLM, AppUninstallKey);

      if FindFirst(ExpandConstant('{app}\unins*.exe'), SearchRec) then
      begin
        try
          repeat DeleteFile(ExpandConstant('{app}\' + SearchRec.Name)); until not FindNext(SearchRec);
        finally FindClose(SearchRec); end;
      end;
      if FindFirst(ExpandConstant('{app}\unins*.dat'), SearchRec) then
      begin
        try
          repeat DeleteFile(ExpandConstant('{app}\' + SearchRec.Name)); until not FindNext(SearchRec);
        finally FindClose(SearchRec); end;
      end;

      MsgBox(ExpandConstant('{cm:PostInstallPortable}'), mbInformation, MB_OK);
    end
    else
    begin
      DeleteFile(ExpandConstant('{app}\portable.flag'));
      MsgBox(ExpandConstant('{cm:PostInstallStandard}'), mbInformation, MB_OK);
    end;
  end;

  if (CurStep = ssDone) and IsTaskSelected('defaultbrowser') and (not IsPortableMode) then
    ShellExec('', 'ms-settings:defaultapps', '', '', SW_SHOW, ewNoWait, ShellResult);
end;
