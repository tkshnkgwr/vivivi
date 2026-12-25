//! 初回起動時に自動配備される `config.toml` 既定テンプレート定義モジュール。

/// 初回起動時に自動配備される日本語コメント解説付き `config.toml` テンプレート
pub const DEFAULT_CONFIG_TEMPLATE: &str = r#"# vivivi Configuration File
version = "1.0"

# ==========================================
# 1. 一般 (General)
# ==========================================
[general]
default_encoding = "utf-8"     # "utf-8", "sjis", "euc-jp"
default_fileformat = "unix"    # "unix" (LF) または "dos" (CRLF)
clipboard = "unnamedplus"      # "none", "unnamed" (*), "unnamedplus" (+)
crash_recovery = true          # 異常終了時の自動スワップ保存
check_update = true            # 起動時の自動更新確認
update_check_interval_hours = 24 # 自動更新チェック間隔（時間、0で毎回確認）
update_prerelease = false      # プレリリース版 (alpha/beta/rc) を更新対象に含めるか
menu_language = "ja"           # GUIメニュー表示言語 ("ja": 日本語 / "en": English)
restore_session = true         # 前回ワークスペースのセッション（タブ・分割・カーソル等）を復元

# ==========================================
# 2. 表示・外観 (Appearance)
# ==========================================
[appearance]
theme = "tokyo-night"          # アクティブテーマ (themes/<name>.toml)
line_number = true             # 行番号表示 (nu)
ruler = true                   # 上部桁ルーラー表示 (ru)
relative_number = false        # 相対行番号表示 (rnu)
wrap = false                   # 右端折り返し (wrap)
gutter_markers = true          # 変更行ガター強調 (未保存:黄 / 保存済み:緑)

[appearance.gui]
font_family = "PlemolJP Console NF"
font_size = 15.0
line_height_multiplier = 1.35
show_minimap = true
minimap_width = 90.0
enable_gravity_drop = true     # 文字削除時の物理重力落下演出 (OpenViVi)
reactive_idle_sleep = true     # アイドル時CPU 0%省電力制御
cursor_shape = "auto"          # "auto" (モード連動), "block", "beam", "underline"
cursor_corner_radius = 0.0     # カーソル角丸 (px: 0.0 で直角)
ime_auto_restore = true        # Insert 復帰時に前回の IME ON/OFF 状態を自動復元 (Esc 時は常に OFF)
show_tree_file_count = true    # ファイルツリーのフォルダ配下ファイル数を表示

# ==========================================
# 3. 不可視文字・空白 (Invisibles)
# ==========================================
[invisibles]
enabled = false                # 不可視文字表示 (:set list)
zenkaku_space = "　"           # 全角スペース (ワインレッド背景強調)
space = "·"                    # 半角スペース
tab = "▸---"                   # タブ文字
eol = "$"                      # 改行記号

# ==========================================
# 4. 入力・編集支援 (Editing & Assists)
# ==========================================
[editing]
tab_width = 4                  # タブ幅 (半角スペース換算)
expand_tab = false             # Tabキー押下時にスペースへ展開するか
ignorecase = true              # 検索時大文字小文字無視 (ic)
smartcase = true               # 大文字混在時は区別 (sc)
keisen_protect = true          # 罫線保護編集 (枠線内自動空白伸縮)
dabbrev_ignorecase = true      # 動的補完 (dabbrev) での大文字小文字無視
match_paren = true             # 対応括弧の強調表示 (%)

# ==========================================
# 5. 独自ツール・ファイル管理 (Tools & Views)
# ==========================================
[tools]
difflog_enabled = true         # 世代バックアップ (.difflog) 自動蓄積
difflog_max_generations = 50   # 世代保持上限数
outline_auto_open = false      # 起動時にアウトラインペインを開くか
outline_width = 30             # アウトラインペイン幅 (文字数)
code_folding_level = 0         # 初期折り畳みレベル (0: すべて展開)
grep_exclude_patterns = ["target", "node_modules", "build", "dist"] # Grep 検索の除外フォルダ・パターン

# ==========================================
# 6. キーマップ・操作体系 (Keymaps)
# ==========================================
[keymap]
preset = "vi"                  # "vi" または "windows" (Shift+矢印, Ctrl+C/V)

[keymap.normal]
"<C-s>" = ":w<CR>"

[keymap.insert]
"jj" = "<Esc>"
"#;
