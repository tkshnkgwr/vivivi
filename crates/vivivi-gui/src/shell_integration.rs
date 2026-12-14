//! Windows エクスプローラー連携（右クリック「Vivivi で開く」＆「送る (SendTo)」）モジュール。
//!
//! 管理者権限（UAC）を必要とせず、ユーザー領域（`HKCU\Software\Classes` および
//! `%APPDATA%\Microsoft\Windows\SendTo`）に対して登録・解除を行います。

/// エクスプローラー連携の現在の有効/無効状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShellIntegrationState {
    /// ファイル右クリックメニューに「Vivivi で開く」を表示するか（テキスト系 + 主要拡張子ハイブリッド）
    pub open_file_context_menu: bool,
    /// フォルダ右クリックメニューに「Vivivi で開く」を表示するか
    pub open_folder_context_menu: bool,
    /// 「送る (SendTo)」メニューに Vivivi を追加するか
    pub send_to_menu: bool,
}

/// 現在の OS でエクスプローラー連携機能がサポートされているかを返します。
pub fn is_supported() -> bool {
    cfg!(target_os = "windows")
}

/// ハイブリッド方式で個別登録する主要テキスト・開発系拡張子一覧。
pub const HYBRID_FILE_EXTENSIONS: &[&str] = &[
    ".rs", ".md", ".toml", ".yaml", ".yml", ".json", ".py", ".js", ".ts", ".tsx", ".jsx", ".html",
    ".css", ".csv", ".tsv", ".sql", ".sh", ".ps1", ".bat", ".cmd", ".c", ".h", ".cpp", ".hpp",
    ".java", ".go", ".rb", ".xml", ".ini", ".conf", ".cfg", ".log", ".env", ".txt",
];

