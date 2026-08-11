#!/usr/bin/env python3

import json

file_path = '../config.json'
output_root = "../../fixtures/code_shorthand/generated"

with open(file_path, 'r') as json_file:
    config = json.load(json_file)

print(config)

for char in config["shorthand_characters"]:
    file_path = f"{output_root}/single_{char["name"]}.json"
    with open(file_path, "w") as _out:
        _out.write("{}")

    print(file_path)
