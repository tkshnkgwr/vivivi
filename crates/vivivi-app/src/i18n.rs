//! UI 多言語化（日本語 / 英語）共通ヘルパーモジュール。
//!
//! 外部クレートに依存せず、設定値（`"ja"` / `"en"`）に応じた軽量な文言選択を提供します。

/// 言語設定文字列が日本語表示かどうかを判定します。
///
/// `"en"`（大文字小文字無視・前後空白除去）の場合のみ `false` を返し、
/// それ以外（`"ja"` や空文字等）は後方互換のため既定で `true`（日本語）を返します。
pub fn is_japanese_lang(lang: &str) -> bool {
    !lang.trim().eq_ignore_ascii_case("en")
}

/// 言語フラグに応じて日本語または英語の文字列を選択します。
#[inline]
pub fn tr<'a>(is_ja: bool, ja: &'a str, en: &'a str) -> &'a str {
    if is_ja { ja } else { en }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_japanese_lang() {
        assert!(is_japanese_lang("ja"));
        assert!(is_japanese_lang("JA"));
        assert!(is_japanese_lang(""));
        assert!(is_japanese_lang("unknown"));
        assert!(!is_japanese_lang("en"));
        assert!(!is_japanese_lang("EN"));
        assert!(!is_japanese_lang(" en "));
    }

    #[test]
    fn test_tr_selects_expected_language() {
        assert_eq!(tr(true, "設定", "Preferences"), "設定");
        assert_eq!(tr(false, "設定", "Preferences"), "Preferences");
    }
}
