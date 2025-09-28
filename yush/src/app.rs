use std::{collections::HashMap, path::PathBuf, sync::Arc};

use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes, A},
    hooks::use_params,
    nested_router::Outlet,
    params::Params,
    AsPath, ParamSegment, SsrMode, StaticSegment,
};
use num_format::{Buffer, Locale};
use send_wrapper::SendWrapper;
use yush_core::{Blob, Blobs};

use crate::{
    api::fetch_api,
    conf::Conf,
};

static APPNAME: &str = "Yush Media Frontend";
static LEPTOS_SITE_PKG_DIR: Option<&'static str> = option_env!("LEPTOS_SITE_PKG_DIR");
static YUSH_SITE_ROOT: Option<&'static str> = option_env!("YUSH_SITE_ROOT");

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <MetaTags/>
                <HydrationScripts options/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    let fallback = || view! { "Page not found." }.into_view();

    let conf: OnceResource<Option<Conf>> = OnceResource::new(async move {
        #[cfg(feature = "ssr")]
	let result = leptos_axum::extract::<axum::Extension<Conf>>().await
            .map(|r| r.0)
            .ok();
        #[cfg(not(feature = "ssr"))]
        let result = None;
        result
    });
    provide_context(OnceResource::new(
        SendWrapper::new(async move {
            let host_root = conf.await.map(|conf| conf.host_root).unwrap_or_default();
            fetch_api::<Blobs>(&format!("{host_root}/yush.json")).await
        })
    ));
    provide_context(conf);

    let site_pkg_dir = LEPTOS_SITE_PKG_DIR.unwrap_or("pkg");
    let yush_site_root = YUSH_SITE_ROOT.unwrap_or("");

    view! {
        <Stylesheet id="leptos" href=format!("/{site_pkg_dir}/yush.css")/>
        <Title text=APPNAME/>
        <Meta name="color-scheme" content="dark light"/>
        <Router>
            <main>
                <Routes fallback>
                    <YushRoutes yush_site_root/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
pub fn YushRoutes<T>(yush_site_root: T) -> impl leptos_router::MatchNestedRoutes + Clone
where
    T: AsPath + Clone + Send + Sync + 'static,
{
    view! {
        <ParentRoute path=StaticSegment(yush_site_root) view=Container ssr=SsrMode::Async>
            <Route path=StaticSegment("/") view=ListingMeta/>
            <ParentRoute path=ParamSegment("id") view=Top>
                <Route path=StaticSegment("/") view=View/>
            </ParentRoute>
        </ParentRoute>
    }
    .into_inner()
}

#[component]
pub fn Container() -> impl IntoView {
    let conf = expect_context::<OnceResource<Option<Conf>>>();
    let blobs = expect_context::<OnceResource<Option<Blobs>>>();
    view! {
        <Title text=APPNAME/>
        <Suspense>{Suspend::new(async move {
            let conf = conf.await?;
            provide_context(Arc::new(conf));

            blobs.await?;
            let blob_vec = Memo::new(move |_| Arc::new(blobs.get().unwrap().unwrap().blobs
                .into_iter()
                .map(|blob| Arc::new(blob))
                .collect::<Vec<_>>()));
            let blob_map = Memo::new(move |_| Arc::new(blob_vec.get().iter()
                .filter_map(|blob| {
                    let filename = PathBuf::from(&blob.filename);
                    filename.extension().is_some().then(move || {
                        let filestem = filename.file_stem()
                            .expect("extension was checked")
                            .to_string_lossy()
                            .replace(' ', "_");
                        (filestem, blob.clone())
                    })
                })
                .collect::<HashMap<_, _>>()));
            provide_context(blob_map);
            provide_context(blob_vec);
            Some(view! {
                <article>
                    <Outlet/>
                    <Listing/>
                    <footer>
                        <section>
                            <span>{APPNAME}</span>
                        </section>
                    </footer>
                </article>
            })
        })}</Suspense>
    }
}

#[component]
pub fn Listing() -> impl IntoView {
    view! {
        <BlobListing/>
    }
}

#[component]
pub fn ListingMeta() -> impl IntoView {
    let conf = expect_context::<Arc<Conf>>();
    let host_root = &conf.host_root;
    view! {
        // FIXME using hardcoded value; should be integrated with the underlying
        // metadata either for the incoming JSON or the thumbnail itself.  Also
        // the main container's thumbnail should be configurable.
        <Meta property="og:title" content=APPNAME/>
        <Meta property="og:url" content=host_root.to_string()/>
        <Meta property="og:description" content=APPNAME/>
        <Meta property="og:image" content=format!("{host_root}thumbs/index.jpg") />
        <Meta property="og:image:width" content="720" />
        <Meta property="og:image:height" content="540" />
        <Meta property="og:type" content="article" />
        <Meta property="og:locale" content="en_GB" />
        // FIXME this is a workaround on _release_ mode bug?!
        <div></div>
    }
}

#[component]
pub fn BlobListing() -> impl IntoView {
    let conf = expect_context::<Arc<Conf>>();
    let blobs = expect_context::<Memo<Arc<Vec<Arc<Blob>>>>>();

    let article_listing = move || {
        let conf = conf.clone();
        blobs.get().iter()
            .map(move |blob| {
                view! {
                    <VideoPreview conf=conf.clone() blob=blob.clone()/>
                }
            })
            .collect_view()
    };

    view! {
        <div class="listing">
            <h1>"Video Listing"</h1>
            <nav>
                {article_listing}
            </nav>
        </div>
    }
}

#[derive(Params, PartialEq, Clone, Debug)]
struct TopParams {
    id: Option<String>,
}

#[component]
pub fn Top() -> impl IntoView {
    view! {
        <Outlet/>
    }
}

#[component]
pub fn View() -> impl IntoView {
    let params = use_params::<TopParams>();
    let conf = expect_context::<Arc<Conf>>();
    let data = expect_context::<Memo<Arc<HashMap<String, Arc<Blob>>>>>();
    let id = move || params.get().map(move |p| p.id).ok().flatten();
    let blob = move || params.get()
        .map(move |p| p.id
            .map(move |id| data.get().get(&id).map(|blob| Arc::clone(blob)))
        )
        .ok()
        .flatten();

    #[cfg(not(feature = "ssr"))]
    on_cleanup(|| {
        // assume this is a safe reset value.
        view! {
            <Title text=format!("Video Listing - {APPNAME}")/>
        };
    });

    move || blob().flatten().map(|blob| {
        let host_root = &conf.host_root;
        #[cfg(not(feature = "ssr"))]
        Effect::new(|| {
            use wasm_bindgen::JsCast;
            use web_sys::HtmlVideoElement;

            let document = document();
            if let Some(element) = document.get_element_by_id("video") {
                if let Ok(video) = element.dyn_into::<HtmlVideoElement>() {
                    video.load();
                }
            }
        });
        let title = format!("{} - {APPNAME}", blob.title);
        let thumb = format!("{host_root}thumbs/{}", blob.title);
        let kilobytes = {
            let mut buf = Buffer::default();
            buf.write_formatted(&(blob.size / 1000), &Locale::en);
            format!("{buf} kB")
        };
        let description = format!(
            "{}{}", blob.date.as_ref().map(|d| format!("{d} - ")).unwrap_or_default(), blob.title);
        view! {
            <Title text=title.clone()/>

            <Meta property="og:title" content=title.clone()/>
            <Meta property="og:url" content=format!("{host_root}{}/", id().unwrap()) />
            <Meta property="og:description" content=description />
            <Meta property="og:image" content=thumb.clone() />
            // FIXME using hardcoded value; should be integrated with the underlying
            // metadata either for the incoming JSON or the thumbnail itself.
            <Meta property="og:image:width" content="720" />
            <Meta property="og:image:height" content="540" />
            <Meta property="og:type" content="article" />
            <Meta property="og:locale" content="en_GB" />

            <section class="player">
                <div id="player">
                    <video controls playsinline
                        id="video"
                        poster=thumb
                    >
                        <source src=format!("{host_root}{}", blob.filename) type="video/mp4" />
                        <a href=format!("{host_root}{}", blob.filename)>{
                            format!("Download {host_root}{}", blob.filename)
                        }</a>
                    </video>
                </div>
                <h1>{blob.title.clone()}</h1>
                <a href=format!("{host_root}{}", blob.filename) download target="_blank" class="download">{
                    format!("Download ({kilobytes})")
                }</a>
                <p>{blob.date.as_deref().unwrap_or("<undated>").to_string()}</p>
            </section>
        }
    })
}

#[component]
pub fn VideoPreview(conf: Arc<Conf>, blob: Arc<Blob>) -> impl IntoView {
    let filename = PathBuf::from(&blob.filename);
    let host_root = &conf.host_root;
    let preview_placeholder = conf.preview_aspect_ratio.map(|r| {
        let w = (1000. * r).round();
        view! { <svg viewBox=format!("0 0 {w} 1000")></svg> }
    });
    if filename.extension().is_none() {
        view! {
            <div class="preview">
                <div class="error">"file name without extension is not supported"</div>
            </div>
        }
        .into_any()
    } else {
        let filestem = filename.file_stem()
            .expect("extension was checked")
            .to_string_lossy()
            .replace(' ', "_");
        let preview_src = format!("{host_root}thumbs/{}", blob.title);
        let duration = blob.kind.as_video()
            .expect("this should have been a video")
            .len;
        let mut timestamp = String::new();
        if duration >= 3600.0 {
            timestamp.push_str(&format!("{}:", (duration / 3600.0).floor()));
        }
        timestamp.push_str(&format!(
            "{:0>2}:{:0>2}",
            (duration % 3600.0 / 60.0).floor(),
            (duration % 60.0).round(),
        ));
        let title = blob.title.clone();
        let date = blob.date.as_ref().map(|date| view! {
            <time>{date.clone()}</time>
        });
        view! {
            <div class="preview">
                <A href=format!("{filestem}/")>
                    <div class="video preview">
                        {preview_placeholder}
                        <img src=preview_src />
                        <time>{timestamp}</time>
                    </div>
                    <h3>{title}</h3>
                    {date}
                </A>
            </div>
        }
        .into_any()
    }
}
