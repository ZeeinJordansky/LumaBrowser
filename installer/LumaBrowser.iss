#define MyAppName "LumaBrowser"
#define MyAppVersion "0.2.0"
#define MyAppPublisher "Jordansky"
#define MyAppURL "https://github.com/ZeeinJordansky/LumaBrowser"
#define MyAppExeName "LumaBrowser.exe"
#define MyAppId "A42A7D33-8EC4-4AF3-9A2D-5B0AE431C3D7"
#define WebView2RuntimeId "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

[Setup]
AppId={{A42A7D33-8EC4-4AF3-9A2D-5B0AE431C3D7}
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
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"; LicenseFile: "EULA.ru.txt"; InfoBeforeFile: "PRIVACY.ru.txt"
Name: "english"; MessagesFile: "compiler:Default.isl"; LicenseFile: "EULA.txt"; InfoBeforeFile: "PRIVACY.txt"

[CustomMessages]
russian.DataPageTitle=Папка пользовательских данных
russian.DataPageDescription=Выберите расположение профиля браузера.
russian.DataPageSubCaption=Здесь будут храниться закладки, история, настройки, cookies, кэш и данные сайтов. При установке для всех пользователей каждому Windows-пользователю создаётся отдельная подпапка.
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
russian.ShortcutsGroup=Ярлыки:
russian.AdditionalGroup=Дополнительные параметры:
russian.StartMenuTask=Добавить папку LumaBrowser в меню «Пуск»
russian.DesktopTask=Создать значок на рабочем столе
russian.StartupTask=Запускать LumaBrowser при входе в Windows
russian.ImportTask=Импортировать закладки и историю при первом запуске
russian.LaunchBrowser=Запустить LumaBrowser
russian.InstallingWebView2=Установка Microsoft Edge WebView2 Runtime...
russian.PostInstallPortable=Портативный режим включён. Все данные браузера будут храниться в папке Data рядом с приложением. Для удаления просто удалите папку приложения.
russian.PostInstallStandard=Профиль сохранён отдельно от файлов браузера. Обычное удаление программы не удаляет закладки и историю. Для закрепления на панели задач запустите LumaBrowser, нажмите правой кнопкой на его значок на панели задач и выберите «Закрепить на панели задач».
english.DataPageTitle=Browser data directory
english.DataPageDescription=Choose where LumaBrowser stores your browser profile.
english.DataPageSubCaption=Bookmarks, history, settings, cookies, cache and website data are stored here. All-users installs create a separate subfolder for each Windows account.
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
english.ShortcutsGroup=Shortcuts:
english.AdditionalGroup=Additional options:
english.StartMenuTask=Add LumaBrowser to Start Menu
english.DesktopTask=Create a desktop shortcut
english.StartupTask=Start LumaBrowser when Windows starts
english.ImportTask=Import bookmarks and history on first launch
english.LaunchBrowser=Launch LumaBrowser
english.InstallingWebView2=Installing Microsoft Edge WebView2 Runtime...
english.PostInstallPortable=Portable mode is enabled. Browser data is stored in the Data folder beside the application. Delete the application folder to remove it.
english.PostInstallStandard=Your profile is stored separately from application files. Uninstalling normally preserves bookmarks and history. To pin the browser, start LumaBrowser, right-click its taskbar icon and choose "Pin to taskbar".

[Tasks]
Name: "startmenu"; Description: "{cm:StartMenuTask}"; GroupDescription: "{cm:ShortcutsGroup}"; Flags: checkedonce; Check: not IsPortableMode
Name: "desktopicon"; Description: "{cm:DesktopTask}"; GroupDescription: "{cm:ShortcutsGroup}"; Flags: unchecked; Check: not IsPortableMode
Name: "startup"; Description: "{cm:StartupTask}"; GroupDescription: "{cm:AdditionalGroup}"; Flags: unchecked; Check: not IsPortableMode
Name: "importdata"; Description: "{cm:ImportTask}"; GroupDescription: "{cm:AdditionalGroup}"; Flags: unchecked

[Files]
Source: "..\target\release\LumaBrowser.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "MicrosoftEdgeWebView2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: not IsWebView2Installed

[Dirs]
Name: "{code:GetDataDirectoryForCreate}"; Permissions: users-modify; Flags: uninsneveruninstall; Check: IsAdminInstallMode and (not IsPortableMode)

[Icons]
Name: "{group}\LumaBrowser"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: startmenu; Check: not IsPortableMode
Name: "{autodesktop}\LumaBrowser"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon; Check: not IsPortableMode

[Registry]
; Data path selected in the wizard. Per-user installs use HKCU; all-users installs use HKLM.
Root: HKCU; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "DataDirectory"; ValueData: "{code:GetInstalledDataDirectory}"; Check: (not IsAdminInstallMode) and (not IsPortableMode)
Root: HKLM; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "DataDirectory"; ValueData: "{code:GetInstalledDataDirectory}"; Check: IsAdminInstallMode and (not IsPortableMode)
Root: HKCU; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "InstallScope"; ValueData: "User"; Check: (not IsAdminInstallMode) and (not IsPortableMode)
Root: HKLM; Subkey: "Software\Jordansky\LumaBrowser"; ValueType: string; ValueName: "InstallScope"; ValueData: "Machine"; Check: IsAdminInstallMode and (not IsPortableMode)
; Startup is always per-user, including on all-users installations.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "LumaBrowser"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: startup
[Run]
Filename: "{tmp}\MicrosoftEdgeWebView2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "{cm:InstallingWebView2}"; Flags: runhidden waituntilterminated; Check: not IsWebView2Installed
Filename: "{app}\{#MyAppExeName}"; Parameters: "{code:GetLaunchParameters}"; Description: "{cm:LaunchBrowser}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent unchecked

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

function GetLaunchParameters(Param: String): String;
begin
  Result := '';
  if IsTaskSelected('importdata') then
    Result := '--import-data';
  if IsPortableMode then
  begin
    if Result <> '' then Result := Result + ' ';
    Result := Result + '--portable';
  end;
end;

function GetInstalledDataDirectory(Param: String): String;
var
  SelectedPath, ProgramDataPath: String;
begin
  if IsPortableMode then
    Result := ExpandConstant('{app}\Data')
  else if (DataDirPage <> nil) and (DataDirPage.Values[0] <> '') then
  begin
    SelectedPath := RemoveBackslashUnlessRoot(ExpandConstant(DataDirPage.Values[0]));
    if IsAdminInstallMode then
    begin
      ProgramDataPath := RemoveBackslashUnlessRoot(ExpandConstant('{commonappdata}'));
      if CompareText(Copy(SelectedPath, 1, Length(ProgramDataPath)), ProgramDataPath) = 0 then
        Result := '@PROGRAMDATA@' + Copy(SelectedPath, Length(ProgramDataPath) + 1, 1024) + '\@USERNAME@'
      else
        Result := SelectedPath + '\@USERNAME@';
    end
    else
      Result := SelectedPath;
  end
  else if IsAdminInstallMode then
    Result := '@LOCALAPPDATA@\Jordansky\LumaBrowser'
  else
    Result := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');
end;

function GetDataDirectoryForCreate(Param: String): String;
begin
  if IsPortableMode then
    Result := ExpandConstant('{app}\Data')
  else if (DataDirPage <> nil) and (DataDirPage.Values[0] <> '') then
    Result := RemoveBackslashUnlessRoot(ExpandConstant(DataDirPage.Values[0]))
  else if IsAdminInstallMode then
    Result := ExpandConstant('{commonappdata}\Jordansky\LumaBrowser')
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
  FoundDataDirectory: Boolean;
begin
  AppUninstallKey := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppId}_is1';
  PreviousDataDirectory := '';
  PreviousInstallDirectory := '';

  FoundDataDirectory := RegQueryStringValue(
    HKCU, 'Software\Jordansky\LumaBrowser', 'DataDirectory', PreviousDataDirectory);

  if FoundDataDirectory then
  begin
    StringChangeEx(PreviousDataDirectory, '@LOCALAPPDATA@', ExpandConstant('{localappdata}'), True);
    StringChangeEx(PreviousDataDirectory, '@USERNAME@', GetUserNameString, True);
  end
  else
  begin
    FoundDataDirectory := RegQueryStringValue(
      HKLM, 'Software\Jordansky\LumaBrowser', 'DataDirectory', PreviousDataDirectory);
    if FoundDataDirectory then
    begin
      StringChangeEx(PreviousDataDirectory, '@PROGRAMDATA@', ExpandConstant('{commonappdata}'), True);
      StringChangeEx(PreviousDataDirectory, '@LOCALAPPDATA@', ExpandConstant('{localappdata}'), True);
      StringChangeEx(PreviousDataDirectory, '@USERNAME@', GetUserNameString, True);
    end;
  end;

  Result := False;
  if RegQueryStringValue(HKLM, AppUninstallKey, 'UninstallString', UninstallString) then
  begin
    RegQueryStringValue(HKLM, AppUninstallKey, 'InstallLocation', PreviousInstallDirectory);
    Result := True;
  end;

  if (not Result) and RegQueryStringValue(HKCU, AppUninstallKey, 'UninstallString', UninstallString) then
  begin
    RegQueryStringValue(HKCU, AppUninstallKey, 'InstallLocation', PreviousInstallDirectory);
    Result := True;
  end;
