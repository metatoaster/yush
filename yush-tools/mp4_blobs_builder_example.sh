#!/bin/sh
set -e

# This bash script uses ffprobe (from ffmpeg) to process all *.mp4 files in the
# current working directory to generate Blob entries in toml to stdout.  This
# output is intended to be edited before being converted into JSON.

for i in *.mp4; do
    LEN=$(ffprobe -v error -show_entries format=duration -of default=noprint_wrappers=1:nokey=1 "${i}");
    SIZE=$(stat -c%s "${i}");
    TITLE=$(echo "${i}" | sed 's/.mp4$//')
    DATE=$(stat -c %y "${i}" | cut -f1 -d\ )
    echo -ne "[[blobs]]
filename = \"${i}\"
title = \"${TITLE}\"
date = \"${DATE}\"
size = ${SIZE}
[blobs.kind.Video]
len = ${LEN}

";
done
