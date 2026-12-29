//! 設定ファイル (`config.toml`) の各カテゴリ構造体・列挙型・既定値ヘルパー定義モジュール。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub(super) fn default_version() -> String {
    "1.0".to_string()
}
fn default_true() -> bool {
    true
}
fn default_encoding() -> String {
    "utf-8".to_string()
}
fn default_fileformat() -> String {
    "unix".to_string()
}
fn default_clipboard() -> String {
    "unnamedplus".to_string()
}
fn default_theme() -> String {
    "tokyo-night".to_string()
}
fn default_font_family() -> String {
    "PlemolJP Console NF".to_string()
}
fn default_font_size() -> f32 {
    15.0
}
fn default_line_height_multiplier() -> f32 {
    1.35
}
fn default_minimap_width() -> f32 {
    90.0
}
fn default_cursor_corner_radius() -> f32 {
    0.0
}
fn default_zenkaku() -> String {
    "　".to_string()
}
fn default_space_char() -> char {
    '·'
}
fn default_tab_string() -> String {
    "▸---".to_string()
}
fn default_eol_char() -> char {
    '$'
}
fn default_tab_width() -> usize {
    4
}
fn default_difflog_generations() -> usize {
    50
}
fn default_outline_width() -> usize {
    30
}
fn default_preset() -> String {
    "vi".to_string()
}
fn default_update_interval_hours() -> u64 {
    24
}
fn default_menu_language() -> String {
    "ja".to_string()
}
fn default_grep_exclude_patterns() -> Vec<String> {
    vec![
        "target".to_string(),
        "node_modules".to_string(),
        "build".to_string(),
        "dist".to_string(),
    ]
}

/// GUI エディタのカーソル表示形状設定。
///
/// デフォルトの [`CursorShape::Auto`] では Vi モードに応じて形状が切り替わり、
/// 明示指定時はモードに関わらず指定された形状で描画されます。
///
/// # Examples
/// ```
/// use vivivi_app::config::CursorShape;
///
/// assert_eq!(CursorShape::parse("beam"), Some(CursorShape::Beam));
/// assert_eq!(CursorShape::parse("box"), Some(CursorShape::Block));
/// assert_eq!(CursorShape::Auto.as_str(), "auto");
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum CursorShape {
    /// モード連動（Normal=ブロック, Insert=縦線, Replace=下線）
    #[default]
    Auto,
    /// 常にブロック（矩形）
    Block,
    /// 常に縦線（Iビーム）
    Beam,
    /// 常に下線（アンダースコア）
    Underline,
}

impl CursorShape {
    /// 文字列からカーソル形状をパースします（大文字小文字無視・エイリアス対応）。
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" | "mode" => Some(Self::Auto),
            "block" | "box" => Some(Self::Block),
            "beam" | "bar" | "line" | "ibeam" | "vertical" => Some(Self::Beam),
            "underline" | "under" | "underscore" => Some(Self::Underline),
            _ => None,
        }
    }

    /// 設定・表示用の識別子文字列を返します。
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Block => "block",
            Self::Beam => "beam",
            Self::Underline => "underline",
        }
    }

    /// 日本語UI表示用のラベルを返します（後方互換・`label_for(true)` のエイリアス）。
    pub fn label(&self) -> &'static str {
        self.label_for(true)
    }

    /// 言語フラグに応じた UI 表示用ラベルを返します。
    pub fn label_for(&self, is_ja: bool) -> &'static str {
        match (is_ja, self) {
            (true, Self::Auto) => "自動（モード連動）",
            (true, Self::Block) => "ブロック",
            (true, Self::Beam) => "縦線",
            (true, Self::Underline) => "下線",
            (false, Self::Auto) => "Auto (By Mode)",
            (false, Self::Block) => "Block",
            (false, Self::Beam) => "Beam",
            (false, Self::Underline) => "Underline",
        }
    }
}

