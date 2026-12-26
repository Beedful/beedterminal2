use serde::{Deserialize, Serialize};

pub trait Command {
    fn execute(&self, input: &str) -> String;
    fn name(&self) -> &str;
}

pub struct CommandGroup {
    pub name: String,
    pub command_indices: Vec<usize>,
}

impl CommandGroup {
    pub fn new(name: &str, command_indices: Vec<usize>) -> Self {
        CommandGroup {
            name: name.to_string(),
            command_indices,
        }
    }

    // Helper to get commands from the master list
    #[allow(dead_code)]
    pub fn get_commands<'a>(
        &'a self,
        all_commands: &'a [Box<dyn Command>],
    ) -> Vec<&'a dyn Command> {
        self.command_indices
            .iter()
            .map(|&i| &*all_commands[i])
            .collect()
    }

    #[allow(dead_code)]
    pub fn execute(&self, input: &str, all_commands: &[Box<dyn Command>]) -> String {
        let args: Vec<&str> = input.split_whitespace().collect();
        if args.len() < 2 {
            return format!("Error: invalid number of arguments");
        }

        let command_name: &str = args[1];
        for &idx in &self.command_indices {
            let command = &all_commands[idx];
            if command.name() == command_name {
                return command.execute(&args[2..].join(" "));
            }
        }

        format!("Error: unknown command '{}'", command_name)
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub caret: String,
}
