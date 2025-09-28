#!/bin/sh
set -e

# TODO maybe involve .env for this value?
THUMBS=thumbs

test_thumbs() {
    for ext in webp jpg png gif; do
        target="${THUMBS}/${1}.${ext}"
        if [ -f "${target}" ]; then
            echo -ne "${target}"
            return 0
        fi
    done
    # return the bare value as a placeholder.
    # TODO generate a thumbnail?
    echo -ne "${THUMBS}/${1}"
}

# This bash script uses ffprobe (from ffmpeg) to process all *.mp4 files in the
# current working directory to generate Blob entries in toml to stdout.  This
# output is intended to be edited before being converted into JSON.

for i in *.mp4; do
    LEN=$(ffprobe -v error -show_entries format=duration -of default=noprint_wrappers=1:nokey=1 "${i}");
    SIZE=$(stat -c%s "${i}");
    TITLE=$(echo "${i}" | sed 's/.mp4$//')
    PREVIEW=$(test_thumbs "${TITLE}")
    DATE=$(stat -c %y "${i}" | cut -f1 -d\ )
    echo -ne "[[blobs]]
filename = \"${i}\"
preview = \"${PREVIEW}\"
title = \"${TITLE}\"
date = \"${DATE}\"
size = ${SIZE}
[blobs.kind.Video]
len = ${LEN}

";
done
