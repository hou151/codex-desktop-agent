impl Language {
    pub(crate) fn toggle_label(self) -> &'static str {
        match self {
            Language::Zh => "English",
            Language::En => "中文",
        }
    }

    pub(crate) fn tr(self, key: &'static str) -> &'static str {
        let translated = language_translation_chunk_01(self, key);
        if !translated.is_empty() {
            return translated;
        }
        let translated = language_translation_chunk_02(self, key);
        if !translated.is_empty() {
            return translated;
        }
        let translated = language_translation_chunk_03(self, key);
        if !translated.is_empty() {
            return translated;
        }
        let translated = language_translation_chunk_04(self, key);
        if !translated.is_empty() {
            return translated;
        }
        key
    }
}
