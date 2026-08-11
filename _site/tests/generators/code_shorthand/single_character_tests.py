#!/usr/bin/env python3

import json

from string import Template

file_path = '../config.json'
output_root = "../../fixtures/code_shorthand/generated"

with open(file_path, 'r') as json_file:
    config = json.load(json_file)

with open("templates/single_character.json") as _in:
    skeleton = _in.read()
template = Template(skeleton)

for id in config["shorthands"]:
    shorthand = config["shorthands"][id]
    for token in shorthand["tokens"]:
        data = {
                "CHAR_NAME": token["name"],
                "CHAR_TOKEN": token["char"]
                }
        # with open(file_path, "w") as _out:
        #     _out.write(template.substitute(data))



# print(config)

# for char in config["shorthand_characters"]:
#     file_path = f"{output_root}/single_{char["name"]}.json"
#     data = {
#             "CHAR_NAME": f"""{char["name"]} - {char["usage"]}""",
#             "CHAR_TOKEN": char["token"]
#             }
#     with open(file_path, "w") as _out:
#         _out.write(template.substitute(data))
#     print(file_path)
