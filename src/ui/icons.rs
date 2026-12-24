use gpui::{Hsla, Pixels, Styled, Svg, svg};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconName {
    Audit,
    Keys,
    Vault,
    Hosts,
    Settings,
}

impl IconName {
    pub const ALL: [Self; 5] = [
        Self::Audit,
        Self::Keys,
        Self::Vault,
        Self::Hosts,
        Self::Settings,
    ];

    pub const fn path(&self) -> &'static str {
        match self {
            Self::Audit => "icons/shield-check.svg",
            Self::Keys => "icons/key.svg",
            Self::Vault => "icons/lock-keyhole.svg",
            Self::Hosts => "icons/server.svg",
            Self::Settings => "icons/settings.svg",
        }
    }
}

pub fn render_icon(icon: IconName, size: Pixels, color: Hsla) -> Svg {
    svg()
        .path(icon.path())
        .size(size)
        .text_color(color)
        .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use gpui::AssetSource;

    use super::IconName;

    #[test]
    fn every_icon_is_embedded_and_uses_lucide_strokes() {
        let asset_source = crate::assets::Assets;

        for icon in IconName::ALL {
            let bytes = asset_source
                .load(icon.path())
                .unwrap_or_else(|error| panic!("failed to load {}: {error}", icon.path()))
                .unwrap_or_else(|| panic!("missing embedded asset {}", icon.path()));
            let svg = std::str::from_utf8(bytes.as_ref())
                .unwrap_or_else(|error| panic!("invalid UTF-8 in {}: {error}", icon.path()));

            for attribute in [
                r#"viewBox="0 0 24 24""#,
                r#"fill="none""#,
                r#"stroke="currentColor""#,
                r#"stroke-width="2""#,
                r#"stroke-linecap="round""#,
                r#"stroke-linejoin="round""#,
            ] {
                assert!(
                    svg.contains(attribute),
                    "{} is missing {attribute}",
                    icon.path()
                );
            }
            assert!(
                !svg.contains('#'),
                "{} contains a hardcoded color",
                icon.path()
            );
        }
    }
}
