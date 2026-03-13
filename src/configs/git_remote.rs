use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct GitRemoteConfig<'a> {
    pub format: &'a str,
    pub symbol: &'a str,
    pub no_remote_symbol: &'a str,
    pub style: &'a str,
    pub disabled: bool,
    pub providers: IndexMap<String, String>,
}

impl Default for GitRemoteConfig<'_> {
    fn default() -> Self {
        Self {
            format: "on [$symbol]($style)",
            symbol: "remote ",
            no_remote_symbol: "",
            style: "bold dimmed white",
            disabled: true,
            providers: IndexMap::from([
                ("github.com".to_string(), "gh ".to_string()),
                ("gitlab.com".to_string(), "gl ".to_string()),
                ("bitbucket.org".to_string(), "bb ".to_string()),
                ("codeberg.org".to_string(), "cb ".to_string()),
                ("sr.ht".to_string(), "srht ".to_string()),
                ("dev.azure.com".to_string(), "az ".to_string()),
            ]),
        }
    }
}
