#[cfg(feature = "ssr")]
use clap::Parser;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "ssr", derive(Parser))]
pub struct Conf {
    #[cfg_attr(feature = "ssr", clap(long, value_name = "HOST_ROOT", env = "HOST_ROOT"))]
    pub host_root: String,
    #[cfg_attr(feature = "ssr", clap(long, value_name = "PREVIEW_ASPECT_RATIO", env = "PREVIEW_ASPECT_RATIO"))]
    pub preview_aspect_ratio: Option<f64>,
}
