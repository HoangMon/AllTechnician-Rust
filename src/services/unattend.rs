//! Sinh file `autounattend.xml` chuẩn cho 3 nhánh Windows:
//! - Windows 7 (`specialize` + `oobeSystem`)
//! - Windows 8 / 8.1 (`EnableFirstLogonAnimation=0` + `HideOnlineAccountScreens`)
//! - Windows 10 / 11 (`BypassTPMCheck`, `PreventDeviceEncryption=1`, `BypassNRO=1`, tránh treo `OobeZdp`)

use crate::models::ReinstallPlan;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn generate_autounattend_xml(plan: &ReinstallPlan) -> String {
    if plan.is_windows7() {
        generate_win7(plan)
    } else if plan.is_windows8_or_81() {
        generate_win8(plan)
    } else {
        generate_win10_11(plan)
    }
}

fn build_user_and_autologon(plan: &ReinstallPlan) -> String {
    if !plan.create_local_account {
        return String::new();
    }
    let user = if plan.local_username.trim().is_empty() {
        "Admin"
    } else {
        plan.local_username.trim()
    };
    let u = xml_escape(user);
    let p = xml_escape(&plan.local_password);

    format!(
        r#"      <UserAccounts>
        <LocalAccounts>
          <LocalAccount wcm:action="add">
            <Password>
              <Value>{p}</Value>
              <PlainText>true</PlainText>
            </Password>
            <DisplayName>{u}</DisplayName>
            <Name>{u}</Name>
            <Group>Administrators</Group>
          </LocalAccount>
        </LocalAccounts>
      </UserAccounts>
      <AutoLogon>
        <Password>
          <Value>{p}</Value>
          <PlainText>true</PlainText>
        </Password>
        <Enabled>true</Enabled>
        <LogonCount>1</LogonCount>
        <Username>{u}</Username>
      </AutoLogon>"#
    )
}

fn has_post_install(plan: &ReinstallPlan) -> bool {
    plan.apply_optimizer_on_first_logon
        || plan.install_softwares_on_first_logon
        || plan.auto_cleanup_bfos_after_install
        || !plan.post_install_language_code.trim().is_empty()
}

fn build_first_logon_commands(plan: &ReinstallPlan) -> String {
    if !has_post_install(plan) {
        return String::new();
    }
    r#"      <FirstLogonCommands>
        <SynchronousCommand wcm:action="add">
          <Order>1</Order>
          <Description>AllTechnician Post-Install Trigger</Description>
          <CommandLine>cmd.exe /c start "" /min C:\Windows\Setup\Scripts\AutoWin_FirstLogon.cmd</CommandLine>
          <RequiresUserInput>false</RequiresUserInput>
        </SynchronousCommand>
      </FirstLogonCommands>"#
        .to_string()
}

fn generate_win7(plan: &ReinstallPlan) -> String {
    let arch = plan.unattend_architecture();
    let comp = xml_escape(if plan.computer_name.trim().is_empty() {
        "ALLTECH-PC"
    } else {
        plan.computer_name.trim()
    });
    let tz = xml_escape(&plan.time_zone);
    let users = build_user_and_autologon(plan);
    let first_logon = build_first_logon_commands(plan);

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <ComputerName>{comp}</ComputerName>
      <TimeZone>{tz}</TimeZone>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <InputLocale>0409:00000409</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <NetworkLocation>Home</NetworkLocation>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
{users}
{first_logon}
    </component>
  </settings>
</unattend>
"#
    )
}

fn generate_win8(plan: &ReinstallPlan) -> String {
    let arch = plan.unattend_architecture();
    let comp = xml_escape(if plan.computer_name.trim().is_empty() {
        "ALLTECH-PC"
    } else {
        plan.computer_name.trim()
    });
    let tz = xml_escape(&plan.time_zone);
    let users = build_user_and_autologon(plan);
    let first_logon = build_first_logon_commands(plan);
    let hide_local = if plan.create_local_account {
        "        <HideLocalAccountScreen>true</HideLocalAccountScreen>\n"
    } else {
        ""
    };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <ComputerName>{comp}</ComputerName>
      <TimeZone>{tz}</TimeZone>
    </component>
    <component name="Microsoft-Windows-Deployment" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add">
          <Order>1</Order>
          <Path>reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System /v EnableFirstLogonAnimation /t REG_DWORD /d 0 /f</Path>
        </RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add">
          <Order>2</Order>
          <Path>reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce /v AllTechAutoWinFirstLogon /t REG_SZ /d "cmd.exe /c start \"\" /min C:\Windows\Setup\Scripts\AutoWin_FirstLogon.cmd" /f</Path>
        </RunSynchronousCommand>
      </RunSynchronous>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <InputLocale>0409:00000409</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
{hide_local}        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
{users}
{first_logon}
    </component>
  </settings>
</unattend>
"#
    )
}