end;

procedure InitializeWizard;
var
  ProfileCaption, ProfileDescription, ProfileSubCaption, CommonDataPath: String;
begin
  ExistingInstall := FindExistingInstallation;

  ProfileCaption := ExpandConstant('{cm:ProfileModeTitle}');
  ProfileDescription := ExpandConstant('{cm:ProfileModeDescription}');
  ProfileSubCaption := ExpandConstant('{cm:ProfileModeSubCaption}');
  ProfileModePage := CreateInputOptionPage(
    wpSelectDir,
    ProfileCaption,
    ProfileDescription,
    ProfileSubCaption,
    True,
    False);
  ProfileModePage.Add(ExpandConstant('{cm:ProfileStandard}'));
  ProfileModePage.Add(ExpandConstant('{cm:ProfilePortable}'));
  ProfileModePage.SelectedValueIndex := 0;

  DataDirPage := CreateInputDirPage(
    ProfileModePage.ID,
    ExpandConstant('{cm:DataPageTitle}'),
    ExpandConstant('{cm:DataPageDescription}'),
    ExpandConstant('{cm:DataPageSubCaption}'),
    False,
    SetupMessage(msgNewFolderName));
  DataDirPage.Add('');

  CommonDataPath := RemoveBackslashUnlessRoot(
    ExpandConstant('{commonappdata}\Jordansky\LumaBrowser'));

  if PreviousDataDirectory <> '' then
  begin
    if IsAdminInstallMode and
      (CompareText(ExtractFileName(PreviousDataDirectory), GetUserNameString) = 0) then
      DataDirPage.Values[0] := ExtractFileDir(PreviousDataDirectory)
    else
      DataDirPage.Values[0] := PreviousDataDirectory;
  end
  else if IsAdminInstallMode then
    DataDirPage.Values[0] := CommonDataPath
  else
    DataDirPage.Values[0] := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');

  ExistingInstallPage := CreateInputOptionPage(
    DataDirPage.ID,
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
  Result := ((PageID = ExistingInstallPage.ID) and (not ExistingInstall))
    or ((PageID = DataDirPage.ID) and IsPortableMode);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  FreeBytes, TotalBytes: Int64;
  DirectoryName, DataPath, WarningText: String;
begin
  Result := True;

  if (CurPageID = DataDirPage.ID) and (not IsPortableMode) then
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
      DataPath := PreviousDataDirectory;
      if DataPath = '' then
        DataPath := ExpandConstant('{localappdata}\Jordansky\LumaBrowser');
      if IsRussian then
        WarningText := 'Чистая переустановка удалит локальный профиль и все его данные:' + #13#10 + DataPath + #13#10 + 'Продолжить?'
      else
        WarningText := 'Clean reinstall deletes the local browser profile and all its data:' + #13#10 + DataPath + #13#10 + 'Continue?';
      if MsgBox(WarningText, mbConfirmation, MB_YESNO) <> IDYES then
      begin
        Result := False;
        Exit;
      end;
    end;
  end;

  if (CurPageID = DataDirPage.ID) and (not IsPortableMode) then
  begin
    if not GetSpaceOnDisk64(ExpandConstant(DataDirPage.Values[0]), FreeBytes, TotalBytes) then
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


function IsSafeDataDeletionPath(const Path: String): Boolean;
var
  NormalizedPath: String;
begin
  NormalizedPath := RemoveBackslashUnlessRoot(Trim(Path));
  Result := (Length(NormalizedPath) > 3)
    and (CompareText(NormalizedPath, ExpandConstant('{windir}')) <> 0)
    and (CompareText(NormalizedPath, ExpandConstant('{localappdata}')) <> 0)
    and (CompareText(NormalizedPath, ExpandConstant('{appdata}')) <> 0)
    and (CompareText(NormalizedPath, ExpandConstant('{commonappdata}')) <> 0)
    and (CompareText(NormalizedPath, ExpandConstant('{userprofile}')) <> 0)
    and (CompareText(NormalizedPath, ExpandConstant('{autopf}')) <> 0);
end;

procedure ClearBrowserProfile(const Path: String);
begin
  if not IsSafeDataDeletionPath(Path) then
    Exit;

  DeleteFile(Path + '\browser-data.json');
  DeleteFile(Path + '\browser-data.json.bak');
  DelTree(Path + '\WebView', True, True, True);
  DelTree(Path + '\Extensions', True, True, True);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  SearchRec: TFindRec;
  DataPath: String;
  PortableText: AnsiString;
begin
  if CurStep = ssInstall then
  begin
    if ExistingInstall and (ExistingInstallPage.SelectedValueIndex = 1) then
    begin
      DataPath := PreviousDataDirectory;
      ClearBrowserProfile(DataPath);
    end;
  end;

  if CurStep = ssPostInstall then
  begin
    if ExistingInstall and (ExistingInstallPage.SelectedValueIndex = 0)
      and (PreviousDataDirectory <> '') then
    begin
      if IsPortableMode then
        SaveStringToFile(
          ExpandConstant('{app}\portable-migrate-from.flag'),
          UTF8Encode(PreviousDataDirectory),
          False)
      else if CompareText(PreviousDataDirectory, GetInstalledDataDirectory('')) <> 0 then
        SaveStringToFile(
          ExpandConstant('{app}\profile-migrate-from.flag'),
          UTF8Encode(PreviousDataDirectory),
          False);
    end;

    if IsTaskSelected('importdata') then
      SaveStringToFile(ExpandConstant('{app}\import-data.flag'), 'import on first launch', False);

    if IsPortableMode then
    begin
      PortableText := 'portable profile';
      ForceDirectories(ExpandConstant('{app}\Data'));
      SaveStringToFile(ExpandConstant('{app}\portable.flag'), PortableText, False);

      RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'LumaBrowser');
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

end;


procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(
      HKCU,
      'Software\Microsoft\Windows\CurrentVersion\Run',
      'LumaBrowser');
end;
