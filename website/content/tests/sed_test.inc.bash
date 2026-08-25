#!/bin/bash

# NOTES:
# -o in find is for "or"
# -E in sed is for extended (modern regex)
# -i in sed sets up to edit the files in place

find "." \
  -type f \( -iname "*.rs" -o -iname "*.json5" \) -print0 | xargs -0 sed -E -i "" \
  's|"container"|container|g'


