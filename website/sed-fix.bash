#!/bin/bash

# NOTES:
# -o in find is for "or"
# -E in sed is for extended (modern regex)
# -i in sed sets up to edit the files in place
#
# Currently using the `/` at the end of the find
# path. TBD if that's necessary.

find "./content/talks/ny-2026/content/" \
     -type f \( \
     -iname "*.html" \
     -o -iname "*.neo" \
     \) -print0 | xargs -0 sed -E -i "" \
  's|PDS Portability|Data Portability|g'


