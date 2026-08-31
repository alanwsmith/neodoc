#!/usr/bin/env python3

# REMINDER: This is the process
# that generates the `escaped_character.rs`
# file. It's gross, but it works. 

# REMINDER: This does not cover 
# escaped whitespace or backslashes
# those and handled elsewhere. 

print("Making escaped character file")

chars = [
        ("`", "backtick"),
        ("_", "underscore"),
        ("^", "caret"),
        ("<", "less_than"),
        (">", "greater_than"),
        ("(", "open_paren"),
        (")",  "close_paren"),
        ("$", "dollar_sign"),
        ("@", "at_sign"),
        ("*", "astrisk"),
        ("~", "tilde"),
        (":", "colon"),
        ("|", "pipe"),
        ]

lines = [
        """use crate::Input;
use nom::{
  IResult, Parser, bytes::complete::tag, sequence::preceded
};
use nom::branch::alt;
use crate::content::Content;
"""]




lines.append(f"""
             pub fn escaped_character(mut input: Input) -> IResult<Input, Content> {{
               input.extra.push("escaped_character");
               let (input, character) = alt((
                 """)

for char in chars:
  lines.append(f"""escaped_{char[1]},""")

## Handle backslash separately 
lines.append(f"""escaped_backslash,""")


lines.append(f"""


                 )).parse(input)?;
    let content = Content::Text {{
      content: character.to_string(),
      r#type: "text".to_string(),
      template: "escaped".to_string(),
    }};

               Ok((input, content))
               }}
             """)


## Handle backslash separately 
lines.append(f"""pub fn escaped_backslash(input: Input) -> IResult<Input, Input> {{
let (input, result) = preceded(tag("\\\\"), tag("\\\\")).parse(input)?;
  Ok((input, result))
  }}
             """)


for char in chars:
    lines.append(f"""pub fn escaped_{char[1]}(input: Input) -> IResult<Input, Input> {{
let (input, result) = preceded(tag("\\\\"), tag("{char[0]}")).parse(input)?;
  Ok((input, result))
  }}
             """)

lines.append("""#[cfg(test)]""")
lines.append("""mod tests {""")
lines.append("use super::*;")
lines.append("use pretty_assertions::assert_eq;")

for char in chars:
    lines.append(f"""
#[test]
fn test_escaped_{char[1]}() {{
    let content = "\\\\{char[0]}";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_{char[1]}(input).unwrap();
      let left = "{char[0]}";
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }}
                 """)

for char in chars:
    lines.append(f"""
#[test]
fn test_escaped_{char[1]}_error() {{
    let content = "{char[0]}{char[0]}";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_{char[1]}(input).is_err());
    }}
                 """)
lines.append("""}""")


with open("escaped_character.rs", "w") as _out:
    _out.write("\n".join(lines))

