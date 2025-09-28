# About

Yush is a media front end for the web built with Leptos.

Currently, this is simply a proof-of-concept but the implementation
worked well enough to address what the author required.

# Tutorial

The tooling provided has been cleaned up from the original state, such
that it may potentially be used with the following steps to generate
statically rendered output that may be used with a dumb webserver.

Also, the demo shell scripts call out to `ffprobe`, typically shipped
with `ffmpeg`.

First, clone this project, and export `YUSH_ROOT` like so:

```console
$ git clone https://github.com/metatoaster/yush.git
$ export YUSH_ROOT=$(pwd)/yush
```

The `YUSH_ROOT` will be referred to later so it's good to have that set.

Now go into `yush` and copy the `env.example` to `.env`, and ensure the
values are set to the following:

```shell
export HOST_ROOT="http://localhost:8000/yush/"
export PREVIEW_ASPECT_RATIO=1.777778
export YUSH_SITE_ROOT="yush"
export LEPTOS_SITE_ADDR="127.0.0.1:4000"
export LEPTOS_SITE_PKG_DIR="${YUSH_SITE_ROOT}"
export YUSH_SSG_HOST_ROOT=/tmp/demo/yush
```

For the data, prepare a directory with valid `.mp4` video files.  In the
example we have the following file structure inside `/tmp/demo`.  This
should be executed in a different terminal window:

```console
$ cd /tmp/demo
$ find
.
./yush
./yush/thumbs
./yush/thumbs/1.jpg
./yush/thumbs/1000044020.jpg
./yush/1.mp4
./yush/1000044020.mp4
```

For this demo any naive webserver may be used, such as the one that is
shipped with Python:

```console
$ python -m http.server
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
```

Use a browser, navigate to `http://localhost:8000/yush/`.  At this point
it should simply result in a "Directory listing for /yush/".

In the original terminal (with `YUSH_ROOT` defined), run the following
to generate an editable description of the media files.

```console
$ cd /tmp/demo/yush
$ ${YUSH_ROOT}/yush-tools/mp4_blobs_builder_example.sh > yush.toml
```

In the resulting `yush.toml` file, feel free to update the titles with
whatever is apt.  Once you're happy with the changes, run the following
to convert the toml into json, and then build and start the server:

```console
$ cd ${YUSH_ROOT}
$ cargo run --bin yush_toml_to_json < /tmp/demo/yush/yush.toml > /tmp/demo/yush/yush.json
$ cargo leptos build --release
$ ./target/release/yush &
```

Now navigate to `http://localhost:4000/yush/`, and a listing of videos
that were available from `/tmp/demo/yush` should appear, with the
thumbnail image that was specified in the file.

To populate the naive webserver with the data, run the following to
finalize the static site generation.

```console
$ ${YUSH_ROOT}/yush-tools/ssg-httpd.sh
```

The naive webserver should be able to serve the yush front end; verify
this by revisiting `http://localhost:8000/yush/` and it should show the
static version of the video listing and yet all navigation will result
in client side rendering being done through the wasm.

# In memoriam

The name is derived from the initials of the author's uncle who passed
away too soon.  YSH (1955 - 2019).

# Legal

All packages within this project are licensed under AGPL-3.0.
