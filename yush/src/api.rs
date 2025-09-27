use leptos::logging;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

// `fetch_api` taken from hackernews example in Leptos
#[cfg(not(feature = "ssr"))]
pub fn fetch_api<T>(
    path: &str,
) -> impl std::future::Future<Output = Option<T>> + Send + '_
where
    T: Serialize + DeserializeOwned,
{
    use leptos::prelude::on_cleanup;
    use send_wrapper::SendWrapper;

    SendWrapper::new(async move {
        let abort_controller =
            SendWrapper::new(web_sys::AbortController::new().ok());
        let abort_signal = abort_controller.as_ref().map(|a| a.signal());

        // abort in-flight requests if, e.g., we've navigated away from this page
        on_cleanup(move || {
            if let Some(abort_controller) = abort_controller.take() {
                abort_controller.abort()
            }
        });

        gloo_net::http::Request::get(path)
            .abort_signal(abort_signal.as_ref())
            .send()
            .await
            .map_err(|e| logging::error!("{e}"))
            .ok()?
            .json()
            .await
            .ok()
    })
}

#[cfg(feature = "ssr")]
pub async fn fetch_api<T>(path: &str) -> Option<T>
where
    T: Serialize + DeserializeOwned,
{
    reqwest::get(path)
        .await
        .map_err(|e| logging::error!("{e}"))
        .ok()?
        .json()
        .await
        .ok()
}

// types.

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub enum Kind {
    Video(Video),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Video {
    pub len: f64,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Blob {
    pub filename: String,
    pub title: String,
    // TODO use a timestamp, this is fine for a prototype.
    pub date: Option<String>,
    pub size: usize,
    pub kind: Kind,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
pub struct Blobs {
    pub blobs: Vec<Blob>,
}

impl Kind {
    pub fn as_video(&self) -> Option<&Video> {
        match self {
            Self::Video(ref v) => Some(v),
        }
    }
}