#[cfg(target_os = "windows")]
mod imp {
    use super::{HYBRID_FILE_EXTENSIONS, ShellIntegrationState};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    const MENU_KEY_NAME: &str = "OpenWithVivivi";
    const MENU_LABEL: &str = "Vivivi で開く";
    const APP_EXE_KEY: &str = "vivivi-gui.exe";
    const APP_FRIENDLY_NAME: &str = "Vivivi";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn open_with_list_subkeys() -> Vec<String> {
        let mut keys = Vec::with_capacity(1 + HYBRID_FILE_EXTENSIONS.len());
        keys.push(format!(
            "Software\\Classes\\SystemFileAssociations\\text\\OpenWithList\\{APP_EXE_KEY}"
        ));
        for ext in HYBRID_FILE_EXTENSIONS {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\{ext}\\OpenWithList\\{APP_EXE_KEY}"
            ));
        }
        keys
    }

    fn register_open_with_application(hkcu: &RegKey, exe_path: &Path) -> Result<(), String> {
        let app_subkey = format!("Software\\Classes\\Applications\\{APP_EXE_KEY}");
        let (app_key, _) = hkcu
            .create_subkey(&app_subkey)
            .map_err(|e| format!("Applications レジストリ作成失敗: {e}"))?;
        let exe_str = exe_path.to_string_lossy();
        app_key
            .set_value("FriendlyAppName", &APP_FRIENDLY_NAME)
            .map_err(|e| format!("FriendlyAppName 設定失敗: {e}"))?;

        let (icon_key, _) = app_key
            .create_subkey("DefaultIcon")
            .map_err(|e| format!("DefaultIcon 作成失敗: {e}"))?;
        icon_key
            .set_value("", &format!("\"{exe_str}\",0"))
            .map_err(|e| format!("DefaultIcon 設定失敗: {e}"))?;

        let (cmd_key, _) = app_key
            .create_subkey("shell\\open\\command")
            .map_err(|e| format!("Applications command 作成失敗: {e}"))?;
        cmd_key
            .set_value("", &format!("\"{exe_str}\" \"%1\""))
            .map_err(|e| format!("Applications command 設定失敗: {e}"))?;

        let (types_key, _) = app_key
            .create_subkey("SupportedTypes")
            .map_err(|e| format!("SupportedTypes 作成失敗: {e}"))?;
        for ext in HYBRID_FILE_EXTENSIONS {
            types_key
                .set_value(ext, &"")
                .map_err(|e| format!("SupportedTypes 設定失敗 ({ext}): {e}"))?;
        }

        for subkey in open_with_list_subkeys() {
            hkcu.create_subkey(&subkey)
                .map_err(|e| format!("OpenWithList 作成失敗 ({subkey}): {e}"))?;
        }
        Ok(())
    }

    fn unregister_open_with_application(hkcu: &RegKey) -> Result<(), String> {
        let app_subkey = format!("Software\\Classes\\Applications\\{APP_EXE_KEY}");
        delete_shell_key_if_exists(hkcu, &app_subkey)?;
        for subkey in open_with_list_subkeys() {
            delete_shell_key_if_exists(hkcu, &subkey)?;
        }
        Ok(())
    }

    fn file_context_menu_subkeys() -> Vec<String> {
        let mut keys = Vec::with_capacity(1 + HYBRID_FILE_EXTENSIONS.len());
        keys.push(format!(
            "Software\\Classes\\SystemFileAssociations\\text\\shell\\{MENU_KEY_NAME}"
        ));
        for ext in HYBRID_FILE_EXTENSIONS {
            keys.push(format!(
                "Software\\Classes\\SystemFileAssociations\\{ext}\\shell\\{MENU_KEY_NAME}"
            ));
        }
        keys
    }

    fn folder_context_menu_subkeys() -> [String; 2] {
        [
            format!("Software\\Classes\\Directory\\shell\\{MENU_KEY_NAME}"),
            format!("Software\\Classes\\Directory\\Background\\shell\\{MENU_KEY_NAME}"),
        ]
    }

    fn send_to_shortcut_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("SendTo")
                .join("Vivivi.lnk"),
        )
    }

    fn register_shell_key(
        hkcu: &RegKey,
        subkey: &str,
        exe_path: &Path,
        arg_placeholder: &str,
    ) -> Result<(), String> {
        let (key, _) = hkcu
            .create_subkey(subkey)
            .map_err(|e| format!("レジストリ作成失敗 ({subkey}): {e}"))?;
        let exe_str = exe_path.to_string_lossy();
        key.set_value("", &MENU_LABEL)
            .map_err(|e| format!("メニュー名設定失敗 ({subkey}): {e}"))?;
        key.set_value("Icon", &format!("\"{exe_str}\",0"))
            .map_err(|e| format!("アイコン設定失敗 ({subkey}): {e}"))?;

        let (cmd_key, _) = key
            .create_subkey("command")
            .map_err(|e| format!("commandキー作成失敗 ({subkey}): {e}"))?;
        cmd_key
            .set_value("", &format!("\"{exe_str}\" \"{arg_placeholder}\""))
            .map_err(|e| format!("コマンド設定失敗 ({subkey}): {e}"))?;
        Ok(())
    }

    fn delete_shell_key_if_exists(hkcu: &RegKey, subkey: &str) -> Result<(), String> {
        match hkcu.delete_subkey_all(subkey) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("レジストリ削除失敗 ({subkey}): {e}")),
        }
    }

    fn create_sendto_shortcut(lnk_path: &Path, exe_path: &Path) -> Result<(), String> {
        if let Some(parent) = lnk_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("SendTo ディレクトリ作成失敗: {e}"))?;
        }
        let lnk_escaped = lnk_path.to_string_lossy().replace('\'', "''");
        let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$ws = New-Object -ComObject WScript.Shell; \
             $sc = $ws.CreateShortcut('{lnk_escaped}'); \
             $sc.TargetPath = '{exe_escaped}'; \
             $sc.IconLocation = '{exe_escaped},0'; \
             $sc.Save()"
        );
        let status = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("SendTo ショートカット作成コマンド起動失敗: {e}"))?;
        if !status.success() {
            return Err(format!(
                "SendTo ショートカット作成に失敗しました (exit={status})"
            ));
        }
        Ok(())
    }

    /// Windows レジストリおよび SendTo フォルダから現在の連携状態を読み取ります。
    pub(super) fn detect_current_state() -> ShellIntegrationState {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let file_key =
            format!("Software\\Classes\\SystemFileAssociations\\text\\shell\\{MENU_KEY_NAME}");
        let folder_key = format!("Software\\Classes\\Directory\\shell\\{MENU_KEY_NAME}");

        ShellIntegrationState {
            open_file_context_menu: hkcu.open_subkey(&file_key).is_ok(),
            open_folder_context_menu: hkcu.open_subkey(&folder_key).is_ok(),
            send_to_menu: send_to_shortcut_path().is_some_and(|p| p.exists()),
        }
    }

    /// 指定された連携状態を Windows レジストリおよび SendTo フォルダへ反映します。
    pub(super) fn apply_state(state: &ShellIntegrationState) -> Result<(), String> {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("実行ファイルパスの取得に失敗しました: {e}"))?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        // 1. ファイル右クリックメニュー（テキスト系 + 主要拡張子ハイブリッド）＆「プログラムから開く」
        for subkey in file_context_menu_subkeys() {
            if state.open_file_context_menu {
                register_shell_key(&hkcu, &subkey, &exe_path, "%1")?;
            } else {
                delete_shell_key_if_exists(&hkcu, &subkey)?;
            }
        }
        if state.open_file_context_menu {
            register_open_with_application(&hkcu, &exe_path)?;
        } else {
            unregister_open_with_application(&hkcu)?;
        }

        // 2. フォルダ右クリックメニュー（フォルダ本体 + フォルダ背景）
        let [dir_key, bg_key] = folder_context_menu_subkeys();
        if state.open_folder_context_menu {
            register_shell_key(&hkcu, &dir_key, &exe_path, "%1")?;
            register_shell_key(&hkcu, &bg_key, &exe_path, "%V")?;
        } else {
            delete_shell_key_if_exists(&hkcu, &dir_key)?;
            delete_shell_key_if_exists(&hkcu, &bg_key)?;
        }

        // 3. 「送る (SendTo)」メニュー
        if let Some(lnk_path) = send_to_shortcut_path() {
            if state.send_to_menu {
                create_sendto_shortcut(&lnk_path, &exe_path)?;
            } else if lnk_path.exists() {
                std::fs::remove_file(&lnk_path)
                    .map_err(|e| format!("SendTo ショートカット削除失敗: {e}"))?;
            }
        }

        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::ShellIntegrationState;

    /// 非 Windows 環境向けのフォールバック実装（常にすべて無効を返します）。
    pub(super) fn detect_current_state() -> ShellIntegrationState {
        ShellIntegrationState::default()
    }

    /// 非 Windows 環境向けのフォールバック実装（何もしません）。
    pub(super) fn apply_state(_state: &ShellIntegrationState) -> Result<(), String> {
        Ok(())
    }
}

/// OS 側の実状態（レジストリキーおよび SendTo ショートカットの有無）を読み取ります。
pub fn detect_current_state() -> ShellIntegrationState {
    imp::detect_current_state()
}

/// 指定されたエクスプローラー連携状態を OS へ反映します。
pub fn apply_state(state: &ShellIntegrationState) -> Result<(), String> {
    imp::apply_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hybrid_extensions_contain_core_formats() {
        assert!(HYBRID_FILE_EXTENSIONS.contains(&".rs"));
        assert!(HYBRID_FILE_EXTENSIONS.contains(&".md"));
        assert!(HYBRID_FILE_EXTENSIONS.contains(&".toml"));
        assert!(HYBRID_FILE_EXTENSIONS.contains(&".txt"));
        assert!(HYBRID_FILE_EXTENSIONS.iter().all(|e| e.starts_with('.')));
    }
}