/// 1. 一般設定 (General)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneralConfig {
    /// デフォルト文字エンコーディング ("utf-8", "sjis", "euc-jp")
    #[serde(default = "default_encoding")]
    pub default_encoding: String,
    /// 新規作成時のデフォルト改行形式 ("unix" または "dos")
    #[serde(default = "default_fileformat")]
    pub default_fileformat: String,
    /// クリップボード同期設定 ("none", "unnamed", "unnamedplus")
    #[serde(default = "default_clipboard")]
    pub clipboard: String,
    /// 異常終了時の自動スワップ保存
    #[serde(default = "default_true")]
    pub crash_recovery: bool,
    /// 起動時の自動更新確認
    #[serde(default = "default_true")]
    pub check_update: bool,
    /// 自動更新チェック間隔（時間単位、0 で毎回確認、既定 24 時間）
    #[serde(default = "default_update_interval_hours")]
    pub update_check_interval_hours: u64,
    /// プレリリース版（alpha / beta / rc）も更新対象に含めるか
    #[serde(default)]
    pub update_prerelease: bool,
    /// 自動通知をスキップするバージョン（例: "1.4.0"）
    #[serde(default)]
    pub skipped_update_version: Option<String>,
    /// GUI メニューの表示言語 ("ja" または "en"、既定 "ja")
    #[serde(default = "default_menu_language")]
    pub menu_language: String,
    /// 前回終了時のワークスペース／セッション（タブ・分割・カーソル・ツリー展開）を復元するか
    #[serde(default = "default_true")]
    pub restore_session: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            default_encoding: default_encoding(),
            default_fileformat: default_fileformat(),
            clipboard: default_clipboard(),
            crash_recovery: true,
            check_update: true,
            update_check_interval_hours: default_update_interval_hours(),
            update_prerelease: false,
            skipped_update_version: None,
            menu_language: default_menu_language(),
            restore_session: true,
        }
    }
}

/// GUI サイドバー・タブバーのファイルアイコンテーマ種別（全 9 パターン）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconTheme {
    /// 現行の標準絵文字アイコン（互換デフォルト）
    #[default]
    Emoji,
    /// Catppuccin Icons 風（パステル調・丸み・ダーク映え）
    Catppuccin,
    /// Tabler Icons 風（柔らか丸角線画・統一ライン）
    Tabler,
    /// Phosphor Duotone 風（2トーン半透明塗り・モダン）
    Phosphor,
    /// Lucide 風（モノクロ統一線画・Zed 標準風）
    Lucide,
    /// Material Icon Theme 風（鮮やか塗り潰し・高視認性）
    Material,
    /// Seti UI 風（VS Code 初期風シンプル＆シャープ）
    Seti,
    /// Symbols 風（幾何学フラット塗り・モダン）
    Symbols,
    /// VSCode Icons 風（王道 IDE・はっきり発色）
    Vscode,
}

impl IconTheme {
    /// 設定 UI のドロップダウン表示順（全 9 テーマ）。
    pub const ALL: [Self; 9] = [
        Self::Emoji,
        Self::Catppuccin,
        Self::Tabler,
        Self::Phosphor,
        Self::Lucide,
        Self::Material,
        Self::Seti,
        Self::Symbols,
        Self::Vscode,
    ];

    /// 設定ダイアログ用の表示名を返します（後方互換・`label_for(true)` のエイリアス）。
    pub fn label(self) -> &'static str {
        self.label_for(true)
    }

    /// 言語フラグに応じたアイコンテーマ表示名を返します。
    pub fn label_for(self, is_ja: bool) -> &'static str {
        match (is_ja, self) {
            (true, Self::Emoji) => "Emoji（標準絵文字）",
            (true, Self::Catppuccin) => "Catppuccin（パステル調）",
            (true, Self::Tabler) => "Tabler（丸角線画）",
            (true, Self::Phosphor) => "Phosphor（2トーン）",
            (true, Self::Lucide) => "Lucide（モノクロ線画）",
            (true, Self::Material) => "Material（鮮やか塗り）",
            (true, Self::Seti) => "Seti UI（シンプルシャープ）",
            (true, Self::Symbols) => "Symbols（幾何学フラット）",
            (true, Self::Vscode) => "VSCode（王道 IDE 風）",
            (false, Self::Emoji) => "Emoji (Standard)",
            (false, Self::Catppuccin) => "Catppuccin (Pastel)",
            (false, Self::Tabler) => "Tabler (Rounded Line)",
            (false, Self::Phosphor) => "Phosphor (Duotone)",
            (false, Self::Lucide) => "Lucide (Monochrome)",
            (false, Self::Material) => "Material (Vibrant)",
            (false, Self::Seti) => "Seti UI (Sharp)",
            (false, Self::Symbols) => "Symbols (Geometric)",
            (false, Self::Vscode) => "VSCode (Classic IDE)",
        }
    }
}