fn generate_win10_11(plan: &ReinstallPlan) -> String {
    let arch = plan.unattend_architecture();
    let comp = xml_escape(if plan.computer_name.trim().is_empty() {
        "ALLTECH-PC"
    } else {
        plan.computer_name.trim()
    });
    let tz = xml_escape(&plan.time_zone);
    let users = build_user_and_autologon(plan);
    let first_logon = build_first_logon_commands(plan);

    let mut pe_cmds = String::new();
    if plan.bypass_win11_requirements {
        pe_cmds = r#"      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add"><Order>1</Order><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassTPMCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add"><Order>2</Order><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassSecureBootCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add"><Order>3</Order><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassRAMCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add"><Order>4</Order><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassStorageCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add"><Order>5</Order><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassCPUCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
      </RunSynchronous>"#.to_string();
    }

    let mut spec_cmds = Vec::new();
    let mut order = 1;
    let mut push_cmd = |cmd: &str| {
        spec_cmds.push(format!(
            r#"        <RunSynchronousCommand wcm:action="add"><Order>{}</Order><Path>{}</Path></RunSynchronousCommand>"#,
            order,
            xml_escape(cmd)
        ));
        order += 1;
    };

    if plan.bypass_win11_requirements {
        push_cmd(r"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassTPMCheck /t REG_DWORD /d 1 /f");
        push_cmd(r"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassSecureBootCheck /t REG_DWORD /d 1 /f");
        push_cmd(r"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassRAMCheck /t REG_DWORD /d 1 /f");
        push_cmd(r"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassCPUCheck /t REG_DWORD /d 1 /f");
        push_cmd(r"reg add HKLM\SYSTEM\Setup\MoSetup /v AllowUpgradesWithUnsupportedTPMOrCPU /t REG_DWORD /d 1 /f");
    }
    // Ngăn Win 11 24H2 tự mã hóa BitLocker Device Encryption
    push_cmd(r"reg add HKLM\SYSTEM\CurrentControlSet\Control\BitLocker /v PreventDeviceEncryption /t REG_DWORD /d 1 /f");
    push_cmd(r"reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System /v EnableFirstLogonAnimation /t REG_DWORD /d 0 /f");
    push_cmd(r"reg add HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon /v EnableFirstLogonAnimation /t REG_DWORD /d 0 /f");
    push_cmd(r"reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE /v DisableOOBEConnection /t REG_DWORD /d 1 /f");

    if plan.create_local_account {
        push_cmd(r"reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE /v BypassNRO /t REG_DWORD /d 1 /f");
    }
    if has_post_install(plan) {
        // Tránh treo OobeZdp 10 phút lúc OOBE; sẽ bật lại ngay trong AutoWin_PostInstall.ps1
        push_cmd(r"reg add HKLM\SYSTEM\CurrentControlSet\Services\wuauserv /v Start /t REG_DWORD /d 4 /f");
        push_cmd(r"reg add HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate /v DoNotConnectToWindowsUpdateInternetLocations /t REG_DWORD /d 1 /f");
        push_cmd(r#"reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce /v AllTechAutoWinFirstLogon /t REG_SZ /d "cmd.exe /c start \"\" /min C:\Windows\Setup\Scripts\AutoWin_FirstLogon.cmd" /f"#);
        push_cmd(r#"schtasks /Create /TN "AllTechAutoWinPostInstall" /XML "C:\Windows\Setup\Scripts\AutoWin_PostInstallTask.xml" /F"#);
    }

    let spec_block = spec_cmds.join("\n");
    let hide_local = if plan.create_local_account {
        "        <HideLocalAccountScreen>true</HideLocalAccountScreen>\n"
    } else {
        ""
    };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
  <settings pass="windowsPE">
    <component name="Microsoft-Windows-International-Core-WinPE" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <SetupUILanguage>
        <UILanguage>en-US</UILanguage>
      </SetupUILanguage>
      <InputLocale>0409:00000409</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <UserData>
        <AcceptEula>true</AcceptEula>
      </UserData>
{pe_cmds}
    </component>
  </settings>
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <ComputerName>{comp}</ComputerName>
      <TimeZone>{tz}</TimeZone>
    </component>
    <component name="Microsoft-Windows-Deployment" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <RunSynchronous>
{spec_block}
      </RunSynchronous>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <InputLocale>0409:00000409</InputLocale>
      <SystemLocale>en-US</SystemLocale>
      <UILanguage>en-US</UILanguage>
      <UserLocale>en-US</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
{hide_local}        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
{users}
{first_logon}
    </component>
  </settings>
</unattend>
"#
    )
}
