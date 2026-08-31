#!/bin/bash

# cargo watch -c -x 'run'
cargo watch -c -w "." -w "../neodoc/src/templates" -x 'run'

