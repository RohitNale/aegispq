//! Editable input target definitions and pure focus/keystroke helpers.

/// Every editable text field in the app. The root key handler routes typed
/// characters to the active target; fields are plain Strings for simplicity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputTarget {
    Palette,
    ScanDir,
    KeyName,
    KeyComment,
    KeyPassphrase,
    MnemonicPhrase,
    MnemonicChallengeA,
    MnemonicChallengeB,
    VaultPassword,
    VaultConfirm,
    VaultSearch,
    EntryTitle,
    EntryUsername,
    EntrySecret,
    EntryTotp,
    EntryUrl,
    EntryNotes,
    HostFilter,
    HostIdentity,
    SettingsConfigPath,
    SettingsVaultPath,
}

impl InputTarget {
    /// Next target in Tab traversal order within the same form.
    pub fn next(self) -> Option<InputTarget> {
        match self {
            InputTarget::KeyName => Some(InputTarget::KeyComment),
            InputTarget::KeyComment => Some(InputTarget::KeyPassphrase),
            InputTarget::KeyPassphrase => Some(InputTarget::KeyName),
            InputTarget::MnemonicPhrase
            | InputTarget::MnemonicChallengeA
            | InputTarget::MnemonicChallengeB => Some(InputTarget::MnemonicPhrase),
            InputTarget::VaultPassword => Some(InputTarget::VaultConfirm),
            InputTarget::VaultConfirm => Some(InputTarget::VaultPassword),
            InputTarget::EntryTitle => Some(InputTarget::EntryUsername),
            InputTarget::EntryUsername => Some(InputTarget::EntrySecret),
            InputTarget::EntrySecret => Some(InputTarget::EntryTotp),
            InputTarget::EntryTotp => Some(InputTarget::EntryUrl),
            InputTarget::EntryUrl => Some(InputTarget::EntryNotes),
            InputTarget::EntryNotes => Some(InputTarget::EntryTitle),
            _ => None,
        }
    }

    /// True when typing into this field should clear a pending entry delete prompt.
    pub fn is_entry_field(self) -> bool {
        matches!(
            self,
            InputTarget::EntryTitle
                | InputTarget::EntryUsername
                | InputTarget::EntrySecret
                | InputTarget::EntryTotp
                | InputTarget::EntryUrl
                | InputTarget::EntryNotes
        )
    }
}

/// Extract a single printable character from a GPUI keystroke.
pub fn printable_char(ks: &gpui::Keystroke) -> Option<char> {
    if let Some(text) = ks.key_char.as_ref() {
        let mut chars = text.chars();
        if let Some(ch) = chars.next()
            && chars.next().is_none()
            && !ch.is_control()
        {
            return Some(ch);
        }
    }
    if ks.key == "space" {
        return Some(' ');
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_cycles_key_and_vault_forms() {
        assert_eq!(InputTarget::KeyName.next(), Some(InputTarget::KeyComment));
        assert_eq!(
            InputTarget::KeyComment.next(),
            Some(InputTarget::KeyPassphrase)
        );
        assert_eq!(
            InputTarget::KeyPassphrase.next(),
            Some(InputTarget::KeyName)
        );
        assert_eq!(
            InputTarget::VaultPassword.next(),
            Some(InputTarget::VaultConfirm)
        );
        assert_eq!(
            InputTarget::VaultConfirm.next(),
            Some(InputTarget::VaultPassword)
        );
        assert_eq!(InputTarget::Palette.next(), None);
    }

    #[test]
    fn entry_fields_are_identified() {
        assert!(InputTarget::EntryTitle.is_entry_field());
        assert!(InputTarget::EntryNotes.is_entry_field());
        assert!(!InputTarget::VaultSearch.is_entry_field());
    }
}
