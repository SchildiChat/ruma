use serde::{Deserialize, Deserializer, Serializer};

use super::UrlPreview;

pub(crate) fn serialize<S>(previews: &Option<Vec<UrlPreview>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_map(previews.iter().map(|items| ("com.beeper.linkpreviews", items)))
}

pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<Option<Vec<UrlPreview>>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct Previews {
        #[serde(rename = "m.url_previews")]
        stable: Option<Vec<UrlPreview>>,
        #[serde(rename = "com.beeper.linkpreviews")]
        unstable: Option<Vec<UrlPreview>>,
    }

    let previews = Previews::deserialize(deserializer)?;
    Ok(previews.stable.or(previews.unstable))
}