/// GUI 固有の外観設定
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppearanceGuiConfig {
    /// 優先フォントファミリ名
    #[serde(default = "default_font_family")]
    pub font_family: String,
    /// フォントサイズ (pt)
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    /// 行の高さ倍率
    #[serde(default = "default_line_height_multiplier")]
    pub line_height_multiplier: f32,
    /// ミニマップを表示するか
    #[serde(default = "default_true")]
    pub show_minimap: bool,
    /// ミニマップ幅 (px)
    #[serde(default = "default_minimap_width")]
    pub minimap_width: f32,
    /// 文字削除時の物理重力落下演出 (OpenViVi)
    #[serde(default = "default_true")]
    pub enable_gravity_drop: bool,
    /// アイドル時CPU 0%省電力制御
    #[serde(default = "default_true")]
    pub reactive_idle_sleep: bool,
    /// カーソル表示形状 ("auto", "block", "beam", "underline")
    #[serde(default)]
    pub cursor_shape: CursorShape,
    /// カーソルの角丸半径 (px: 0.0 で直角)
    #[serde(default = "default_cursor_corner_radius")]
    pub cursor_corner_radius: f32,
    /// Insert モード復帰時に前回の IME ON/OFF 状態を自動復元するか (Esc 時は常に IME OFF)
    #[serde(default = "default_true")]
    pub ime_auto_restore: bool,
    /// GUI 起動時に OnePointTips（操作ヒント）ダイアログを表示するか
    #[serde(default)]
    pub show_tips_on_startup: bool,
    /// サイドバー・タブバーのファイルアイコンテーマ（全 9 パターン）
    #[serde(default)]
    pub icon_theme: IconTheme,
    /// ファイルツリーのフォルダに配下の再帰ファイル数を表示するか
    #[serde(default = "default_true")]
    pub show_tree_file_count: bool,
}

impl Default for AppearanceGuiConfig {
    fn default() -> Self {
        Self {
            font_family: default_font_family(),
            font_size: default_font_size(),
            line_height_multiplier: default_line_height_multiplier(),
            show_minimap: true,
            minimap_width: default_minimap_width(),
            enable_gravity_drop: true,
            reactive_idle_sleep: true,
            cursor_shape: CursorShape::Auto,
            cursor_corner_radius: default_cursor_corner_radius(),
            ime_auto_restore: true,
            show_tips_on_startup: false,
            icon_theme: IconTheme::Emoji,
            show_tree_file_count: true,
        }
    }
}

/// 2. 表示・外観設定 (Appearance)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppearanceConfig {
    /// アクティブテーマ名 (`themes/<name>.toml`)
    #[serde(default = "default_theme")]
    pub theme: String,
    /// 行番号表示
    #[serde(default = "default_true")]
    pub line_number: bool,
    /// 相対行番号表示
    #[serde(default)]
    pub relative_number: bool,
    /// 右端自動折り返し
    #[serde(default)]
    pub wrap: bool,
    /// 変更行ガター強調 (未保存:黄 / 保存済み:緑)
    #[serde(default = "default_true")]
    pub gutter_markers: bool,
    /// エディタ上部桁ルーラー表示 (`----+----1----+----2...`)
    #[serde(default = "default_true")]
    pub ruler: bool,
    /// GUI 固有設定
    #[serde(default)]
    pub gui: AppearanceGuiConfig,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            line_number: true,
            relative_number: false,
            wrap: false,
            gutter_markers: true,
            ruler: true,
            gui: AppearanceGuiConfig::default(),
        }
    }
}

/// 3. 不可視文字・空白設定 (Invisibles)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvisiblesConfig {
    /// 不可視文字表示有効フラグ
    #[serde(default)]
    pub enabled: bool,
    /// 全角スペース表示記号（デフォルト: "　"、幅2マス背景強調）
    #[serde(default = "default_zenkaku")]
    pub zenkaku_space: String,
    /// 半角スペース表示記号
    #[serde(default = "default_space_char")]
    pub space: char,
    /// タブ文字表示記号
    #[serde(default = "default_tab_string")]
    pub tab: String,
    /// 改行記号
    #[serde(default = "default_eol_char")]
    pub eol: char,
}

impl Default for InvisiblesConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            zenkaku_space: default_zenkaku(),
            space: default_space_char(),
            tab: default_tab_string(),
            eol: default_eol_char(),
        }
    }
}

