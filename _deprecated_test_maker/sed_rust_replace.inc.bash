#!/bin/bash

# NOTES:
# -o in find is for "or"
# -E in sed is for extended (modern regex)
# -i in sed sets up to edit the files in place

# find "/Users/alan/workshop/neodoc/test_maker/" \
find "/Users/alan/workshop/neodoc/test_maker/templates" \
  -type f \( -iname "*.rs" -o -iname "*.json" \) -print0 | xargs -0 sed -E -i "" \
  's|subType|subtype|g'


