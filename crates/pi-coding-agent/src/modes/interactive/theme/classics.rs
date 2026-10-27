//! Classic editor palettes mapped to Pi's semantic color roles.

use super::theme::BUILTIN_DARK_JSON;
use super::theme::ThemeJson;

struct Palette {
    name: &'static str,
    appearance: &'static str,
    bg: &'static str,
    panel: &'static str,
    selected: &'static str,
    text: &'static str,
    muted: &'static str,
    red: &'static str,
    green: &'static str,
    yellow: &'static str,
    blue: &'static str,
    purple: &'static str,
    cyan: &'static str,
    orange: &'static str,
}

const PALETTES: &[Palette] = &[
    Palette {
        name: "dracula",
        appearance: "dark",
        bg: "#282a36",
        panel: "#343746",
        selected: "#44475a",
        text: "#f8f8f2",
        muted: "#6272a4",
        red: "#ff5555",
        green: "#50fa7b",
        yellow: "#f1fa8c",
        blue: "#bd93f9",
        purple: "#ff79c6",
        cyan: "#8be9fd",
        orange: "#ffb86c",
    },
    Palette {
        name: "nord",
        appearance: "dark",
        bg: "#2e3440",
        panel: "#3b4252",
        selected: "#434c5e",
        text: "#eceff4",
        muted: "#81a1c1",
        red: "#bf616a",
        green: "#a3be8c",
        yellow: "#ebcb8b",
        blue: "#81a1c1",
        purple: "#b48ead",
        cyan: "#88c0d0",
        orange: "#d08770",
    },
    Palette {
        name: "gruvbox-dark",
        appearance: "dark",
        bg: "#282828",
        panel: "#3c3836",
        selected: "#504945",
        text: "#ebdbb2",
        muted: "#a89984",
        red: "#fb4934",
        green: "#b8bb26",
        yellow: "#fabd2f",
        blue: "#83a598",
        purple: "#d3869b",
        cyan: "#8ec07c",
        orange: "#fe8019",
    },
    Palette {
        name: "monokai",
        appearance: "dark",
        bg: "#272822",
        panel: "#34352f",
        selected: "#49483e",
        text: "#f8f8f2",
        muted: "#a6a28c",
        red: "#f92672",
        green: "#a6e22e",
        yellow: "#e6db74",
        blue: "#66d9ef",
        purple: "#ae81ff",
        cyan: "#66d9ef",
        orange: "#fd971f",
    },
    Palette {
        name: "solarized-dark",
        appearance: "dark",
        bg: "#002b36",
        panel: "#073642",
        selected: "#174652",
        text: "#839496",
        muted: "#657b83",
        red: "#dc322f",
        green: "#859900",
        yellow: "#b58900",
        blue: "#268bd2",
        purple: "#6c71c4",
        cyan: "#2aa198",
        orange: "#cb4b16",
    },
    Palette {
        name: "solarized-light",
        appearance: "light",
        bg: "#fdf6e3",
        panel: "#eee8d5",
        selected: "#ded8c5",
        text: "#657b83",
        muted: "#747e75",
        red: "#dc322f",
        green: "#859900",
        yellow: "#b58900",
        blue: "#268bd2",
        purple: "#6c71c4",
        cyan: "#2aa198",
        orange: "#cb4b16",
    },
];

pub(super) fn themes() -> Vec<(String, ThemeJson)> {
    PALETTES
        .iter()
        .map(|p| {
            // Use the base as a complete list of supported roles, not as a source of colors.
            let mut json: serde_json::Value =
                serde_json::from_str(BUILTIN_DARK_JSON).expect("valid base theme");
            json["name"] = p.name.into();
            json["appearance"] = p.appearance.into();
            json["vars"] = serde_json::json!({});
            for (role, value) in json["colors"].as_object_mut().expect("theme colors") {
                let color = match role.as_str() {
                    "text" | "userMessageText" | "toolTitle" | "syntaxPunctuation" => p.text,
                    "accent" | "borderAccent" | "customMessageLabel" | "mdCode"
                    | "mdListBullet" | "syntaxType" | "thinkingHigh" => p.purple,
                    "border" | "mdLink" | "syntaxKeyword" | "thinkingLow" => p.blue,
                    "success" | "toolDiffAdded" | "syntaxString" | "mdCodeBlock" | "bashMode" => {
                        p.green
                    }
                    "error" | "toolDiffRemoved" | "thinkingMax" => p.red,
                    "warning" | "mdHeading" | "syntaxFunction" => p.yellow,
                    "syntaxVariable" | "thinkingMedium" => p.cyan,
                    "syntaxNumber" | "thinkingXhigh" => p.orange,
                    "selectedBg" | "userMessageBg" | "searchMatchBg" | "scrollbarThumb" => {
                        p.selected
                    }
                    "customMessageBg" | "toolPendingBg" | "toolSuccessBg" | "toolErrorBg" => {
                        p.panel
                    }
                    "scrollbarTrack" => p.bg,
                    _ => p.muted,
                };
                *value = color.into();
            }
            json["export"] =
                serde_json::json!({ "pageBg": p.bg, "cardBg": p.panel, "infoBg": p.selected });
            let theme = serde_json::from_value(json).expect("valid classic theme");
            (p.name.to_string(), theme)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::theme_schema::validate_theme_json;
    use super::*;

    #[test]
    fn classic_palettes_are_complete_valid_themes() {
        let themes = themes();
        assert_eq!(themes.len(), 6);
        for (name, theme) in themes {
            validate_theme_json(&name, serde_json::to_value(theme).unwrap()).unwrap();
        }
    }
}