/// 旧名互換エイリアス
pub type InvisibleConfig = InvisiblesConfig;

/// 4. 入力・編集支援設定 (Editing & Assists)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EditingConfig {
    /// タブ幅 (半角スペース換算)
    #[serde(default = "default_tab_width")]
    pub tab_width: usize,
    /// Tabキー押下時にスペースへ展開するか
    #[serde(default)]
    pub expand_tab: bool,
    /// 検索時大文字小文字無視 (ic)
    #[serde(default = "default_true")]
    pub ignorecase: bool,
    /// 大文字混在時は区別 (sc)
    #[serde(default = "default_true")]
    pub smartcase: bool,
    /// 罫線保護編集 (枠線内自動空白伸縮)
    #[serde(default = "default_true")]
    pub keisen_protect: bool,
    /// 動的補完 (dabbrev) での大文字小文字無視
    #[serde(default = "default_true")]
    pub dabbrev_ignorecase: bool,
    /// 対応括弧の強調表示 (%)
    #[serde(default = "default_true")]
    pub match_paren: bool,
    /// ファイル保存時の行末空白自動削除 (:set trim / :set notrim)
    #[serde(default)]
    pub trim_on_save: bool,
}

impl Default for EditingConfig {
    fn default() -> Self {
        Self {
            tab_width: 4,
            expand_tab: false,
            ignorecase: true,
            smartcase: true,
            keisen_protect: true,
            dabbrev_ignorecase: true,
            match_paren: true,
            trim_on_save: false,
        }
    }
}

/// 5. 独自ツール・ファイル管理設定 (Tools & Views)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolsConfig {
    /// 世代バックアップ (.difflog) 自動蓄積
    #[serde(default = "default_true")]
    pub difflog_enabled: bool,
    /// 世代保持上限数
    #[serde(default = "default_difflog_generations")]
    pub difflog_max_generations: usize,
    /// 起動時にアウトラインペインを開くか
    #[serde(default)]
    pub outline_auto_open: bool,
    /// アウトラインペイン幅 (文字数)
    #[serde(default = "default_outline_width")]
    pub outline_width: usize,
    /// 初期折り畳みレベル (0: すべて展開)
    #[serde(default)]
    pub code_folding_level: usize,
    /// Grep 検索で除外するフォルダ名・グロブパターン一覧
    #[serde(default = "default_grep_exclude_patterns")]
    pub grep_exclude_patterns: Vec<String>,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            difflog_enabled: true,
            difflog_max_generations: 50,
            outline_auto_open: false,
            outline_width: 30,
            code_folding_level: 0,
            grep_exclude_patterns: default_grep_exclude_patterns(),
        }
    }
}

/// 6. キーマップ・操作体系設定 (Keymaps)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeymapConfig {
    /// プリセット体系 ("vi" または "windows")
    #[serde(default = "default_preset")]
    pub preset: String,
    /// ノーマルモードでのキー置換マップ
    #[serde(default)]
    pub normal: HashMap<String, String>,
    /// インサートモードでのキー置換マップ
    #[serde(default)]
    pub insert: HashMap<String, String>,
}

impl Default for KeymapConfig {
    fn default() -> Self {
        Self {
            preset: default_preset(),
            normal: HashMap::new(),
            insert: HashMap::new(),
        }
    }
}

/// 下位互換用エディタ基本設定型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EditorConfig {
    #[serde(default = "default_tab_width")]
    pub tab_width: usize,
    #[serde(default = "default_true")]
    pub line_number: bool,
    #[serde(default)]
    pub relative_number: bool,
    #[serde(default = "default_encoding")]
    pub default_encoding: String,
    #[serde(default = "default_fileformat")]
    pub default_fileformat: String,
    #[serde(default = "default_clipboard")]
    pub clipboard: String,
    #[serde(default = "default_true")]
    pub ignorecase: bool,
    #[serde(default = "default_true")]
    pub smartcase: bool,
    #[serde(default)]
    pub wrap: bool,
    #[serde(default)]
    pub trim_on_save: bool,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            tab_width: 4,
            line_number: true,
            relative_number: false,
            default_encoding: default_encoding(),
            default_fileformat: default_fileformat(),
            clipboard: default_clipboard(),
            ignorecase: true,
            smartcase: true,
            wrap: false,
            trim_on_save: false,
        }
    }
}

/// 下位互換用ガター設定型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GutterConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for GutterConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}
