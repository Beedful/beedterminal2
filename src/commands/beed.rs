// use crate::path::GLOBAL_PATH;
use crate::traits::Command;
// use std::borrow::Borrow;

pub struct InfoCommand;
impl Command for InfoCommand {
    fn execute(&self, input: &str) -> String {
        let args: Vec<&str> = input.split_whitespace().collect();
        if args.len() > 1 {
            return format!("Error: too many arguments");
        }

        let output: String = String::from("Welcome to the Beed interface!\n".to_string());

        output
    }

    fn name(&self) -> &str {
        "info"
    }
}
