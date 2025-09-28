#!/bin/bash
set -e

# This is a manual ssg (static site generation) to generate the structure for
# some http daemon (e.g. Apache 2 - currently, thumbnails assumes that the
# `MultiViews` feature is enabled).
#
# Rough way to use this is to run this script at the yush workspace root (i.e.
# the `yush` workspace root must remain the current working directory).
#
# - Ensure that the env.example is copied to .env and the correct values are
#   populated for the desired outcome.  Refer to documentation for the relevant
#   environment variable for what they do.  This `.env` must be available at
#   the expected location in all remaining steps.
# - Have the yush application started (in another terminal window, by running
#   the `yush` binary directly which may be built using `cargo leptos build`
#   (preferably with the `--release` flag, or `cargo leptos watch`)
# - Run this script at where it resides and it will pick up the `.env`.
#
# Using the default values in `env.example` as an example, the configuration
# simply assumes the following:
#
# - The media files reside in `/var/www/yush`
# - The http daemon is serving the above directory at `http://example.com/yush`
# - The `yush.json` file resides at `/var/www/yush/yush.json`
#
# Running the `yush` binary (or `cargo leptos watch`) and pointing a browser to
# `http://127.0.0.1:4000/yush` should show the listing of all videos with all
# thumbnails, and navigation should be straightforward from that point.  This
# script will run and then be able to list all `*.mp4` and create a series of
# directories with `index.html` in it to replicate the valid end points for all
# file entries.  Result is that navigating to `http://example.com/yush` will
# result in the static version of the output generated with `yush`.

DIR=$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )
source ${DIR}/../.env

echo ${LEPTOS_SITE_ROOT}
for i in ${YUSH_SSG_HOST_ROOT}/*mp4; do
    N=$(basename "${i}" | cut -f1 -d. | sed 's/ /_/g')
    R="${YUSH_SSG_HOST_ROOT}/${N}"
    mkdir -p "${R}"
    curl -g "http://${LEPTOS_SITE_ADDR}/${YUSH_SITE_ROOT}/${N}/" > "${R}/index.html"
done
curl -g "http://${LEPTOS_SITE_ADDR}/${YUSH_SITE_ROOT}/" > "${YUSH_SSG_HOST_ROOT}/index.html"
cp "target/site/${LEPTOS_SITE_PKG_DIR}/"* "${YUSH_SSG_HOST_ROOT}"
