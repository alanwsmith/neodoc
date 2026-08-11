//use crate::TestBuilder;
use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;

// impl TestBuilder {
//   pub fn make_single_character_tests(&self) -> Result<()> {
//     let env = get_env()?;
//     let template =
//       env.get_template("single_character.json").unwrap();
//     for shorthand in self.config.shorthands.iter() {
//       let char_name = "x";
//       let r#type = &shorthand.key;
//       let output = template
//         .render(context!(char_name, type=> r#type))
//         .unwrap();
//       dbg!(output);
//     }
//     // fs::write("minijinja/basic-template-output.html", output).unwrap();
//     Ok(())
//   }
// }
